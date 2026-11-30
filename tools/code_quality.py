"""Export local Rust quality observations; --check gates cognitive estimates."""

import argparse
import csv
import hashlib
from importlib import metadata
import json
from pathlib import Path
import platform
import sys


ROOT = Path(__file__).resolve().parent.parent
sys.path.insert(0, str(ROOT / "target/code-quality-python"))

import quality_git


EXPECTED_VERSIONS = {
    "lizard": "1.26.1",
    "Pygments": "2.19.2",
    "pathspec": "0.12.1",
    "tree-sitter": "0.27.0",
    "tree-sitter-rust": "0.24.2",
}
FUNCTION_FIELDS = [
    "file",
    "scope",
    "kind",
    "function",
    "start_line",
    "end_line",
    "physical_span",
    "ast_parameters",
    "ast_control_nesting",
    "lizard_nloc",
    "lizard_ccn",
    "lizard_tokens",
    "lizard_cognitive_estimate",
    "lizard_parameters",
    "review_signals",
    "metric_domain",
    "source_sha256",
]
HOTSPOT_FIELDS = [
    "file",
    "commit_touches",
    "maximum_cognitive_estimate",
    "attention_score",
    "named_functions",
    "history_count_interpretation",
    "source_sha256",
]
EXPRESSION_FIELDS = ["file", "line", "column", "end_line", "pattern", "expression", "status"]


def versions():
    actual = {name: metadata.version(name) for name in EXPECTED_VERSIONS}
    if actual != EXPECTED_VERSIONS:
        raise ValueError(f"Unexpected tool versions: expected {EXPECTED_VERSIONS}, found {actual}")
    return actual


def review_signals(row):
    limits = {
        "lizard_cognitive_estimate": 15,
        "lizard_ccn": 10,
        "lizard_tokens": 300,
        "lizard_nloc": 60,
        "ast_parameters": 5,
        "ast_control_nesting": 3,
    }
    return ";".join(
        field for field, limit in limits.items() if row[field] is not None and row[field] > limit
    )


def hotspots(rows, counts, source_hashes, history_metadata):
    grouped = {}
    for row in rows:
        if row["kind"] == "function":
            grouped.setdefault(row["file"], []).append(row)
    result = []
    for path, digest in source_hashes.items():
        functions = grouped.get(path, [])
        maximum = max((row["lizard_cognitive_estimate"] for row in functions), default=None)
        touches = counts.get(path, 0)
        result.append(
            {
                "file": path,
                "commit_touches": touches,
                "maximum_cognitive_estimate": maximum,
                "attention_score": touches * maximum if maximum is not None else None,
                "named_functions": len(functions),
                "history_count_interpretation": history_metadata["count_interpretation"],
                "source_sha256": digest,
            }
        )
    return sorted(
        result,
        key=lambda row: (-(row["attention_score"] or 0), -row["commit_touches"], row["file"]),
    )


def write_csv(path, fields, rows):
    with path.open("w", encoding="utf-8", newline="") as stream:
        writer = csv.DictWriter(stream, fieldnames=fields)
        writer.writeheader()
        writer.writerows(rows)


def caveats():
    return [
        "Lizard CCN/NLOC/tokens/cognitive are tool-defined estimates, "
        "not a Rust CFG or canonical Clang/Sonar metric.",
        "CCN counts ? and a known where-token increment. "
        "Cognitive closure weighting differs from Clang/Sonar.",
        "Lizard named-function values include closure content. "
        "Closure rows have AST observations and blank Lizard fields.",
        "AST nesting counts if/match/for/while/loop and let-else; "
        "else-if chains share a level. Nested functions/closures have separate rows.",
        "AST parameters include receivers. Physical spans include all lines; "
        "Lizard NLOC differs from Clippy too_many_lines.",
        "Unexpanded macro token trees are opaque to AST inventory; "
        "macros and conditional compilation are not expanded.",
        "Test scopes use tests/ paths and AST test/cfg(test) attributes, "
        "not arbitrary cfg expression evaluation.",
        "Git attention_score = maximum file cognitive estimate * selected first-parent "
        "commit touches; not CodeScene Code Health.",
        "No rename following. Ref date anchors the window; working source may differ "
        "from that ref. Working files are not an atomic snapshot.",
        "Shallow boundary commits have no measurable parent diff and are omitted; "
        "shallow touch counts are labeled observed lower bounds.",
        "Mixed unparenthesized &&/|| entries are local review candidates, "
        "not proven defects or empirically validated Rust atoms.",
        "Initial hash-pinned installation is verified on Windows CPython 3.14; "
        "no Cargo dependency or CI gate is added.",
    ]


def collect(root, source_ref, history_ref, days):
    import quality_rust

    initial = quality_git.state(root)
    records, source_revision = quality_git.sources(root, source_ref)
    counts, history_metadata = quality_git.history(root, history_ref, days)
    rows, expressions, coverage, hashes = [], [], [], {}
    for path, content in records:
        functions, candidates, file_coverage = quality_rust.analyze(path, content)
        rows.extend(functions)
        expressions.extend(candidates)
        coverage.append({"file": path, **file_coverage})
        hashes[path] = hashlib.sha256(content).hexdigest()
    for row in rows:
        row["review_signals"] = review_signals(row)
    rows.sort(
        key=lambda row: (
            -(
                row["lizard_cognitive_estimate"]
                if row["lizard_cognitive_estimate"] is not None
                else -1
            ),
            -(row["lizard_tokens"] or 0),
            row["file"],
            row["start_line"],
        )
    )
    report = {
        "report_schema_version": 1,
        "tool_versions": versions(),
        "tool_source_sha256": tool_source_hashes(),
        "python_version": platform.python_version(),
        "python_implementation": platform.python_implementation(),
        "source_mode": "git_ref" if source_revision else "working_tree",
        "source_ref": source_revision,
        "source_files": len(records),
        "source_sha256": hashes,
        "source_fingerprint_sha256": hashlib.sha256(
            json.dumps(hashes, sort_keys=True).encode()
        ).hexdigest(),
        "git_before": initial,
        "git_after": quality_git.state(root),
        "history": history_metadata,
        "coverage": coverage,
        "summary": quality_rust.summarize(rows),
        "caveats": caveats(),
        "gate": {
            "metric": "lizard_cognitive_estimate",
            "maximum": 15,
            "other_signals": "advisory source review only",
        },
    }
    return rows, hotspots(rows, counts, hashes, history_metadata), expressions, report


def tool_source_hashes():
    directory = Path(__file__).resolve().parent
    names = ["code_quality.py", "quality_rust.py", "quality_git.py", "quality-requirements.txt"]
    return {
        f"tools/{name}": hashlib.sha256((directory / name).read_bytes()).hexdigest()
        for name in names
    }


def arguments(argv=None):
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--output", type=Path, default=ROOT / "target/code-quality")
    parser.add_argument(
        "--source-ref", help="Analyze exact Git blobs instead of tracked working files"
    )
    parser.add_argument(
        "--history-ref", default="HEAD", help="Commit and committer date anchoring Git history"
    )
    parser.add_argument("--days", type=int, default=90)
    parser.add_argument(
        "--check",
        action="store_true",
        help="Fail if a named function cognitive estimate exceeds 15",
    )
    return parser.parse_args(argv)


def main(argv=None):
    options = arguments(argv)
    options.output.mkdir(parents=True, exist_ok=True)
    metadata_path = options.output / "metadata.json"
    metadata_path.write_text(
        json.dumps({"status": "in_progress", "outputs_valid": False}), encoding="utf-8"
    )
    try:
        versions()
        rows, churn, expressions, report = collect(
            ROOT, options.source_ref, options.history_ref, options.days
        )
        violations = save_report(options, rows, churn, expressions, report)
    except (ValueError, OSError, ImportError, metadata.PackageNotFoundError) as error:
        failure = {"status": "failed", "error": str(error), "outputs_valid": False}
        metadata_path.write_text(json.dumps(failure, indent=2), encoding="utf-8")
        print(f"Quality analysis failed: {error}", file=sys.stderr)
        print(
            "Install pinned tools with: python -m pip install --target "
            "target/code-quality-python --require-hashes --only-binary=:all: "
            "-r tools/quality-requirements.txt",
            file=sys.stderr,
        )
        return 2
    print(
        f"Analyzed {report['source_files']} Rust files: "
        f"{report['summary']['named_functions']} named functions, "
        f"{report['summary']['closures']} closures, {len(expressions)} expression candidates."
    )
    print(f"Cognitive estimate >15: {len(violations)}. Reports: {options.output}")
    return 1 if options.check and violations else 0


def save_report(options, rows, churn, expressions, report):
    violations = [
        row
        for row in rows
        if row["lizard_cognitive_estimate"] is not None and row["lizard_cognitive_estimate"] > 15
    ]
    report.update(
        {
            "status": "complete",
            "outputs_valid": True,
            "check_requested": options.check,
            "cognitive_gate_passed": not violations,
            "cognitive_violations": violations,
        }
    )
    write_csv(options.output / "functions.csv", FUNCTION_FIELDS, rows)
    write_csv(options.output / "hotspots.csv", HOTSPOT_FIELDS, churn)
    write_csv(options.output / "expression-candidates.csv", EXPRESSION_FIELDS, expressions)
    (options.output / "metadata.json").write_text(json.dumps(report, indent=2), encoding="utf-8")
    return violations


if __name__ == "__main__":
    raise SystemExit(main())
