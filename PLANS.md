# Current bounded plan

## Objective and context

Connect actual one-command file input to the existing configuration-command
consumer under RFF-LIB-REQ-026 revision 2 / ADR-0062. Its fixed scenario already
demonstrates staged requests, exclusive activation and retained results; the
separate configuration-input example replaces directly. A downstream developer
needs the complete file-to-command-to-activation path without private sample
code or a new framework service.

## Acceptance criteria

- Preserve all existing histories and the exact no-argument transcript.
- Optional one-file path; exactly three bytes, four inline scratch bytes,
  observed EOF, at most four conforming reads. Reject framing/read/count errors
  before admission and preserve original I/O sources without automatic retry.
- Separate read, admission, dispatch, activation, result and peer-observation
  turns. Semantic rejection remains a normal result with unchanged configuration.
- Stop both applications and flush on normal completion. Propagate other errors;
  do not imply cleanup on error, partial-write retry or durable delivery.
- Focused tests and default run, real-file cases and identical independent
  binary check/Clippy/test/run/metadata/bytes/SHA256/output comparison.
- Locked baseline, tool tests, pinned before/after quality, width/link/rendered
  document checks, complete source/diff and independent Codex review, ordinary
  main publication and exact stable/floor hosted inspection.

## Alternatives, risks and stopping point

Compare a bounded one-file driver, reusing the direct loader and a generic
ingress service. Select a small local reader returning an owned request; direct
replacement bypasses the selected command path and a service lacks a common
multi-consumer policy. No library API, dependency or existing example changes
outside configuration_commands are required. Input must not be authenticated
merely because it is framed. A file can change after observed EOF; blocking I/O,
callbacks and writers impose no deadline.

Stop after this one verified input increment. Rollback removes only this run's
reader/driver/tests and documentation updates; keep the original command path.

## Status

Clean input main dbbdee0d269d78a1dd4f45c623544c397e83dd55 matches refreshed
origin/main. Input hosted run 48978171861 passes both configured jobs. Input
locked baseline passes 428 tests and final baseline passes 439. Twenty-one
focused/identical-independent tests, ten paired real-file/CLI cases and default
stdout preservation pass on named Rust 1.98.0. Eighteen tool tests and same-
history pinned before/after quality pass. Requirements and decision precede
source edits. Root/independent source review finds no actionable issue; final
source/document/diff acceptance precedes ordinary main publication and exact
stable/floor hosted inspection. Record final SHA/results in automation memory
and the end-of-run report; stop after this one coherent increment.
