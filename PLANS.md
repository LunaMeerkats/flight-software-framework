# Declare and verify the supported Rust floor

## Objective and context

Downstream users cannot discover a supported compiler from Cargo metadata.
Declare Rust 1.98 as a conservative supported floor, backed by existing Windows
checks and continuing CI. This is a support choice, not a search for the oldest
compiler that happens to compile this source.

## Acceptance and components

- Define RFF-LIB-REQ-032 and ADR-0059 before changing manifest/workflow.
- Set rust-version to 1.98; keep the provisional API and unpublished package.
- Preserve the stable Windows job and name/commands. Add a separate 1.98.0 job
  for locked all-target check, workspace tests and warnings-denied rustdoc.
  Keep formatting/Clippy on stable to avoid two formatter policies.
- Record each job's checkout/compiler/Cargo; preserve read-only permission,
  pinned checkout, timeout and PowerShell failure propagation.
- Run the locked local baseline after the manifest change and inspect metadata.
  Verify quickstart and identical independent source on the floor.
- Run reviewed actionlint 1.7.12; audit links, rendered changed documents,
  source widths and complete diff. Record Codex review, ordinary-push main
  and inspect both exact-revision jobs.

## Alternatives, risks and stopping point

Latest-stable-only leaves a moving setup prerequisite. Searching lower compilers
adds experiments without an identified consumer need. Two formatting/Clippy
versions couple style to old tooling; use floor functional checks and current
stable's full development baseline. No runtime/API/dependency change, toolchain
default override, platform expansion or API freeze. Intermediate versions are
not individually tested. Hosted images and stable float. If floor installation
or checks fail, retain research without publishing an unsupported claim.

## Result

Implemented; local verification and source review pass. Input main d6999d1a0891664c5bf844a55b276513befd7e88 matches
refreshed origin/main. Input locked Cargo baseline (418 tests), eighteen tool
tests, pinned quality and exact stable hosted run 48160752754 pass.

Post-manifest named-floor checks pass the same 418 tests, four focused and four
identical independent tests/check/Clippy/run/metadata. Cargo reports rust_version
1.98. Stable workflow prefix is unchanged; actionlint and source/document
checks pass. Root and independent Codex accept exact implementation tree
ed3f3824687e07ebd1a4f6cbc88ad4803f4bd12d without findings; the accepted and
committed patches match. Ordinary fast-forward push publishes
78199b90f48e1b38a563a5d8e701a3b713823cd5. Exact run 48408256480 passes both
Windows jobs: floor eleven steps/418 tests; stable twenty steps/418 workspace
plus separate fourteen adapter/five sample tests. All 222 sample lines match
input. Fifteen rendered documents, whole-tree widths and 1,215 relative paths/
118 fragments/373 test references pass. This four-document evidence completion
preserves all source/workflow inputs and receives separate document/diff and
exact published-head inspection. Final head/result is retained in automation
memory. Stop after this one verified support increment.
