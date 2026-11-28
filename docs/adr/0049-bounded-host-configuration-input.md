# ADR-0049: Bounded host configuration input

- Status: Accepted for the experimental host consumer
- Date: 2026-11-29
- Requirement: RFF-LIB-REQ-024 revision 1

## Context

The configuration table validates opaque bounded bytes and preserves
active/rollback state on rejection. Runtime replacement occurs between work
callbacks. Existing public examples supply literal bytes, leaving downstream
developers without a runnable finite-input recipe. Stage 5 and ADR-0025 favor
closing that concrete integration gap.

## Decision

Add one public-only example using a mission-specific two-byte format: schema
version 1 and percent 0..100. Read through std::io::Read into three inline
bytes, reserving the extra byte to detect overflow. Accumulate short reads,
pass only nonempty buffers and require observed Ok(0) before activation.
Stop immediately on overflow or any returned error. Retain original I/O errors;
check impossible reported counts before arithmetic/indexing. A compliant
reader needs at most three calls: two positive one-byte reads plus EOF, or
three positive reads ending in overflow. No Interrupted retry loop is hidden.

After a complete bounded read, call existing Runtime::replace_configuration;
its retained validator checks length, version and range. The host separately
invokes work and inspects its owned observation. Default execution demonstrates
acceptance, rejection, rollback and subsequent fresh revision. An optional file
path uses the same loader. The library keeps opaque configuration bytes and
adds no parser, file service or dependency.

## Alternatives considered

- Whole-source read_to_end or std::fs::read: simple but unbounded allocation
  for external input. A three-byte overflow probe provides the needed bound.
- read_exact of two bytes or take(2): neither alone proves the source has no
  trailing data. Explicit EOF/overflow observation distinguishes both cases.
- Framed multi-record input with retained retry state: requires framing and
  source-position policies absent from this single-input need. Defer rather
  than copying command internals.
- Generic library loader or serializer: mission schema and host I/O do not
  justify extending the core public surface. Keep this policy in the consumer.

## Evidence

Existing ADR-0017/0018 and configuration tests govern activation, validation,
rollback and work visibility. Official Rust Read documentation describes short
reads, EOF observations, errors and blocking limits; the source register records
the accessed version. The focused review records actual execution and review.

## Consequences and risks

Input storage and read invocation counts are bounded; reader, validator and
callback execution time is not. Ok(0) is an observation, not proof the source
cannot later grow. This is neither an atomic file snapshot nor durable or
authenticated activation. An error may consume a prefix: retry requires a fresh
or explicitly reset source, not reading the suffix as a new complete input.
The format belongs only to this mission example and has no CCSDS claim.

## Revisit conditions

Revisit when a concrete consumer requires multiple records, nonblocking reads,
retained interrupted-read progress, a larger schema, stable interchange or
persistent activation. Define those semantics and bounds before generalizing.
