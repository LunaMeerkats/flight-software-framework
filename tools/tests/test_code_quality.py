"""Behavioral checks for source coverage, metrics interpretation, and provenance."""

from contextlib import redirect_stderr, redirect_stdout
import io
import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest
from unittest.mock import patch


sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
import code_quality
import quality_git
import quality_rust


class RustAnalysisTests(unittest.TestCase):
    def named(self, source, path="src/probe.rs"):
        rows, candidates, coverage = quality_rust.analyze(path, source.encode())
        return (
            {row["function"]: row for row in rows if row["kind"] == "function"},
            candidates,
            coverage,
        )

    def test_control_flow_golden_measurements_expose_tool_definitions(self):
        source = """
fn baseline(value: u8) -> u8 { value }
fn nested(value: u8) -> u8 {
    if value > 0 { if value < 9 { if value == 1 { return 0; } } }
    value
}
fn selection(value: u8) -> u8 { match value { 0 => 1, 1 => 2, _ => 3 } }
fn logical(a: bool, b: bool, c: bool) -> bool {
    if a && b || c { true } else { false }
}
fn optional(value: Option<u8>) -> u8 {
    if let Some(inner) = value { inner } else { 0 }
}
fn let_else(value: Option<u8>) -> u8 {
    let Some(inner) = value else { return 0; }; inner
}
fn propagate(value: Result<u8, ()>) -> Result<u8, ()> {
    let inner = value?; let inner = Ok(inner)?; Ok(inner)
}
fn bound<T>(value: T) -> T where T: Copy { value }
fn chain(value: u8) -> u8 {
    if value == 0 { 0 } else if value == 1 { 1 } else { 2 }
}
fn iterate(values: &[u8]) -> u8 {
    for value in values { if *value > 0 { return *value; } }
    0
}
"""
        rows, candidates, _ = self.named(source)
        expected = {
            "baseline": (1, 0, 0),
            "nested": (4, 6, 3),
            "selection": (3, 1, 1),
            "logical": (4, 4, 1),
            "optional": (2, 2, 1),
            "let_else": (2, 1, 1),
            "propagate": (3, 0, 0),
            "bound": (2, 0, 0),
            "chain": (3, 3, 1),
            "iterate": (3, 3, 2),
        }
        for name, values in expected.items():
            with self.subTest(name=name):
                row = rows[name]
                self.assertEqual(
                    tuple(
                        row[field]
                        for field in (
                            "lizard_ccn",
                            "lizard_cognitive_estimate",
                            "ast_control_nesting",
                        )
                    ),
                    values,
                )
        self.assertEqual(len(candidates), 1)

    def test_ast_parameters_handle_receivers_tuples_nested_generics_and_fn_types(self):
        source = """
struct Node;
impl Node {
    fn consume(&self, pair: (u8, u8), value: Result<u8, ()>) {}
}
fn nested(first: &Result<u8, ()>, second: &mut Vec<Result<u8, ()>>) {}
fn callback(operation: impl Fn(u8, u8) -> u8) {}
"""
        rows, _, _ = self.named(source)
        self.assertEqual(rows["Node::consume"]["ast_parameters"], 3)
        self.assertEqual(rows["nested"]["ast_parameters"], 2)
        self.assertEqual(rows["callback"]["ast_parameters"], 1)
        self.assertEqual(rows["callback"]["lizard_parameters"], 2)

    def test_closures_have_separate_ast_rows_and_explicitly_unavailable_metrics(self):
        source = b"""
fn outer(value: bool) {
    let operation = || { if value {} };
    operation();
}
"""
        rows, _, coverage = quality_rust.analyze("src/probe.rs", source)
        named = next(row for row in rows if row["kind"] == "function")
        closure = next(row for row in rows if row["kind"] == "closure")
        self.assertEqual(coverage["named_functions"], 1)
        self.assertEqual(coverage["closures"], 1)
        self.assertEqual(named["ast_control_nesting"], 0)
        self.assertEqual(closure["ast_control_nesting"], 1)
        self.assertEqual(closure["ast_parameters"], 0)
        self.assertEqual(named["lizard_cognitive_estimate"], 1)
        self.assertIsNone(closure["lizard_cognitive_estimate"])
        self.assertIn("enclosing", closure["metric_domain"])

    def test_trait_signatures_are_unmeasured_and_ast_controls_coverage(self):
        source = b"""
trait Node { fn begin(&mut self); fn end(&mut self); }
struct Separator { value: u8 }
fn actual() {}
"""
        rows, _, coverage = quality_rust.analyze("src/probe.rs", source)
        self.assertEqual([row["function"] for row in rows], ["actual"])
        self.assertEqual(coverage["bodyless_signatures"], 2)
        self.assertEqual(len(coverage["ignored_lizard_trait_rows"]), 1)

    def test_valid_rust_missed_by_partial_reader_fails_coverage(self):
        source = b"trait Node { fn begin(&mut self); }\nfn actual() {}"
        with self.assertRaisesRegex(ValueError, "coverage failed"):
            quality_rust.analyze("src/probe.rs", source)

    def test_only_bodyless_trait_rows_can_be_ignored(self):
        source = b"""extern "C" { fn foreign(); }
struct Separator { value: u8 }
fn actual() {}"""
        with self.assertRaisesRegex(ValueError, "Unexpected Lizard"):
            quality_rust.analyze("src/probe.rs", source)

    def test_closure_parameters_exclude_comments_and_keep_typed_or_tuple_patterns(self):
        source = b"""
fn declarations() {
    let typed = |left: u8, /* note */ right: u8| left + right;
    let untyped = |/* first */ value| value;
    let tuple = |(left, right)| left + right;
}
"""
        rows, _, _ = quality_rust.analyze("src/probe.rs", source)
        closures = sorted(
            (row for row in rows if row["kind"] == "closure"),
            key=lambda row: row["start_line"],
        )
        self.assertEqual([row["ast_parameters"] for row in closures], [2, 1, 1])

    def test_parse_errors_missing_tokens_and_missing_or_ambiguous_metrics_fail(self):
        for source in [b"fn broken( {", b"fn missing() { let value = ; }"]:
            with self.subTest(source=source), self.assertRaisesRegex(ValueError, "syntax coverage"):
                quality_rust.analyze("src/bad.rs", source)
        bodies, signatures, _ = quality_rust.ast_inventory("src/valid.rs", b"fn actual() {}")
        with self.assertRaisesRegex(ValueError, "coverage failed"):
            quality_rust.match_metrics("src/valid.rs", bodies, signatures, [])
        measured = quality_rust.lizard.analyze_file.analyze_source_code(
            "valid.rs", "fn actual() {}"
        )
        function = measured.function_list[0]
        with self.assertRaisesRegex(ValueError, "matches=2"):
            quality_rust.match_metrics("src/valid.rs", bodies, signatures, [function, function])
        with self.assertRaisesRegex(ValueError, "Unexpected Lizard"):
            quality_rust.match_metrics("src/valid.rs", [], [], [function])

    def test_scopes_follow_ast_test_attributes_without_string_or_comment_false_positives(self):
        source = """
fn ordinary() { let text = "#[cfg(test)]"; }
// #[cfg(test)]
fn another() {}
#[cfg(test)]
// Attributes remain attached across ordinary comments.
mod checks {
    fn fixture() {}
    #[test]
    /* A comment does not remove the test attribute. */
    fn history() {}
}
"""
        rows, _, _ = self.named(source, "examples/probe.rs")
        self.assertEqual(rows["ordinary"]["scope"], "example")
        self.assertEqual(rows["another"]["scope"], "example")
        self.assertEqual(rows["checks::fixture"]["scope"], "example_test")
        self.assertEqual(rows["checks::history"]["scope"], "example_test")
        integration, _, _ = self.named("fn fixture() {}", "tests/consumer.rs")
        self.assertEqual(integration["fixture"]["scope"], "integration_test")

    def test_boolean_candidates_respect_explicit_parentheses_and_ignore_strings(self):
        source = b"""
fn mixed(a: bool, b: bool, c: bool) -> bool { a && b || c }
fn grouped(a: bool, b: bool, c: bool) -> bool { (a && b) || c }
fn opposite(a: bool, b: bool, c: bool) -> bool { a && (b || c) }
fn uniform(a: bool, b: bool, c: bool) -> bool { a && b && c }
fn text() { let text = "a && b || c"; /* a && b || c */ }
"""
        _, candidates, _ = quality_rust.analyze("src/probe.rs", source)
        self.assertEqual(len(candidates), 1)
        self.assertEqual(candidates[0]["expression"], "a && b || c")
        self.assertEqual(candidates[0]["line"], 2)
        self.assertIn("not a proven defect", candidates[0]["status"])

    def test_unexpected_versions_fail_instead_of_silently_changing_metrics(self):
        with patch.object(code_quality.metadata, "version", return_value="unexpected"):
            with self.assertRaisesRegex(ValueError, "Unexpected tool versions"):
                code_quality.versions()


class GitAnalysisTests(unittest.TestCase):
    def setUp(self):
        self.directory = tempfile.TemporaryDirectory(prefix="rff-quality-tests-")
        self.addCleanup(self.directory.cleanup)
        self.root = Path(self.directory.name)
        self.command("init", "-b", "main")
        self.command("config", "user.name", "Quality test")
        self.command("config", "user.email", "quality@example.invalid")

    def command(self, *arguments, date=None):
        environment = dict(os.environ)
        if date:
            environment.update(GIT_AUTHOR_DATE=date, GIT_COMMITTER_DATE=date)
        result = subprocess.run(
            ["git", "-C", str(self.root), "-c", "commit.gpgsign=false", *arguments],
            env=environment,
            capture_output=True,
            check=True,
        )
        return result.stdout.decode().strip()

    def commit(self, name, content, date):
        (self.root / name).write_text(content, encoding="utf-8")
        self.command("add", "--", name)
        self.command("commit", "-m", f"change {name}", date=date)
        return self.command("rev-parse", "HEAD")

    def test_history_is_ref_anchored_counts_merge_first_parent_and_does_not_follow_renames(self):
        self.commit("old.rs", "fn old() {}", "2026-03-01T00:00:00Z")
        selected = self.commit("old.rs", "fn old() { let value = 1; }", "2026-06-01T00:00:00Z")
        self.command("checkout", "-b", "feature")
        feature = self.commit("feature.rs", "fn feature() {}", "2026-07-05T00:00:00Z")
        self.command("checkout", "main")
        self.commit("main.rs", "fn main() {}", "2026-07-06T00:00:00Z")
        self.command(
            "merge", "--no-ff", "feature", "-m", "merge feature", date="2026-07-10T00:00:00Z"
        )
        self.command("mv", "old.rs", "new.rs")
        self.command("commit", "-m", "rename", date="2026-07-11T00:00:00Z")
        counts, information = quality_git.history(self.root, "HEAD", 90)
        self.assertEqual(counts, {"old.rs": 2, "new.rs": 1, "feature.rs": 1, "main.rs": 1})
        self.assertIn(selected, information["commits"])
        self.assertNotIn(feature, information["commits"])
        self.assertEqual(len(information["commits"]), 4)
        self.assertEqual(information["end"], "2026-07-11T00:00:00+00:00")

    def test_source_ref_reads_original_blobs_while_worktree_reports_dirty_bytes(self):
        original = self.commit("probe.rs", "fn original() {}", "2026-11-01T00:00:00Z")
        (self.root / "probe.rs").write_text("fn changed() {}", encoding="utf-8")
        historical, revision = quality_git.sources(self.root, original)
        working, absent = quality_git.sources(self.root)
        self.assertEqual(historical, [("probe.rs", b"fn original() {}")])
        self.assertEqual(working, [("probe.rs", b"fn changed() {}")])
        self.assertEqual(revision, original)
        self.assertIsNone(absent)
        self.assertTrue(quality_git.state(self.root)["dirty"])

    def test_backdated_intermediate_commit_does_not_prune_newer_ancestor(self):
        newer = self.commit("ancestor.rs", "fn ancestor() {}", "2026-10-20T00:00:00Z")
        self.commit("backdated.rs", "fn backdated() {}", "2026-01-01T00:00:00Z")
        self.commit("latest.rs", "fn latest() {}", "2026-11-01T00:00:00Z")
        counts, information = quality_git.history(self.root, "HEAD", 30)
        self.assertEqual(counts, {"ancestor.rs": 1, "latest.rs": 1})
        self.assertIn(newer, information["commits"])
        self.assertFalse(information["shallow"])

    def test_shallow_clone_labels_history_as_limited(self):
        self.commit("earlier.rs", "fn earlier() {}", "2026-10-20T00:00:00Z")
        self.commit("latest.rs", "fn latest() {}", "2026-11-01T00:00:00Z")
        with tempfile.TemporaryDirectory(prefix="rff-quality-shallow-") as destination:
            clone = Path(destination) / "clone"
            self.command("clone", "--depth", "1", "--no-local", str(self.root), str(clone))
            counts, information = quality_git.history(clone, "HEAD", 90)
        self.assertTrue(information["shallow"])
        self.assertEqual(information["coverage"], "limited_by_shallow_history")
        self.assertEqual(information["count_interpretation"], "observed_lower_bound")
        self.assertEqual(len(information["unmeasured_boundary_commits"]), 1)
        self.assertEqual(counts, {})

    def test_missing_dependency_invalidates_prior_metadata_and_explains_installation(self):
        output = self.root / "reports"
        output.mkdir()
        (output / "metadata.json").write_text('{"outputs_valid": true}', encoding="utf-8")
        errors = io.StringIO()
        missing = code_quality.metadata.PackageNotFoundError("lizard")
        with patch.object(code_quality, "versions", side_effect=missing), redirect_stderr(errors):
            self.assertEqual(code_quality.main(["--output", str(output)]), 2)
        self.assertFalse(json.loads((output / "metadata.json").read_text())["outputs_valid"])
        self.assertIn("--require-hashes", errors.getvalue())

    def test_failure_or_interruption_invalidates_prior_completed_outputs(self):
        self.commit("probe.rs", "fn simple() {}", "2026-11-01T00:00:00Z")
        output = self.root / "reports"
        with patch.object(code_quality, "ROOT", self.root), redirect_stdout(io.StringIO()):
            self.assertEqual(code_quality.main(["--output", str(output)]), 0)
            with patch.object(code_quality, "collect", side_effect=KeyboardInterrupt):
                with self.assertRaises(KeyboardInterrupt):
                    code_quality.main(["--output", str(output)])
        report = json.loads((output / "metadata.json").read_text())
        self.assertEqual(report["status"], "in_progress")
        self.assertFalse(report["outputs_valid"])
        self.assertTrue((output / "functions.csv").exists())
        with patch.object(code_quality, "ROOT", self.root), redirect_stderr(io.StringIO()):
            with patch.object(code_quality, "write_csv", side_effect=OSError("writer rejected")):
                self.assertEqual(code_quality.main(["--output", str(output)]), 2)
        report = json.loads((output / "metadata.json").read_text())
        self.assertEqual(report["status"], "failed")
        self.assertFalse(report["outputs_valid"])

    def test_cli_gate_rejects_high_cognitive_then_reports_success_after_simplification(self):
        source = "fn nested(value: bool) { " + "if value { " * 6 + "}" * 6 + " }"
        self.commit("probe.rs", source, "2026-11-01T00:00:00Z")
        output = self.root / "reports"
        with patch.object(code_quality, "ROOT", self.root), redirect_stdout(io.StringIO()):
            self.assertEqual(code_quality.main(["--output", str(output), "--check"]), 1)
            report = json.loads((output / "metadata.json").read_text())
            self.assertEqual(report["summary"]["maximum_cognitive_estimate"], 21)
            self.assertEqual(report["report_schema_version"], 1)
            self.assertEqual(len(report["tool_source_sha256"]), 4)
            (self.root / "probe.rs").write_text("fn simple() {}", encoding="utf-8")
            self.assertEqual(code_quality.main(["--output", str(output), "--check"]), 0)
        self.assertTrue((output / "functions.csv").exists())
        accepted = json.loads((output / "metadata.json").read_text())
        self.assertTrue(accepted["cognitive_gate_passed"])
        self.assertEqual(report["tool_source_sha256"], accepted["tool_source_sha256"])


if __name__ == "__main__":
    unittest.main()
