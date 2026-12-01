# Immutable host configuration inspection

## Objective and context

Expose the active snapshot directly to the host after its table moves into
either runtime owner. Current callbacks already receive the required immutable
view, but host status and serial policy otherwise need an artificial callback
or duplicate state. ADR-0053 compares the alternatives. RFF-LIB-REQ-027 revision
1 defines this additive behavior before implementation.

## Acceptance and components

- Add configuration accessors to Runtime and MessagingRuntime, reusing the
  existing view type and snapshot mapping without mutable table exposure.
- Verify absence/empty content, lineage through rejection/rollback/replacement,
  callback-free inspection, lifecycle/failure retention and untouched queues.
- Add positive and negative borrowing evidence for both owners. Verify identical
  public-only integration source in an independent path-dependent package.
- Run locked Cargo baseline, warnings-denied rustdoc, eighteen quality-tool
  tests and the pinned report. Inspect function/hotspot/expression metadata,
  Rust widths, Markdown links/rendering and the complete diff.
- Record exact evidence, independent Codex review and limitations, commit on
  main, fast-forward push, then inspect exact hosted CI.

## Risks and stopping point

Preserve existing callback borrows while avoiding duplicate snapshot mapping.
Rollback restores an acceptance revision and cannot expose every intervening
change. Do not add conditional activation, history tokens or a renamed view.
Stop after this one documented, tested and reviewed inspection capability.

## Result

Both owner accessors and one shared private view constructor are implemented.
Six focused and identical independent-consumer tests, nine doctests, all 375
workspace tests, eighteen tool tests and the pinned report pass. Negative
borrowing probes produce E0502; corrected counterparts and the guide snippet
compile. Root and independent Codex accept source/diff review without findings.
The [focused record](docs/verification/HOST_CONFIGURATION_REVIEW.md) records
exact commands, independent package/hash, advisory review and limitations.
Final documentation review, publication and exact hosted inspection follow;
no other behavior is added.
