"""Git source selection and first-parent file-change provenance."""

from collections import Counter
from datetime import datetime, timedelta, timezone
from pathlib import Path
import subprocess


def git(root, *arguments):
    result = subprocess.run(["git", "-C", str(root), *arguments], capture_output=True, check=False)
    if result.returncode:
        raise ValueError(result.stderr.decode("utf-8", errors="replace").strip())
    return result.stdout


def resolve(root, revision):
    return git(root, "rev-parse", "--verify", f"{revision}^{{commit}}").decode().strip()


def state(root):
    status = git(root, "status", "--porcelain=v1", "-z").decode("utf-8")
    return {"head": resolve(root, "HEAD"), "dirty": bool(status), "status": status.split("\0")[:-1]}


def sources(root, revision=None):
    if revision:
        revision = resolve(root, revision)
        names = git(root, "ls-tree", "-r", "--name-only", "-z", revision)
    else:
        names = git(root, "ls-files", "-z")
    paths = sorted(path.decode("utf-8") for path in names.split(b"\0") if path.endswith(b".rs"))
    records = []
    for path in paths:
        content = (
            git(root, "show", f"{revision}:{path}")
            if revision
            else (Path(root) / path).read_bytes()
        )
        records.append((path, content))
    return records, revision


def shallow_boundaries(root):
    if git(root, "rev-parse", "--is-shallow-repository").strip() != b"true":
        return set()
    location = Path(git(root, "rev-parse", "--git-path", "shallow").decode().strip())
    if not location.is_absolute():
        location = Path(root) / location
    return set(location.read_text(encoding="ascii").splitlines())


def history(root, revision="HEAD", days=90):
    if days < 1:
        raise ValueError("history days must be positive")
    revision = resolve(root, revision)
    timestamp = int(git(root, "show", "-s", "--format=%ct", revision).strip())
    end = datetime.fromtimestamp(timestamp, timezone.utc)
    start = end - timedelta(days=days)
    log = git(
        root,
        "log",
        "--first-parent",
        "--diff-merges=first-parent",
        "--no-renames",
        "--format=COMMIT%x00%H%x00",
        "--name-only",
        "-z",
        f"--since-as-filter={start.isoformat()}",
        f"--until={end.isoformat()}",
        revision,
        "--",
        "*.rs",
    )
    counts, commits, changed = Counter(), [], set()
    boundaries = shallow_boundaries(root)
    omitted, measurable = [], True
    expect_commit = False
    for raw in log.decode("utf-8").split("\0"):
        token = raw.strip("\n")
        if token == "COMMIT":
            counts.update(changed)
            changed = set()
            expect_commit = True
        elif expect_commit and token:
            commits.append(token)
            expect_commit = False
            measurable = token not in boundaries
            if not measurable:
                omitted.append(token)
        elif token and measurable:
            changed.add(token)
    counts.update(changed)
    metadata = {
        "ref": revision,
        "days": days,
        "start": start.isoformat(),
        "end": end.isoformat(),
        "commits": commits,
        "first_parent": True,
        "rename_following": False,
        "shallow": bool(boundaries),
        "unmeasured_boundary_commits": omitted,
        "count_interpretation": "observed_lower_bound" if boundaries else "selected_commits",
        "definition": "One touch per file per selected commit; "
        "merge diff against its first parent.",
    }
    metadata["coverage"] = (
        "limited_by_shallow_history" if metadata["shallow"] else "available_first_parent_history"
    )
    return dict(counts), metadata
