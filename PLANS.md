# Current bounded plan

## Objective

Verify RFF-LIB-REQ-014 revision 1 across subscriber failure while a
command reply is pending. Failure and a successful stop can both prevent
enqueue. Only the stopped subscriber can restart. Keep the existing
correlated Retry and Cancel policy and both executable modes.

## Acceptance and verification

- Exercise failure after a full inbox rejects a reply. Check the original
  error, retained operation, result gate, matching cancellation, absence
  of peer replay and progress with the same busy request.
- Contrast a stopped target with that failure. Restart and retry only the
  missing destination even if stop cleared the previously accepted copy.
- Add histories to the standalone command example and explain the host
  decision in its guide. Run the locked baseline, quality report, identical
  independent consumer and actual file cases. Review source, rendered
  documents, links, diffs and both hosted jobs at the published revision.

## Stopping point

Keep the change to tests, guidance and evidence. Remove the new cases
and guidance together if the policy changes. No runtime migration or
automatic abandonment. The serial host must still decide when to cancel.

## Status

The [focused review](docs/verification/COMMAND_SESSION_REVIEW.md#pending-replies--2026-12-23)
records 480 passing tests, 37 identical independent histories and matching
outputs. Automatically dropping pending state on Unavailable failed only
the two new tests in an isolated copy.
Codex accepted the change at `234102279e0170649952d01adf1004133f96d0f0`
after both jobs passed in Windows run 51064448369.
