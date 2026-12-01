# ADR-0053: Immutable host configuration inspection

- Status: Implemented; local evidence and source review accepted by Codex
- Date: 2026-12-02
- Scope: RFF-LIB-REQ-027 revision 1

## Context

After a ConfigurationTable moves into Runtime, a host can replace or roll back
its contents but cannot inspect the active snapshot without invoking work or a
message callback. A status display or a serial host policy comparing a staged
request with current configuration would otherwise need an application cache
or a duplicate host ledger. Neither supplies a direct current owner observation.

## Decision

Expose `configuration(&self) -> Option<ApplicationConfigurationView<'_>>` through
Runtime and MessagingRuntime. Reuse the existing immutable view of the original
acceptance revision and used bytes. Generalize its documentation to cover host
and callback borrowing without renaming the existing public type.

Inspection requires no application trait bound or lifecycle state, invokes no
callback or validator, and changes no inbox, revision or rollback history. None means no
owned table; Some with empty bytes means a configured empty table. A live view
borrows its owner, preventing exclusive owner operations until its last use.
Copied revision/bytes are caller-owned observations and do not refresh.

## Alternatives

- Expose the table: leaks validator and storage-bound details and broadens the
  public boundary beyond the needed snapshot.
- Return owned bytes: adds allocation and copying when a shared borrow suffices.
- Invoke an observation callback or maintain a parallel ledger: adds effects or
  synchronization obligations to a read-only host operation.
- Add conditional activation now: defer its expected-version, rollback and
  result policy. This increment supplies inspection, not a new activation rule.

## Evidence and consequences

Existing ADR-0018, ADR-0050 and the snapshot/owner contracts are the design
authority. Six public-only tests and identical independent-package checks
exercise both owners, lineage, lifecycle retention and borrowing. The
[focused review](../verification/HOST_CONFIGURATION_REVIEW.md) records passing
local checks, borrowing probes and source review. No dependency or mutable
access is added. Exact hosted acceptance remains separate.

## Risks and revisit conditions

Revisions are table-local acceptance identifiers. Rollback restores an older
revision; comparing a copied revision is not an intervening-change detector,
origin authentication or an atomic transaction. Revisit for concurrent hosts,
history-generation tokens, conditional activation or a view naming change
justified by broader API evolution.
