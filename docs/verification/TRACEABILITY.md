# Verification traceability

## Stage 5 pending command replies — 2026-12-23

RFF-LIB-REQ-014 revision 1 has two additional histories in the
[command example](../../examples/command_session.rs).

- `failed_subscriber_keeps_reply_pending_until_matching_cancel_dispatches`
  checks failure during partial acceptance, retry, gated cancellation,
  same-ID resubmission and a stale control.
- `retry_after_subscriber_restart_skips_a_peer_copy_cleared_by_stop`
  checks restart, retained enqueue history and completion without replay.

The [review](COMMAND_SESSION_REVIEW.md#pending-replies--2026-12-23)
records independent execution and the isolated regression probe.

## Stage 5 inbox fullness — 2026-12-21

RFF-LIB-REQ-037 revision 1 / [ADR-0068](../adr/0068-inbox-fullness.md).
The [review](INBOX_INSPECTION_REVIEW.md#inbox-fullness--2026-12-21) covers
the original domains, independent consumers and executable rustdoc example.

| Contract | Evidence |
| --- | --- |
| Logical limit | `spare_storage_does_not_raise_the_inbox_limit` forces spare backing storage at a one-message limit and checks rejection and reuse. |
| Independent occupancy | `all_bounded_publication_dequeue_sequences_match_reference_history` and `all_bounded_publication_stop_restart_sequences_match_reference_history` compare fullness with outstanding deliveries at each existing state check. |
| Shared limit and lookup | `standalone_front_preserves_full_fifo_across_dequeue_and_refill` checks two topics, unknown ID and reuse. `runtime_inspection_distinguishes_unknown_from_empty_and_reserves_nothing` checks the runtime error ID. |
| Shared access | `routing_compares_topics_but_inspection_borrows_without_comparison` checks fullness during a live head borrow with zero additional comparisons. |
| No reservation | `a_relay_can_fill_the_last_slot_after_the_host_observes_space` checks a stale observation, a rejected offer and both earlier samples in FIFO order. |
| Lifecycle | `nonrunning_inboxes_have_space_but_reject_delivery` checks Registered, stop, restart, failure, exact discards and a full peer. |
| Consumer decisions | `full_recorder_holds_relay_input_until_one_slot_opens` and `full_relay_pauses_the_iterator_until_after_forwarding` exercise the query under repeated deferral. |

## Stage 5 composition admission — 2026-12-20

RFF-LIB-REQ-002 revision 3 / [ADR-0067](../adr/0067-composition-admission.md).
The [driver](../../examples/composition.rs) retains the
[previous histories](#stage-5-composition-burst--2026-12-19).
The [review](COMPOSITION_REVIEW.md#command-admission--2026-12-20)
compares both binaries across all three modes and rejected inputs.

| Contract | Additional evidence |
| --- | --- |
| No advance while full | `full_relay_pauses_the_iterator_until_after_forwarding` compares pull counts at every turn, including two pauses, and observes one flush. |
| FIFO and budget | `finite_sequences_drain_in_order_across_repeated_pauses` checks 1 through 64 commands with duplicates, exact output order and three turns per value. |
| Late rejection | `malformed_fifth_command_stops_before_the_next_argument` checks six prior turns, command position, error kind and one unconsumed argument. |
| Input format | `percentage_arguments_accept_only_bounded_decimal_input` checks both endpoints, padding, signs, whitespace, length, character set and range. |
| Arithmetic | `overflowing_turn_budget_never_pulls_a_command` checks rejection with no trace or iterator advancement. |

## Stage 5 composition burst — 2026-12-19

RFF-LIB-REQ-002 revision 2 / [ADR-0066](../adr/0066-composition-burst.md).
The [composition example](../../examples/composition.rs) retains the four
[direct tests](#stage-5-independent-application-composition--2026-10-21).
The [review](COMPOSITION_REVIEW.md#composition-burst--2026-12-19) covers
both executable modes, argument rejection and the independent binary.

| Contract | Additional evidence |
| --- | --- |
| Backpressure | `full_pipeline_waits_for_drain_then_resumes_in_order` checks repeated holds, unchanged counts and states, ordered resume, last drain and idle. |
| Sink lifecycle | `burst_rechecks_the_sink_and_never_replays_stop_discarded_output` checks initial wait, stop clearing one accepted copy, restart and only the next output. |
| Sink rejection | `deferred_invalid_sink_input_still_fails_and_blocks_the_relay` checks the typed error after drain, Failed sink and explicit relay abandonment. |
| Relay rejection | `invalid_burst_command_fails_only_the_relay_and_clears_its_tail` checks the typed error, one discard, healthy sink and retained output. |
| Complete run | `four_commands_use_twelve_turns_and_drain_each_value_once` checks every action, queue count and drain value. |
| Trace failure | `burst_returns_the_writer_error_after_a_partial_trace` checks the accepted prefix and original I/O error kind. |

## Stage 5 relay backpressure — 2026-12-18

RFF-LIB-REQ-036 revision 2 / [ADR-0065](../adr/0065-relay-backpressure.md).
The [review](INBOX_INSPECTION_REVIEW.md#relay-backpressure--2026-12-18)
retains the six revision 1 histories and checks these five additions to
the [same public consumer](../../tests/inbox_inspection.rs).

| Contract | Evidence |
| --- | --- |
| Full destination | `full_recorder_holds_relay_input_until_one_slot_opens` repeats the wait, rejects a newer input, frees one slot and observes 20, 21, 12 in order. |
| Lifecycle and cleanup | `relay_rechecks_start_stop_and_restart_without_replaying_cleared_samples` distinguishes both waits. Recorder stop clears one accepted copy while the next input stays with the relay. |
| Terminal destination | `failed_recorder_leaves_relay_input_for_explicit_abandonment` checks the error ID, retained output, running relay and one discard on explicit relay stop. |
| Empty relay | `empty_relay_checks_its_own_lifecycle_before_any_destination_wait` returns ordinary empty or stopped rejection even with a registered recorder. |
| Bypassing the host check | `direct_relay_dispatch_consumes_input_and_fails_on_rejection` checks both full and unavailable callback errors, terminal relay, zero queued discards and unchanged recorder count. |

## Stage 5 shared inbox head inspection — 2026-12-17

RFF-LIB-REQ-036 revision 1 / [ADR-0064](../adr/0064-shared-inbox-head.md).
The [focused review](INBOX_INSPECTION_REVIEW.md) records the public-only
consumer, independent package, compiler probes and source review.

| Contract | Evidence in the inbox inspection consumer |
| --- | --- |
| Typed endpoint lookup and FIFO | `standalone_front_preserves_full_fifo_across_dequeue_and_refill` checks unknown and empty, mixed topics, empty and full-length payloads, repeated borrows, saturation and reuse. |
| No topic comparison during inspection | `routing_compares_topics_but_inspection_borrows_without_comparison` observes equality during publication and zero calls during inspection with a zero-byte payload bound. |
| Payload-specific output gate | `same_topic_channels_gate_only_the_current_output_and_preserve_fifo` allows a voltage head while temperature is pending, then defers a temperature head twice without skipping to voltage. Draining permits ordered resume. |
| Peer progress and callback enqueue | `relay_callback_can_append_behind_a_deferred_voltage_head` verifies the relay's head reaches the recorder behind an older sample. |
| State, identity and stale copies | `runtime_inspection_distinguishes_unknown_from_empty_and_reserves_nothing` checks an unknown position, Registered, stop clearing two records, lifecycle rejection, empty restart and retained peer input. |
| Callback failure | `malformed_head_still_fails_dispatch_and_discards_only_the_selected_tail` checks the typed error, one discard, terminal empty inbox, retained output and peer head. |
| Owner borrow | Both accessors have compile-fail doctests. Standalone compiler checks isolate E0502 at dequeue and dispatch and compile corrected counterparts. |

## Stage 5 retained configuration-result output — 2026-12-16

RFF-LIB-REQ-035 revision 1 /
[ADR-0063](../adr/0063-retained-configuration-result-output.md) composes the
existing public configuration, messaging and shared-inspection APIs in a
separate consumer. The [focused review](CONFIGURATION_RESULT_OUTPUT_REVIEW.md)
records actual baseline, identical independent-source and review evidence.

| Contract | Public-only verification |
| --- | --- |
| Request/result gates, FIFO and healthy peer progress | `deferred_output_gates_requests_preserves_fifo_and_allows_peer_progress` checks deferred controller turns, one queued command, peer configuration observations and later revision 3. |
| Explicit suffix resume and original I/O errors | `interrupted_and_would_block_return_original_errors_without_retry` checks one-call attempts, unchanged line/cursor, exact owned error identity, repeated suffix and no duplicated bytes. |
| Invalid counts preserve retained state | `zero_and_invalid_counts_retain_the_prior_prefix_and_result` checks WriteZero/InvalidData, unchanged prefix/result, repeated suffix and cursor reset only on full acceptance. |
| Semantic rejection and retained configuration lineage | `semantic_rejection_keeps_exact_owned_context_and_configuration_lineage` checks exact allocation/error identity across short write/error/resume, retained Running state, rollback to revision 1 and next acceptance at revision 3. |
| Defensive capacity and lifecycle gates | `occupied_result_gate_precedes_taking_a_staged_request` preserves both local slots before later activation; `stopped_requester_retains_request_until_explicit_restart_and_activation` preserves the request and peer work across stop/restart. |
| Separate flush error and accepted result ownership | `flush_failure_is_separate_and_does_not_restore_an_accepted_result` checks the original owned flush error, empty result slot, no extra write and later explicit flush. |

## Stage 5 configuration-command file input — 2026-12-14

RFF-LIB-REQ-026 revision 2 / [ADR-0062](../adr/0062-configuration-command-file.md)
extends the existing public-only command consumer with one bounded file request.
The [focused review](CONFIGURATION_COMMANDS_REVIEW.md#one-command-file-input--2026-12-14)
records local baseline, identical independent binary, real files and review.
All ten original histories remain unchanged.

| Contract | Public-only example verification |
| --- | --- |
| Argument selection and EOF before separate admission | `argument_selection_accepts_one_path_and_rejects_extras_before_io` and `short_reads_require_eof_before_the_owned_request_can_be_admitted` cover zero/one/extra arguments, four one-byte/EOF reads, then separate enqueue, dispatch and activation. |
| Malformed input and finite overflow rejection | `malformed_file_lengths_fail_before_admission_and_preserve_lineage` checks no enqueue/write/flush and retained rollback/revision lineage; `overflow_probe_stops_without_draining_an_endless_source` checks four reads without draining. |
| Exact read sources and impossible counts | `read_errors_preserve_the_owned_source_and_abandon_complete_prefixes` covers prefixes zero through three; `interrupted_and_would_block_reads_after_full_frames_are_not_retried` checks no acceptance/retry before EOF; `impossible_read_counts_are_rejected_before_indexing_or_arithmetic` checks every prefix and usize::MAX. |
| Normal semantic rejection and completion | `complete_semantic_invalid_files_retain_normal_rejection_results` checks exact schema/range outcomes, both Running states and fresh next revision; `file_driver_reports_acceptance_rejection_observation_and_shutdown` checks three exact transcripts, active snapshots, both stops and one flush. |
| Output errors preserve earlier effects | `result_write_errors_preserve_activation_effects_without_stop_or_flush` checks both accepted/rejected configuration, consumed result and retained Running states; `flush_errors_are_returned_after_both_normal_stops` checks the original Interrupted error, one flush and both Stopped states. |

## Stage 5 incomplete fan-out — 2026-12-22

RFF-LIB-REQ-034 revision 2 retains the six original histories below.
The [focused review](WORK_OUTPUT_FANOUT_REVIEW.md#terminal-failures--2026-12-22)
covers the separate host turn and independent consumer.

| Contract | Public-only verification |
| --- | --- |
| Return the original record once and resume production | `failed_target_returns_the_frozen_record_once_without_replaying_the_peer` checks the producer gate, peer drain, both configuration revisions and fresh flags. |
| Preserve outstanding peer opportunities and prior acceptance | `failed_first_target_cannot_skip_a_full_or_stopped_peer` checks full, stopped and restarted states, then stop cleanup without processing. |
| Return both flags false without an offer | `both_subscribers_can_fail_before_either_accepts` checks two failed callbacks and the empty transfer slot. |
| Preserve the record on lookup error | `typed_publication_errors_retain_the_record_and_existing_acceptance` also checks the unknown position on the new turn. |

## Stage 5 ordinary-work output fan-out — 2026-12-13

RFF-LIB-REQ-034 / [ADR-0061](../adr/0061-work-output-fanout.md) composes work,
owned output and targeted publication through public APIs. The
[focused review](WORK_OUTPUT_FANOUT_REVIEW.md) records actual independent-source,
baseline, source-quality and diff evidence. The original consumers are unchanged.

| Contract | Public-only verification |
| --- | --- |
| Partial acceptance, selected retry and captured configuration | `partial_fanout_retries_only_the_full_target_and_freezes_work_configuration` checks both producer gates, retained revision/value, exact inbox counts and no peer duplicate. |
| Unavailable destination and healthy peer progress | `unavailable_target_waits_for_restart_while_accepted_peer_keeps_progressing` checks retained state, explicit restart and no reoffer after the accepted peer processes its copy. |
| Accepted-copy cleanup retains enqueue history | `stop_clears_an_accepted_copy_without_resetting_its_acceptance_flag` checks one selected discard, preserved peer FIFO, no replay after restart and completion without selected processing. |
| Typed errors preserve ownership and flags | `typed_publication_errors_retain_the_record_and_existing_acceptance` deliberately violates the frozen target invariant and retains exact NotSubscribed/UnknownApplication errors and every queue. |
| Subscriber output and host handoff gates | `occupied_subscriber_output_defers_dispatch_until_explicit_output_taking` preserves queued records/message-call counts until explicit takes; `handoff_never_overwrites_an_occupied_host_record_and_later_production_resumes` preserves both owned records under a deliberate production-gate bypass, then resumes. |

## Stage 5 finite head disposal — 2026-12-11

RFF-LIB-REQ-033 revision 1 / [ADR-0060](../adr/0060-finite-head-disposal.md)
adds explicit abandonment of one pending agenda head regardless of due time.
The [focused review](FINITE_WORK_DISPOSAL_REVIEW.md) records actual commands,
independent source identity, review and exact-revision hosted evidence.

| Contract | Public-only verification |
| --- | --- |
| Empty/exhausted, future/final disposal and copied ownership | `empty_future_and_final_disposal_leave_observations_and_owner_unchanged` checks exact returned heads, remaining counts, order, unchanged Registered owners/event and zero clock reads. |
| Shared cursor and effects outside the agenda | `disposal_polling_and_execution_share_one_cursor_without_retracting_a_release` mixes equal-time disposal, poll release and owner execution, retains peer waiting and later invokes a previously released copy. |
| Failed direct owner and later healthy due work | `direct_host_disposes_one_failed_head_per_turn_and_preserves_peer_release_times` preserves the exact failure, discards one matching head per turn and leaves peers waiting until their original times. |
| Messaging cleanup and peer retention | `messaging_disposal_preserves_selected_cleanup_peer_fifo_and_healthy_work` checks exactly two selected discards, retained peer FIFO 11/22 and healthy work/dispatch. Both failed-owner histories finish a cancelled item due at 30 while time remains 20. |

## Stage 5 supported Rust floor — 2026-12-10

RFF-LIB-REQ-032 revision 1 is implemented by Cargo rust-version 1.98 and
separate Windows stable/floor jobs under
[ADR-0059](../adr/0059-supported-rust-floor.md). The
[focused review](RUST_SUPPORT_REVIEW.md) records metadata, the 418-test local
baseline, four identical independent quickstart tests/source/graph and workflow
validation. Hosted results must identify the exact revision in both jobs.
No library behavior or existing test meaning changes.

## Stage 5 actual command file input — 2026-12-09

RFF-LIB-REQ-014 revision 8 and [ADR-0058](../adr/0058-command-file-input.md)
define optional finite host file composition using existing reader/session/output
boundaries. Evidence is recorded in the [focused review](COMMAND_FILE_REVIEW.md).

| Contract | Verification | Evidence |
| --- | --- | --- |
| Argument and serial output policy | `file_arguments_accept_one_os_path_and_reject_extras`; `empty_file_finishes_without_a_command`; `file_records_finish_short_output_before_reading_the_next_record`; `file_records_preserve_short_read_prefixes` | 35 focused and identical independent tests pass; exact default stdout retained |
| Failure ownership and finite intake | `file_rejects_bad_or_truncated_tails_after_retaining_earlier_observations`; `file_returns_original_read_errors_without_retrying_or_issuing_a_command`; `file_rejects_overreported_input_before_any_command_effect`; `file_exhaustion_stops_at_the_256th_record_without_reading_another` | Original cause identities, earlier effects, unread record 257 and 512 read calls verified |
| Output errors and guarded turns | `file_presenter_error_preserves_original_cause_and_leaves_later_input_unread`; `file_flush_error_returns_original_cause_after_complete_output`; `file_command_retains_rejected_admission_and_detects_an_occupied_result` | Actual valid/empty/malformed/truncated/maximum/exhausted files and CLI errors agree across both binaries; 418-test locked baseline passes |

## Command outcome guidance — 2026-12-08

The [command outcome guide](../COMMAND_OUTCOMES.md) supports existing
RFF-LIB-REQ-001 typed-error guidance without changing any behavioral requirement.
Public callback/outcome rustdoc and entry guides distinguish expected negative
decisions from terminal callback errors. Existing quickstart and composition
tests retain their strict fault policies; configuration-aware decisions and
command-session result/gate/retry histories provide the other supported policies.
The [focused review](COMMAND_OUTCOMES_REVIEW.md) maps each claim to actual source
and existing test names, records checks and bounds the resulting evidence.

## Consumer resource guidance — 2026-12-07

The [resource guide](../RESOURCE_BOUNDS.md) supplements existing RFF-LIB-REQ-001
resource/setup guidance without changing behavioral requirements. Source review
covers reserved records/queues, inline payload/configuration, retained agendas,
per-call reports and recovery wrappers. Existing regression tests retain their
original domains. The [focused review](RESOURCE_BOUNDS_REVIEW.md) maps the claims
to those tests, records actual checks and distinguishes capacity overflow and
source inspection from allocator instrumentation or whole-process budgets.

## Stage 5 finite work release — 2026-12-06

| Requirement | Evidence | Review |
| --- | --- | --- |
| RFF-LIB-REQ-031 revision 1 | `empty_and_exhausted_poll_skip_time_and_release_invokes_no_work` and `polling_waits_then_releases_inclusive_and_overdue_items_in_equal_time_order` check clock counts, no callback/lifecycle effects, one-item final release and configured order. | [Finite release review](FINITE_WORK_RELEASE_REVIEW.md) |
| RFF-LIB-REQ-031 revision 1 | `direct_poll_and_execution_share_one_cursor_after_success_and_rejection` and `messaging_poll_and_execution_share_cursor_and_preserve_selected_cleanup` alternate public release and existing execution, preserving exact owner outcomes and selected cleanup. | [Finite release review](FINITE_WORK_RELEASE_REVIEW.md) |
| RFF-LIB-REQ-031 revision 1 | `direct_release_does_not_reserve_lifecycle_or_restore_rejected_work` and `messaging_lifecycle_rejection_after_release_preserves_peer_and_emits_nothing` check later rejection, final consumption and no reporting-clock/event effects. | [Finite release review](FINITE_WORK_RELEASE_REVIEW.md) |
| RFF-LIB-REQ-031 revision 1 | `direct_released_work_retains_owned_failure_and_later_event_timestamp` and `messaging_released_failure_retains_saturated_event_for_explicit_original_retry` compose existing reporting with exact non-Copy errors, separate timestamps, selected clearing, peer FIFO/work and one retained rejected event. Source review checks allocation-free cursor advancement; independent-source and full-check results are recorded in the review. | [Finite release review](FINITE_WORK_RELEASE_REVIEW.md) |

## Stage 5 finite schedule inspection — 2026-12-05

| Requirement | Verification | Record |
| --- | --- | --- |
| RFF-LIB-REQ-030 revision 1 | `empty_and_repeated_observations_do_not_read_time_or_invoke_work` checks empty/repeated inspection without lifecycle validation or effects. `waiting_and_equal_time_execution_preserve_order_and_copied_observations` checks future waiting, configured order, final exhaustion and copied ownership after schedule drop. | [Finite schedule review](FINITE_SCHEDULE_REVIEW.md) |
| RFF-LIB-REQ-030 revision 1 | `direct_rejection_and_returned_failure_advance_the_observed_head`, `messaging_rejection_consumes_only_its_item_and_keeps_peer_queues` and `messaging_failure_advances_inspection_after_exact_selected_cleanup` check both owners' exact errors, final consumption, selected clearing and retained peer FIFO/work. Existing messaging schedule tests retain waiting/order/complete coverage. | [Finite schedule review](FINITE_SCHEDULE_REVIEW.md) |
| RFF-LIB-REQ-030 revision 1 | `finite_output_gate_preserves_due_head_until_the_selected_slot_is_drained` uses inspected identity to defer three due turns without clock reads or consumption, then resumes after explicit bounded-output draining. Independent-source and full-check results are recorded in the focused review. Source review verifies the observer's allocation-free immutable lookup. | [Finite schedule review](FINITE_SCHEDULE_REVIEW.md) |

## Stage 5 returned-start failure events — 2026-12-04

| Requirement | Verification | Record |
| --- | --- | --- |
| RFF-LIB-REQ-029 revision 1 | `successful_start_preserves_both_owner_results_without_reading_time`, `direct_start_rejects_every_nonregistered_state_without_reporting`, `messaging_start_rejection_preserves_selected_and_peer_queues` and `unknown_start_identity_preserves_both_owners_without_reporting` check preserved success/lifecycle results, callback suppression, no time/event and retained queues. | [Start failure review](START_FAILURE_EVENTS_REVIEW.md) |
| RFF-LIB-REQ-029 revision 1 | `direct_start_failure_retains_owned_error_source_and_callback_effects` and `messaging_start_failure_preserves_healthy_peer_fifo_and_exact_clear_count` check non-Copy errors, source/ownership accessors, exact fields/time, terminal state, retained effects and healthy peer progress. Source review checks owner commitment/cleanup before reading time. | [Start failure review](START_FAILURE_EVENTS_REVIEW.md) |
| RFF-LIB-REQ-029 revision 1 | `saturated_direct_start_event_keeps_original_record_for_explicit_retry` and `saturated_messaging_start_event_keeps_error_and_never_restarts_failed_record` check original timestamps, older FIFO records and later rejection without duplicate reporting. `partial_start_retains_primary_diagnostic_and_every_reverse_cleanup_failure` composes one primary and two separate cleanup reports with explicit bounds. Identical independent-source results are recorded in the focused review as completed. | [Start failure review](START_FAILURE_EVENTS_REVIEW.md) |

## Stage 5 conditional configuration consumer — 2026-12-03

| Requirement | Verification | Record |
| --- | --- | --- |
| RFF-LIB-REQ-028 revision 1 | `expectation_is_captured_at_dispatch_and_activation_is_a_separate_turn` checks queued-before-replacement dispatch capture and separate activation. `conflict_skips_validation_and_preserves_rollback_and_revision_allocation` checks correlation, expected/current revisions, skipped validation, retained rollback and fresh revision. | [Conditional configuration review](CONDITIONAL_CONFIGURATION_REVIEW.md) |
| RFF-LIB-REQ-028 revision 1 | `equal_content_replacement_conflicts_but_rejected_replacement_does_not` checks acceptance identity rather than byte equality. `rollback_to_expected_snapshot_allows_activation_above_retained_high_water` checks deliberate rollback equality, consume-once history and fresh revision. `matching_semantic_rejection_retains_exact_owned_typed_error_and_source` checks the matched validator error and source chain. | [Conditional configuration review](CONDITIONAL_CONFIGURATION_REVIEW.md) |
| RFF-LIB-REQ-028 revision 1 | `request_and_result_gates_preserve_controller_fifo_and_peer_progress` and `full_result_slot_retains_request_staged_by_direct_dispatch` check both bounded gates and peer work. `stop_restart_preserves_and_rechecks_the_original_expectation` checks lifecycle retention and resumed conflict. `terminal_callback_failure_retains_request_and_clears_only_selected_tail` checks terminal deferral, selected cleanup and peer progress. Execution results and identical independent-source evidence are recorded as completed in the focused review. | [Conditional configuration review](CONDITIONAL_CONFIGURATION_REVIEW.md) |

## Stage 5 host configuration inspection — 2026-12-02

| Requirement | Verification | Record |
| --- | --- | --- |
| RFF-LIB-REQ-027 revision 1 | `unconfigured_inspection_needs_no_callbacks_or_application_trait` and `configured_empty_inspection_needs_no_callbacks_or_application_trait` distinguish None/empty Some through both owners without Application bounds; the direct runtime has no registrations. Repeated reads do not call the validator. | [Host configuration review](HOST_CONFIGURATION_REVIEW.md) |
| RFF-LIB-REQ-027 revision 1 | `direct_inspection_preserves_rejection_rollback_and_acceptance_lineage` and `messaging_inspection_preserves_rejection_rollback_and_acceptance_lineage` check used bytes, copied observations, rejection/oversize, original rollback revision, consume-once history and fresh acceptance without callbacks. | [Host configuration review](HOST_CONFIGURATION_REVIEW.md) |
| RFF-LIB-REQ-027 revision 1 | `direct_host_and_work_views_agree_across_stop_restart_and_returned_failure` and `messaging_host_inspection_preserves_fifo_and_peer_progress_after_failure` check lifecycle/failure retention, selected cleanup, peer FIFO and current host/work/message agreement. Accessor doctests and inspected E0502 probes check both owner borrows; corrected counterparts compile. Identical independent tests pass. | [Host configuration review](HOST_CONFIGURATION_REVIEW.md) |

## Source-quality tooling and refactor — 2026-12-01

| Requirement | Verification | Record |
| --- | --- | --- |
| RFF-QUALITY-REQ-001 revision 1 | Eighteen maintained Python tests in tools/tests/test_code_quality.py cover Rust syntax/function matching, real parameters, test scopes, grouping, unavailable metrics, version/error invalidation and Git merge/window/rename/shallow semantics. Exact before/after reports cover every tracked Rust file with the same analyzer hashes/history. | [Quality review](CODE_QUALITY_REVIEW.md) |
| RFF-QUALITY-REQ-001 revision 1 | Twelve unchanged callback-publication histories plus full and identical independent-consumer checks retain enqueue/retry/cancellation/failure observations after the responsibility split. Measured handle cognitive estimate 16 to 3, new helpers at most 4; residual advisory signals remain explicit. | [Quality review](CODE_QUALITY_REVIEW.md) |

## Stage 5 command-driven configuration — 2026-12-01

| Requirement | Verification | Record |
| --- | --- | --- |
| RFF-LIB-REQ-026 revision 1 | `request_dispatch_and_activation_are_separate_from_current_observations` checks staging, explicit activation, copied observations and later message/work visibility. `request_and_result_gates_preserve_command_fifo_and_peer_progress` checks both gates and independent peer progress. `full_result_slot_preserves_a_request_staged_by_direct_dispatch` checks no request take while a prior result remains. | [Configuration commands review](CONFIGURATION_COMMANDS_REVIEW.md) |
| RFF-LIB-REQ-026 revision 1 | `semantic_rejections_preserve_running_rollback_and_revision_lineage` checks schema/range rejection, Running state, consume-once rollback and fresh revision. `idle_activation_and_repeated_ids_only_allocate_explicit_acceptances` checks idle turns and repeated correlation bytes. `rejection_result_owns_the_exact_typed_source_after_mission_destruction` checks owned typed errors and source chains. | [Configuration commands review](CONFIGURATION_COMMANDS_REVIEW.md) |
| RFF-LIB-REQ-026 revision 1 | `malformed_frames_fail_and_clear_only_the_selected_queued_tail` checks framing failure and selected cleanup. `stop_retains_request_until_restart_and_explicit_host_activation` checks lifecycle deferral. `occupied_callback_failure_retains_first_request_for_explicit_disposal` checks retained effects and terminal deferral after bypassing the host gate. `demonstration_reports_staging_activation_rejection_and_separate_observations` checks stdout. | [Configuration commands review](CONFIGURATION_COMMANDS_REVIEW.md) |

## Stage 5 dispatch-time configuration — 2026-11-30

| Requirement | Verification | Record |
| --- | --- | --- |
| RFF-LIB-REQ-025 revision 1 | `queued_command_uses_dispatch_configuration_and_publishes_a_typed_decision` checks queued-before-activation policy, borrowed view across publication, and separate reply processing under a later snapshot. `rejected_replacement_rollback_and_restart_preserve_configuration_lineage` checks rejected replacement, original rollback revision, fresh acceptance, restart and ordinary-work agreement. | [Message configuration review](MESSAGE_CONFIGURATION_REVIEW.md) |
| RFF-LIB-REQ-025 revision 1 | `absent_configuration_and_configured_empty_bytes_are_distinct` distinguishes None from empty Some with the default representation. `saturated_peer_preserves_older_reply_and_reports_only_enqueue_acceptance` checks bounded fan-out and retained peer content. | [Message configuration review](MESSAGE_CONFIGURATION_REVIEW.md) |
| RFF-LIB-REQ-025 revision 1 | `returned_failure_preserves_owned_error_peer_reply_and_configuration_history` and `event_reporting_uses_the_same_configured_failure_and_cleanup_path` check exact owned errors, selected clearing, peer progress and retained table history through both dispatch paths. `empty_and_nonrunning_dispatches_do_not_invoke_configuration_consumers` checks callback suppression. The accessor compile-fail probe checks borrowed-byte escape rejection; corrected borrowing compiles separately. | [Message configuration review](MESSAGE_CONFIGURATION_REVIEW.md) |

## Stage 5 bounded host configuration input — 2026-11-29

| Requirement | Verification | Record |
| --- | --- | --- |
| RFF-LIB-REQ-024 revision 1 | `short_reads_require_eof_and_activation_waits_for_explicit_work` checks three nonempty-buffer reads, observed EOF and a later work observation. `malformed_inputs_preserve_active_rollback_and_revision_lineage` checks empty/truncated/version/range/extra input and unchanged active/rollback/high-water behavior. | [Configuration-input review](CONFIGURATION_INPUT_REVIEW.md) |
| RFF-LIB-REQ-024 revision 1 | `io_errors_preserve_the_owned_source_and_abandon_valid_prefixes` checks original non-Copy source identity after zero/one/two prefix bytes. `interrupted_read_is_returned_without_hidden_retry_or_activation` checks Interrupted/WouldBlock with no hidden retry. `overflow_stops_after_the_probe_without_draining_the_source` and `impossible_read_counts_are_rejected_before_arithmetic_or_indexing` check finite reads and defensive count validation. | [Configuration-input review](CONFIGURATION_INPUT_REVIEW.md) |
| RFF-LIB-REQ-024 revision 1 | `validation_source_chain_and_error_precedence_are_preserved` checks exact typed sources and percent endpoints. `demonstration_stdout_records_acceptance_rejection_rollback_and_shutdown` checks deterministic stdout. Eight identical-source independent tests and valid/range/truncated/overflow actual-file runs pass as recorded. | [Configuration-input review](CONFIGURATION_INPUT_REVIEW.md) |

## Stage 5 bounded startup and cleanup consumer — 2026-11-28

| Requirement | Verification | Record |
| --- | --- | --- |
| RFF-LIB-REQ-023 revision 1 | `complete_start_waits_for_explicit_reverse_shutdown` checks ordered startup, Running states before explicit shutdown and reverse successful stop order. `each_start_failure_cleans_only_successful_prefix_and_keeps_failed_effect` checks first/middle/last failures, untouched suffix, failed-start effects and exact prefix cleanup. | [Startup/cleanup review](STARTUP_CLEANUP_REVIEW.md) |
| RFF-LIB-REQ-023 revision 1 | `partial_start_retains_primary_and_multiple_owned_cleanup_sources` checks original non-Copy errors, sources, bounded report ordering and retained ownership after runtime destruction. `cleanup_continues_after_error_to_an_earlier_successful_stop` and `explicit_shutdown_keeps_all_errors_and_finishes_the_reverse_sequence` check continued cleanup after errors in partial and complete startup paths. | [Startup/cleanup review](STARTUP_CLEANUP_REVIEW.md) |
| RFF-LIB-REQ-023 revision 1 | `lifecycle_rejection_never_adds_the_rejected_application_to_cleanup` checks rejected-start callback suppression and exclusion from cleanup. `demonstration_reports_deterministic_success_and_secondary_failures` checks exact stdout. Identical source is checked as an independent binary as recorded. | [Startup/cleanup review](STARTUP_CLEANUP_REVIEW.md) |

## Stage 5 host elapsed-clock integration — 2026-11-27

| Requirement | Verification | Record |
| --- | --- | --- |
| RFF-LIB-REQ-022 revision 1 | `host_mapping_preserves_elapsed_seconds_and_nanoseconds`, `host_mapping_at_origin_is_zero`, `host_mapping_before_origin_saturates_without_changing_origin` and `host_mapping_does_not_clamp_regressing_observations` check exact conversion and defined anomaly behavior. `host_observation_uses_retained_origin_between_native_samples` brackets the actual Clock entry point without waiting. | [Host-clock review](HOST_CLOCK_REVIEW.md) |
| RFF-LIB-REQ-022 revision 1 | `controlled_turn_waits_then_runs_at_equality_without_duplicate_work` and `overdue_turn_coalesces_and_lifecycle_rejection_keeps_consumption` check the identical host turn under manual time. `live_clocks_support_finite_public_polling_without_timing_thresholds` checks new/Default through public-only finite polling. The identical binary is verified independently as recorded. | [Host-clock review](HOST_CLOCK_REVIEW.md) |

## Stage 5 returned-stop failure events — 2026-11-26

| Requirement | Verification | Record |
| --- | --- | --- |
| RFF-LIB-REQ-021 revision 1 | `direct_and_messaging_success_preserve_stop_results_without_reporting`, `direct_and_messaging_reject_every_non_running_state_without_reporting` and `unknown_identity_rejects_both_owners_without_reporting` check success types, exact success clearing and callback/clock/event suppression. | [Stop-event review](STOP_FAILURE_EVENTS_REVIEW.md) |
| RFF-LIB-REQ-021 revision 1 | `direct_failure_preserves_typed_error_and_healthy_peer_work` and `messaging_failure_clears_selected_inbox_and_preserves_peer_fifo` check original non-Copy errors, accessors/source chains, one timestamp, exact selected clearing and healthy peer FIFO/work. | [Stop-event review](STOP_FAILURE_EVENTS_REVIEW.md) |
| RFF-LIB-REQ-021 revision 1 | `saturated_stop_event_retains_original_record_for_explicit_retry`, `later_failed_stop_cannot_duplicate_reporting` and `equal_slot_foreign_identity_affects_only_receiving_owner` check rejection, original-timestamp retry, duplicate suppression and retained identity-origin limits. Identical source is checked independently as recorded. | [Stop-event review](STOP_FAILURE_EVENTS_REVIEW.md) |

## Stage 5 runnable command diagnostics — 2026-11-25

| Requirement | Verification | Record |
| --- | --- | --- |
| RFF-LIB-REQ-014 revision 7 | `diagnosed_failure_preserves_error_cleanup_and_accepted_peer_replies` checks exact callback error, cleared tail, timestamp, admitted event, no false command result and healthy subscriber replies. | [Command diagnostic review](COMMAND_SESSION_REVIEW.md#message-failure-diagnostics-follow-up) |
| RFF-LIB-REQ-014 revision 7 | `rejected_diagnostic_retries_original_timestamp_once_after_space_opens` and `occupied_result_suppresses_diagnosed_dispatch_clock_and_event` check bounded retention, saturation, no duplicates and occupied-result suppression. | [Command diagnostic review](COMMAND_SESSION_REVIEW.md#message-failure-diagnostics-follow-up) |
| RFF-LIB-REQ-014 revision 7 | `diagnostic_write_retry_preserves_fifo_suffix_and_peer_progress`, `compact_diagnostic_rendering_fits_supported_field_bounds` and the extended exact transcript check output ownership, FIFO staging, errors, field bounds and peer progress. The identical independent binary retains all prior histories and transcript prefix. | [Command diagnostic review](COMMAND_SESSION_REVIEW.md#message-failure-diagnostics-follow-up) |

## Stage 5 message-callback failure events — 2026-11-24

| Requirement | Verification | Record |
| --- | --- | --- |
| RFF-LIB-REQ-020 revision 1 | `empty_and_successful_dispatch_do_not_read_clock_or_emit_events`, `every_non_running_state_rejects_without_callback_clock_or_event` and `unknown_identity_preserves_both_inboxes_without_reporting` check no-event outcomes, exact lifecycle errors and unchanged queues. | [Message failure review](MESSAGE_FAILURE_EVENTS_REVIEW.md) |
| RFF-LIB-REQ-020 revision 1 | `callback_failure_clears_selected_tail_and_keeps_peer_effects_and_progress` checks exact selected clearing, accepted self/peer effects, original error/source chain, one timestamp, event fields and later healthy peer work/FIFO dispatch. | [Message failure review](MESSAGE_FAILURE_EVENTS_REVIEW.md) |
| RFF-LIB-REQ-020 revision 1 | `saturated_event_retains_error_and_original_timestamp_for_explicit_retry`, `later_failed_dispatch_never_duplicates_the_recorded_event` and `equal_slot_foreign_identity_reports_only_the_receiving_application` check ownership accessors, saturation, explicit retry, no duplicate reporting and retained identity-origin limits. Identical source runs in an independent Cargo package. | [Message failure review](MESSAGE_FAILURE_EVENTS_REVIEW.md) |

## Stage 5 application-owned output handoff — 2026-11-23

| Requirement | Verification | Record |
| --- | --- | --- |
| RFF-LIB-REQ-019 revision 1 | `direct_take_moves_one_record_and_repeated_take_is_empty`, `empty_host_turns_do_not_call_the_sink_or_produce_output` and `direct_stop_restart_preserves_application_and_host_slots` check owned/empty takes, idle sink suppression and lifecycle retention. | [Owned-output review](OWNED_OUTPUT_REVIEW.md) |
| RFF-LIB-REQ-019 revision 1 | `occupied_host_defers_work_and_take_and_retains_rejected_ownership` checks occupied-host work/take deferral and exact record retention through repeated rejection and acceptance. `runnable_trace_separates_take_rejection_and_acceptance` checks the exact executable transcript. | [Owned-output review](OWNED_OUTPUT_REVIEW.md) |
| RFF-LIB-REQ-019 revision 1 | `direct_full_failure_keeps_the_old_output_for_drain_and_peer_work`, `messaging_take_and_host_gate_preserve_inboxes_and_lifecycle_output` and `messaging_full_failure_clears_only_selected_inbox_and_allows_failed_drain` check typed failure, retained output, selected clearing and peer work/dispatch. The identical independent binary exercises the same histories. | [Owned-output review](OWNED_OUTPUT_REVIEW.md) |

## Stage 5 shared application inspection — 2026-11-22

| Requirement | Verification | Record |
| --- | --- | --- |
| RFF-LIB-REQ-018 revision 1 | `direct_inspection_retains_owned_observations_across_lifecycle` and `direct_failed_application_remains_inspectable_while_peer_progresses` check ordinary owned fields across lifecycle/work, retained failure diagnostics and peer isolation. | [Inspection review](APPLICATION_INSPECTION_REVIEW.md) |
| RFF-LIB-REQ-018 revision 1 | `messaging_inspection_preserves_queues_and_in_place_lifecycle`, `messaging_work_failure_inspection_preserves_exact_selected_clearing` and `messaging_callback_failure_inspection_excludes_the_in_flight_message` check queue-preserving lookup, dispatch observations, exact selected clearing and peer FIFO progress. | [Inspection review](APPLICATION_INSPECTION_REVIEW.md) |
| RFF-LIB-REQ-018 revision 1 | `lookup_without_application_trait_retains_runtime_local_key_limits` and `configured_owner_lookup_requires_no_application_trait_bound` check generic/default/configured owners, unknown slots and documented equal-slot aliases. Four rustdoc examples and explicit negative/positive compiler probes check the borrowing boundary. Identical consumer source runs outside the workspace. | [Inspection review](APPLICATION_INSPECTION_REVIEW.md) |

## Stage 5 periodic peer work — 2026-11-18 through 2026-11-20

| Requirement | Verification | Record |
| --- | --- | --- |
| RFF-LIB-REQ-017 revision 1 | `heartbeat_keeps_its_release_and_runs_before_and_after_drain` checks exact typed failure and event, the unchanged peer release, repeated peer work with the FIFO full and after drain, and the disabled sampler. `rejected_failure_keeps_older_diagnostic_and_peer_work` checks the full-queue rejection, selected Failed state, preservation of the older record and peer work. The same source runs in an independent binary. | [Periodic peer review](PERIODIC_PEER_REVIEW.md) |
| RFF-LIB-REQ-017 revision 2 | `two_rejected_failures_retry_in_observation_order_without_duplicates` checks both failure orders, exact records, repeated full retries, healthy work with all event slots occupied, one acceptance per retry and no duplicates. `lifecycle_rejection_disables_only_selected_cursor_without_retry` checks exclusion of lifecycle rejections. The revision 1 admitted history also checks no retained retry. `runnable_trace_preserves_original_prefix_and_finishes_two_retries` checks the original prefix and completed recovery trace. Identical source runs in an independent binary. | [Two-failure retry review](PERIODIC_PEER_REVIEW.md#two-failure-retry-follow-up) |
| RFF-LIB-REQ-017 revision 3 | `priority_deferral_preserves_release_and_keeps_heartbeat_selectable` checks both sampler orders, repeated deferral, preserved release/Running state, disabled precedence, full retry, heartbeat work and an empty FIFO that still requires admission. `priority_admission_allows_later_failure_behind_the_older_queued_event` checks admission removes the gate before dequeue, exact later typed failure/timestamp and ordered recovery without duplicates. `priority_without_retention_keeps_waiting_and_lifecycle_outcomes` checks original waiting/lifecycle paths. `runnable_priority_trace_defers_then_admits_in_order` checks the exact added trace. | [Retained admission priority review](PERIODIC_PEER_REVIEW.md#retained-admission-priority-follow-up) |

## Stage 5 application progress — 2026-11-13 through 2026-11-17

[ADR-0041](../adr/0041-host-observed-application-progress.md) assigns the
progress policy to the serial host and uses the existing work failure path.

| Requirement | Verification | Record |
| --- | --- | --- |
| RFF-LIB-REQ-016 revision 1 | `fresh_sample_at_threshold_resets_window_and_rearms_warning` checks startup timing, a sample at equality, the reset window, and warnings at equality and on a late turn. `full_queue_preserves_prior_warning_and_exposes_rejected_attempt` checks the exact rejected record and suppression after draining. `returned_failure_at_threshold_skips_overdue_observation` checks the typed callback error, Failed state, single error event and later lifecycle rejection. | [Focused host progress review](HOST_PROGRESS_REVIEW.md) |
| RFF-LIB-REQ-016 revision 2 | `periodic_deferral_preserves_release_and_pre_deferral_elapsed_time` checks repeated deferral, retained output, input and release, late re-arming, a waiting poll and a warning at the adjusted threshold. `periodic_failure_at_adjusted_threshold_disables_release` checks the typed error, exact failure event, Failed state and no further release. | [Periodic deferral review](HOST_PROGRESS_REVIEW.md#periodic-deferral-follow-up) |
| RFF-LIB-REQ-016 revision 3 | `congestion_warns_at_threshold_and_rearms_after_room_is_observed` checks just before and at equality, suppression after a recorded warning, retained sample, release, input and sample window, and a late warning after rearming. `rejected_congestion_warning_preserves_older_event_and_does_not_retry` checks the exact rejected event, FIFO preservation, suppression after rejection and draining at equality. | [Congestion review](HOST_PROGRESS_REVIEW.md#downstream-congestion-follow-up) |
| RFF-LIB-REQ-016 revision 4 | `stalled_diagnostic_handoff_retries_the_head_and_preserves_queue_saturation` checks repeated exact offers, accepted queue refill, typed failure and the saturated failure event, FIFO recovery and idle output. `diagnostic_handoff_accepts_a_queued_work_failure_after_work_is_disabled` checks that an accepted failure reaches the sink after work is disabled. | [Diagnostic handoff review](HOST_PROGRESS_REVIEW.md#diagnostic-handoff-follow-up) |
| RFF-LIB-REQ-016 revision 5 | `rejected_work_failure_reenters_fifo_behind_older_diagnostics` checks full retry, admission during sink rejection, original timestamp, ordered output, failed and disabled work, and empty retry after admission. `periodic_lifecycle_rejection_has_no_failure_event_to_retry` checks the empty retry after lifecycle rejection. `diagnostic_handoff_accepts_a_queued_work_failure_after_work_is_disabled` also checks an empty retry after the original event was accepted. | [Queue retry review](HOST_PROGRESS_REVIEW.md#queue-rejected-failure-follow-up) |

## Stage 5 command clearing — 2026-11-12

[ADR-0039](../adr/0039-runnable-command-session.md#command-clearing-follow-up)
uses the existing successful stop outcome with known admissions.

| Requirement | Verification | Record |
| --- | --- | --- |
| RFF-LIB-REQ-014 revision 6 | `finite_session_prints_exact_results_and_separate_subscriber_observations` checks two named queued commands, the exact stop count, the earlier result retained through restart and an empty inbox. `stop_scenario_rejects_unexpected_backlog_before_clearing` checks refusal before stop and preservation of the earlier queued command. | [Focused command-session review](COMMAND_SESSION_REVIEW.md#command-clearing-follow-up) |

## Stage 5 framed input — 2026-11-11

[ADR-0039](../adr/0039-runnable-command-session.md#framed-input-follow-up)
separates explicit reads from the existing admission turn.

| Requirement | Verification | Record |
| --- | --- | --- |
| RFF-LIB-REQ-014 revision 5 | `short_input_read_resumes_at_the_suffix_after_returned_errors` checks the exact resumed suffix. `full_inbox_leaves_the_next_input_record_unread` checks same-ID admission, FIFO and the next staged record. `framed_input_rejects_bad_tags_and_reports_issuer_exhaustion` checks validation before issuance, finite IDs and clean EOF. `truncated_and_overreported_reads_end_intake_without_issuing_an_id` checks terminal errors. The existing exact transcript exercises the finite reader. | [Focused command-session review](COMMAND_SESSION_REVIEW.md#framed-input-follow-up) |

## Stage 5 retained ingress — 2026-11-10

[ADR-0039](../adr/0039-runnable-command-session.md#retained-ingress-follow-up)
uses a caller-owned slot and the existing targeted admission path.

| Requirement | Verification | Record |
| --- | --- | --- |
| RFF-LIB-REQ-014 revision 4 | `finite_session_prints_exact_results_and_separate_subscriber_observations` verifies gated dispatch, full rejection, same-ID admission behind older work, and distinct result and reply lines. `pending_ingress_survives_stop_and_clears_only_after_admission` verifies unavailable retention, explicit restart, acceptance and an empty turn without duplicate enqueue. | [Focused command-session review](COMMAND_SESSION_REVIEW.md#retained-ingress-follow-up) |

## Stage 5 retained subscriber output — 2026-11-09

[ADR-0039](../adr/0039-runnable-command-session.md#retained-subscriber-output-follow-up)
extends the existing cursor to each subscriber slot on the same host writer.

| Requirement | Consumer evidence | Record |
| --- | --- | --- |
| RFF-LIB-REQ-014 revision 3 | `subscriber_write_retry_preserves_independent_gates_and_line_order` verifies short writes and errors, peer staging, queued selected delivery, exact suffix, isolated slot release and ordered bytes on the same writer. The existing result and transcript tests still pass in the identical independent binary. | [Focused command-session review](COMMAND_SESSION_REVIEW.md#retained-subscriber-output-follow-up) |

## Stage 5 retained command result — 2026-11-08

[ADR-0039](../adr/0039-runnable-command-session.md#retained-command-result-follow-up)
applies a bounded accepted-byte cursor at the command-session result boundary.

| Requirement | Consumer evidence | Record |
| --- | --- | --- |
| RFF-LIB-REQ-014 revision 2 | `result_write_retry_preserves_the_slot_and_resumes_at_the_accepted_prefix` verifies short writes, typed errors, exact suffix acceptance and producer dispatch gating. The existing transcript test and independent binary compare output. | [Focused command-session review](COMMAND_SESSION_REVIEW.md#retained-command-result-follow-up) |

## Stage 5 borrowed setup recovery — 2026-11-07

The RFF-LIB-REQ-001 acceptance supplement under
[ADR-0026](../adr/0026-public-api-quickstart.md#borrowed-setup-follow-up)
applies the existing ADR-0011 attachment contract to a borrowed application.

| Requirement | Consumer evidence | Record |
| --- | --- | --- |
| RFF-LIB-REQ-001 supplement | `corrected_inbox_attachment_retains_the_original_borrowed_output` checks the typed rejection, preserved ID and lifecycle, explicit corrected attachment, dispatch and original slot observation | [Focused quickstart review](QUICKSTART_REVIEW.md#borrowed-setup-recovery-follow-up) |

## Stage 5 subscription inspection — 2026-11-06

[ADR-0040](../adr/0040-read-only-subscription-inspection.md) defines read-only
membership and the command-session startup check. The
[focused review](COMMAND_SESSION_REVIEW.md#subscription-inspection-follow-up)
records evidence separately from the original command-session checkpoint.

| Requirement | Implementation | Verification evidence |
| --- | --- | --- |
| RFF-LIB-REQ-015 | Membership query on both messaging owners and explicit command-session route checks before startup | `subscription_inspection_uses_copied_topics_and_preserves_the_queue`; `subscription_inspection_is_independent_of_runtime_availability`; `misbound_inboxes_are_reported_before_any_application_starts`; `finite_session_prints_exact_results_and_separate_subscriber_observations`; independent binary checks and exact source/output comparison |

## Stage 5 runnable bounded command session — 2026-11-05

RFF-LIB-REQ-014 revision 1 and
[ADR-0039](../adr/0039-runnable-command-session.md) define a separate
standalone executable using public APIs. The [guide](../COMMAND_SESSION.md)
and [focused review](COMMAND_SESSION_REVIEW.md) distinguish command admission,
local callback result, subscriber output and host printing. Historical consumers
and requirement meanings remain unchanged.

| Requirement | Implementation | Verification evidence | Status |
| --- | --- | --- | --- |
| RFF-LIB-REQ-014 | Tested command_session example; validated ingress, finite issuer, correlated reply, result/output gates and explicit host drains | `finite_session_prints_exact_results_and_separate_subscriber_observations`; `occupied_result_preserves_command_fifo_and_rejected_host_request`; `occupied_output_preserves_older_reply_and_gates_next_subscriber_dispatch`; `malformed_ingress_is_rejected_before_queue_or_result_effects`; `malformed_callback_bypass_retains_peer_effect_and_reports_exact_cleanup`; `direct_producer_bypass_preserves_result_before_terminal_cleanup`; `direct_subscriber_bypass_preserves_old_output_and_peer_reply`; `matching_cancel_preserves_accepted_copy_and_stale_control_preserves_new_operation`; `restart_retains_result_operation_and_issuer_while_clearing_queued_command`; `session_issuer_uses_all_nonzero_ids_and_rejects_repeated_exhaustion`; exact independent binary check/Clippy/test/run/metadata/bytes/SHA256 | Ten focused/identical independent tests, 253-test locked baseline and complete root/independent Codex review pass; exact implementation 3d171dc22d9c2661baf4d077871ebc60cad83003 hosted run 41855764215 passes all 20 steps; limits in focused record |

## Stage 5 bounded host command results — 2026-11-04

RFF-LIB-REQ-013 revision 1 and
[ADR-0038](../adr/0038-bounded-host-command-results.md) extend the correlated
consumer with capacity-one local feedback and serial host dispatch gating.
The [guide](../CORRELATED_COMMANDS.md) and
[focused review](COMMAND_RESULTS_REVIEW.md) preserve enqueue/processing and
historical snapshot boundaries. Earlier RFF-LIB-REQ-012 evidence remains dated.

| Requirement | Implementation | Verification evidence | Status |
| --- | --- | --- | --- |
| RFF-LIB-REQ-013 | One typed command result slot; host drains before next producer dispatch; defensive occupied-slot failure | `typed_results_report_busy_cancellation_and_same_id_resubmission`; `retry_results_snapshot_partial_and_completed_acceptance_after_peer_clearing`; `blocked_result_turns_preserve_command_fifo_saturation_and_peer_queues`; `malformed_command_has_no_result_and_clears_only_queued_producer_commands`; `occupied_result_bypass_fails_before_command_effects_and_preserves_old_result`; `stop_restart_retains_result_and_operation_but_unhandled_commands_have_no_result`; `routing_failure_has_no_result_while_previously_accepted_peer_effect_survives`; identical independent consumer check/Clippy/test/metadata/bytes/hash | 14 focused and identical independent tests and 243-test locked baseline pass; complete root/independent Codex review passes; exact implementation 4ee3c5091ff49e85b9c9595958e040c051f8bec5 hosted run 41641979417 passes all 20 steps; limits in focused record |

## Stage 5 correlated operation cancellation — 2026-11-03

RFF-LIB-REQ-012 revision 1 and
[ADR-0037](../adr/0037-correlated-operation-cancellation.md) define a separate
public-only consumer. The [guide](../CORRELATED_COMMANDS.md) and
[focused review](CORRELATED_COMMANDS_REVIEW.md) distinguish session correlation
from acknowledgement, deduplication and persistent identity.

| Requirement | Implementation | Verification evidence | Status |
| --- | --- | --- | --- |
| RFF-LIB-REQ-012 | One callback-owned pending operation/two acceptance flags; matching Cancel/Retry; host issuer 1..=255 with checked exhaustion | `delayed_cancel_cannot_erase_newer_operation_and_retry_skips_accepted_peer`; `matching_cancellation_preserves_accepted_copy_and_rejected_fifo`; `busy_new_command_requires_same_id_resubmission_after_pending_completion`; `producer_restart_retains_operation_and_host_issuer_but_clears_commands`; `session_issuer_uses_entire_nonzero_domain_then_repeatedly_rejects_exhaustion`; `idle_repeated_and_completed_control_commands_leave_copies_intact`; `malformed_commands_are_rejected_before_reply_or_cancellation_effects`; identical independent consumer check/Clippy/test/metadata/hash | Seven focused and identical independent tests and the 236-test locked baseline pass; complete root/independent Codex review passes; exact implementation 34514bd98bb671fadb2863f5d12492b54297e37c hosted run 41450862997 passes all 20 steps; limits in focused record |

## Stage 5 explicit callback reply cancellation — 2026-11-02

RFF-LIB-REQ-011 revision 1 and
[ADR-0036](../adr/0036-explicit-callback-reply-cancellation.md) define a consumer
command, with no library API change. The [guide](../CALLBACK_PUBLICATION.md) and
[focused review](CALLBACK_CANCELLATION_REVIEW.md) distinguish dispatched
cancellation from enqueue acceptance and retained destination effects.

| Requirement | Implementation | Verification evidence | Status |
| --- | --- | --- | --- |
| RFF-LIB-REQ-011 | Existing public-only producer's Cancel topic clears its current pending reply; ordinary inbox and lifecycle policy | `cancellation_preserves_accepted_copy_and_rejected_fifo_then_admits_new_reply`; `cancellation_unblocks_new_replies_after_permanent_subscriber_failure`; `cancellation_obeys_command_inbox_backpressure_and_dispatch_order`; `producer_restart_retains_reply_but_discards_queued_cancellation`; `idle_repeated_and_completed_cancellation_leave_accepted_copies_intact`; identical independent consumer check/Clippy/test/metadata/hash | Five new tests, all 12 focused/identical independent tests and 229-test locked baseline pass; complete root/independent Codex review passes; exact implementation 38e1d9ab8c5548ce5cabf2356b5af161ec2e044b hosted run 41309924576 passes all 20 steps; limits in focused record |

## Stage 5 callback-owned selective reply retry — 2026-11-01

RFF-LIB-REQ-010 revision 1 and
[ADR-0035](../adr/0035-callback-owned-selective-publication.md) extend the
publish-only callback context using the existing selective primitive and
pre-callback lifecycle snapshot. The [guide](../CALLBACK_PUBLICATION.md) and
[focused review](CALLBACK_PUBLICATION_REVIEW.md) distinguish application-owned
enqueue flags, explicit host retry commands and nontransactional failure effects.

| Requirement | Implementation | Verification evidence | Status |
| --- | --- | --- | --- |
| RFF-LIB-REQ-010 | ApplicationMessageContext::publish_to; unchanged checked routing/enqueue; application-owned one-reply/two-flag consumer | `callback_retry_preserves_fifo_and_never_repeats_accepted_peer`; `callback_retry_retains_reply_while_stopped_and_refreshes_after_restart`; `callback_selection_refreshes_registered_running_stopped_and_failed_states`; `callback_routing_errors_precede_availability_and_preserve_every_inbox`; `returned_routing_error_retains_its_concrete_source_chain`; `capacity_one_callback_can_self_publish_after_input_is_removed`; `returned_callback_error_clears_self_copies_and_retains_accepted_peer_copy`; identical independent consumer check/Clippy/test/metadata/hash | Seven focused and seven identical independent tests and 224-test locked baseline pass; complete root/independent Codex review; exact implementation e2ad3484530091e9b51e5f61ead43318187e802e hosted run 41204737701 passes all 20 steps; limits in focused record |

## Stage 5 selective subscriber publication — 2026-10-31

RFF-LIB-REQ-009 revision 1 and
[ADR-0034](../adr/0034-subscription-respecting-selective-publication.md) add
one host-selected subscribed destination through the existing message owners.
The [guide](../SELECTIVE_PUBLICATION.md) and
[focused review](SELECTIVE_PUBLICATION_REVIEW.md) retain evidence and limits.
Original broadcast, callback, lifecycle and single-subscriber contracts remain.

| Requirement | Implementation | Verification evidence | Status |
| --- | --- | --- | --- |
| RFF-LIB-REQ-009 | Checked single-subscriber publish_to; existing bounded enqueue; public-only fixed retry ledger | `selected_publication_preserves_peer_inboxes_and_full_fifo`; `standalone_rejects_unknown_and_unsubscribed_before_full_inbox_checks`; `runtime_selective_publication_tracks_lifecycle_and_selected_clearing`; `failed_selected_subscriber_rejects_retry_and_preserves_healthy_peer`; `runtime_validates_subscription_before_registered_running_or_stopped_availability`; `partial_retry_retains_one_record_and_never_repeats_an_accepted_copy`; `retry_after_unavailable_retains_acceptance_and_requires_explicit_restart`; `an_acceptance_ledger_does_not_prove_processing_after_lifecycle_clearing`; `repeated_selected_publication_remains_a_new_enqueue_attempt`; identical independent consumer check/Clippy/test/metadata/hash | Locked baseline passes 217 workspace/nine focused/nine identical independent tests, check/Clippy and metadata/hash; complete root/independent Codex review passes; exact implementation f57819985c3f0320f992c9b237324edc83874733 hosted run 41061628585 passes all 20 steps; limits in focused record |

## Stage 5 recurring host coordination — 2026-10-29

RFF-LIB-REQ-008 revision 1 and
[ADR-0033](../adr/0033-backpressure-aware-host-coordination.md) compose the
existing work-output consumer with recurrence and deferred host consumption.
The [guide](../ORDINARY_WORK_OUTPUT.md) and
[focused review](HOST_COORDINATION_REVIEW.md) retain actual evidence and limits.
Library contracts and the original strict direct-call tests remain unchanged.

| Requirement | Implementation | Verification evidence | Status |
| --- | --- | --- | --- |
| RFF-LIB-REQ-008 | Mission-owned bounded host turn; guarded dispatch, sole-subscriber transfer and paused recurring poll | `recurring_pipeline_backpressure_preserves_slots_timer_and_clock_reads`; `deferred_drain_resumes_one_overdue_release_with_current_configuration`; `stopped_sink_retains_output_without_polling_until_restart`; `lifecycle_work_error_disables_timer_after_prior_turn_effects`; `returned_work_error_keeps_concrete_source_and_disables_timer`; `topology_error_stops_before_timer_poll_even_after_publication`; `idle_turns_distinguish_waiting_exhausted_and_disabled_recurring_work`; identical independent consumer check/Clippy/test/run/metadata/hash | Final locked baseline passes 208 workspace/17 focused/17 identical independent tests, check/Clippy/run and metadata/hash; complete root/independent Codex review passes; exact implementation beb1d1294aebac190956b6d9ba7bdc2080c123d3 hosted run 40694345405 passes all 20 steps; limits in focused record |

## Stage 5 bounded host event presentation — 2026-10-28

RFF-LIB-REQ-007 revision 1 and
[ADR-0032](../adr/0032-bounded-host-event-presentation.md) establish public-only
host output through the existing event queue. The
[guide](../EVENT_OUTPUT.md) and [focused review](EVENT_OUTPUT_REVIEW.md) record
partial-write progress, retained errors, logical bounds and independent consumer
evidence. Library event and failure-reporting contracts retain their meaning.

| Requirement | Implementation | Verification evidence | Status |
| --- | --- | --- | --- |
| RFF-LIB-REQ-007 | Public-only event_output example; fixed pending line/cursor and owned standard writer | `partial_writes_and_transient_errors_preserve_exact_fifo_bytes`; `zero_and_permanent_write_errors_retain_the_unwritten_suffix`; `rendering_rejection_retains_the_raw_event_without_sink_calls`; `maximum_timestamp_and_every_label_fit_the_fixed_line`; `filtered_omission_and_idle_turns_do_not_call_the_writer`; `dequeued_pending_record_is_additional_to_refilled_queue_capacity`; `sample_writes_exact_lines_and_flushes_only_after_acceptance`; `flush_failure_reports_after_bytes_have_left_the_presenter`; identical independent consumer check/Clippy/test/run/metadata/hash | Final locked baseline passes 201 workspace/eight focused/eight identical independent tests plus check/Clippy/run/metadata/hash; complete root/independent Codex source/document/diff review passes; exact published implementation a47c5eafd7d822d53684dfa9f777da0d9f4b39b0 hosted run 40510502171 passes all 20 steps; limits in focused record |

## Stage 5 explicit event severity filtering — 2026-10-27

RFF-LIB-REQ-006 revision 1 and
[ADR-0031](../adr/0031-explicit-event-severity-filtering.md) add per-attempt
minimum-severity admission with distinct omission and enqueue results. The
[guide](../EVENT_FILTERING.md) and
[focused record](EVENT_FILTERING_REVIEW.md) explain policy and actual evidence.

| Requirement | Implementation | Verification | Evidence state |
| --- | --- | --- | --- |
| RFF-LIB-REQ-006 | Copied EventFilter and opt-in EventQueue::emit_filtered; public-only optional-diagnostic consumer | `severity_minima_have_an_explicit_nine_case_selection_table`; `suppression_preserves_empty_partial_and_full_queue_records`; `allowed_full_rejection_retains_the_borrowed_record_for_explicit_retry`; `mixed_filtered_and_unfiltered_emissions_do_not_install_queue_policy`; `changing_each_attempts_filter_does_not_prune_older_accepted_records`; `optional_diagnostics_allow_work_and_leave_room_for_a_later_error`; `allowed_saturation_is_terminal_but_preserves_older_records_and_peer_work`; identical independent consumer check/Clippy/test/metadata/hash | Local full locked baseline passes 193 workspace tests, seven focused/seven identical independent tests and one guide doctest; complete root/independent Codex review passes; exact implementation db994e776c68fb5432e646afb2ae5344cb2444e5 hosted run 40329281385 passes all 20 steps; limits in focused record |

Original event contracts, runtime failure reporting and finite-model domains
retain their meaning. Filtering supplies no reserved capacity, delivery guarantee
or external-adoption evidence.

## Stage 5 host-owned periodic releases — 2026-10-25

RFF-LIB-REQ-005 revision 1 and
[ADR-0030](../adr/0030-host-owned-periodic-releases.md) establish a one-item
observed-time release cursor without changing the finite one-shot API. The
[guide](../PERIODIC_WORK.md) explains explicit work delegation, late polls,
overflow and host timer disposal. Exact source/consumer/actual review results
are in [PERIODIC_WORK_REVIEW.md](PERIODIC_WORK_REVIEW.md).

| Requirement | Implementation | Verification | Evidence state |
| --- | --- | --- | --- |
| RFF-LIB-REQ-005 | Inline PeriodicWork cursor and public-only direct/messaging producer | `construction_rejects_only_zero_interval_and_retains_the_first_item`; `future_polls_read_once_without_mutation_and_equality_releases_once`; `subsecond_release_adds_exactly_across_a_second_boundary`; `final_representable_release_exhausts_without_later_clock_reads`; `late_release_coalesces_backlog_and_regression_keeps_the_future_release`; `manual_time_replay_repeats_the_same_release_history`; `direct_owner_produces_bounded_output_with_identity_and_current_configuration`; `messaging_owner_preserves_successful_work_configuration_and_queued_messages`; `lifecycle_rejection_consumes_a_release_and_host_can_discard_the_next_one`; `returned_work_error_clears_only_selected_inbox_and_host_disposes_its_timer`; identical independent consumer check/Clippy/test/metadata/hash | Verified at 53ac9cb7a41af36a6f123be884399562db2ee245: 186 workspace/ten focused/ten independent tests, matching source/metadata and complete root/independent Codex review; exact hosted run 40097187490 passes all 20 steps; source identity and limits in focused record |

Release does not establish execution or completion. One-shot contracts and
exact-domain evidence remain unchanged; no general timing or adoption claim is
added.

## Stage 5 runtime-issued work identity — 2026-10-24

RFF-LIB-REQ-004 revision 1 and
[ADR-0029](../adr/0029-ordinary-work-identity.md) add the selected runtime-local
identity to the existing ordinary-work context. The
[guide](../APPLICATION_WORK_IDENTITY.md) explains checked caller-owned event
services, explicit saturation/busy policies and identity scope. Exact source,
commands, consumer metadata and actual reviews are in
[WORK_IDENTITY_REVIEW.md](WORK_IDENTITY_REVIEW.md).

| Requirement | Implementation | Verification | Evidence state |
| --- | --- | --- | --- |
| RFF-LIB-REQ-004 | Read-only context identity populated by Runtime::work, shared by every existing owner; public-only diagnostic consumer | `direct_work_retains_identity_configuration_and_lifecycle_suppression`; `unconfigured_work_exposes_both_selected_identities_without_a_configuration`; `messaging_work_keeps_both_inboxes_and_restart_retains_the_selected_identity`; `checked_busy_queue_preserves_records_and_returns_the_selected_typed_error`; `direct_failure_event_wrapper_preserves_full_queue_error_and_peer_progress`; `messaging_failure_event_wrapper_clears_only_the_selected_inbox`; `direct_schedule_issues_both_identities_only_when_each_item_is_due`; `messaging_schedule_retains_fault_identity_and_allows_the_queued_peer_to_progress`; identical independent consumer check/Clippy/test/metadata/hash | Verified at b3ebba331e73d2d4b46189accfc75e9ef9a6281b: 176 workspace/eight focused/eight independent tests, matching source and metadata; root/independent Codex complete review accepts; exact hosted run 39959273438 passes all 20 steps; source identity and limits in focused record |

Existing requirement meanings and exact-domain evidence remain unchanged.
This does not establish source authentication, origin-checked identities,
transactional event/effect delivery, external adoption or API stability.

## Stage 5 ordinary-work output — 2026-10-22

RFF-LIB-REQ-003 revision 1 and
[ADR-0028](../adr/0028-host-mediated-work-output.md) select configured ordinary
work with bounded caller-owned staging and explicit host transfer. The
[guide](../ORDINARY_WORK_OUTPUT.md) fixes one subscriber and distinguishes
retained retry from terminal work failure and post-publication topology error.
Exact source, independent package, commands and actual autonomous review are in
[WORK_OUTPUT_REVIEW.md](WORK_OUTPUT_REVIEW.md).

| Requirement | Implementation | Verification | Evidence state |
| --- | --- | --- | --- |
| RFF-LIB-REQ-003 | Public-only tested work-output example; immutable configuration, one pending record, one subscriber and explicit host report check | `ordinary_work_stages_before_host_publication`; `configuration_changes_do_not_rewrite_pending_output`; `full_destination_retains_pending_for_explicit_retry`; `unavailable_destination_and_producer_restart_retain_output`; `pending_full_work_failure_retains_typed_source_and_peer_progress`; `schedule_waits_then_produces_once`; `scheduled_full_slot_failure_consumes_and_allows_peer_progress`; `scheduled_lifecycle_rejection_consumes_without_running_callback`; `invalid_delivery_and_full_host_output_preserve_older_values`; `unexpected_destination_never_clears_pending`; independent package check/Clippy/test/run and metadata/hash inspection | Verified at f354ba2ad0061ce7687855cb8f166f0c543edd08: 168 workspace/ten focused/ten consumer tests; matching source hash and independent metadata; complete root/independent Codex review accepts; exact hosted run 39605633954 passes all 20 steps; source identity and limits in focused record |

Existing requirement meanings and frozen finite-model evidence are retained.
This does not verify general fan-out retry, immediate work publication access,
external adoption, physical delivery or API stability.

## Stage 5 public-API integration — 2026-10-20

RFF-LIB-REQ-001 revision 1 extends consumer integration evidence without changing
the original v0.1 rows below. The [public-API quickstart](../GETTING_STARTED.md)
and [ADR-0026](../adr/0026-public-api-quickstart.md) define the selected composition.
The exact source, commands, hashes, independent workspace/dependency inspection,
actual Codex reviews and publication evidence are in
[QUICKSTART_REVIEW.md](QUICKSTART_REVIEW.md).

| Requirement | Implementation | Verification | Evidence state |
| --- | --- | --- | --- |
| RFF-LIB-REQ-001 | Public-only standard Cargo example, test-enabled target and independent path-dependency recipe | `scenario_retains_older_input_and_reuses_restarted_inbox`; `malformed_commands_fail_before_output_and_leave_terminal_state`; `output_saturation_retains_older_value_after_callback_failure`; full locked baseline; independent package check/Clippy/test/run and exact source-hash/metadata inspection | Verified at c772dd960fe45b8cbc440dd1101587e101d1244d: 154 workspace/three focused/three consumer tests; autonomous Codex review; exact hosted run 39258022861 passes all 20 steps; source identity and limits in the focused record |

This establishes one controlled consumer composition, not external adoption,
API stability, broad readiness, physical delivery or flight suitability.

## Stage 5 independent application composition — 2026-10-21

RFF-LIB-REQ-002 revision 1 and
[ADR-0027](../adr/0027-independent-application-composition.md) extend the controlled
consumer evidence to two independent application implementations. The
[composition guide](../COMPOSING_APPLICATIONS.md) explains mission-owned enum
delegation and concrete error unification. Source identity, exact commands,
independent package inspection and actual Codex review are recorded in
[COMPOSITION_REVIEW.md](COMPOSITION_REVIEW.md).

| Requirement | Implementation | Verification | Evidence state |
| --- | --- | --- | --- |
| RFF-LIB-REQ-002 | Public-only composition example with independent relay/sink implementations, mission enum delegation, typed error causes and finite peer/output queues | `distinct_applications_forward_lifecycle_work_and_messages`; `relay_failure_preserves_typed_source_and_peer_delivery`; `sink_failure_preserves_older_output_and_leaves_relay_operable`; `both_applications_reject_invalid_input_before_output`; full locked baseline; identical independent package check/Clippy/test/run and metadata/hash inspection | Verified at d63d4f88d23a70cfd0fd4badf3efeba88ca3bb8d: 158 workspace/four focused/four consumer tests; autonomous complete source/document/diff and consumer review; exact hosted run 39429032917 passes all 20 steps; source identity and limits in the focused record |

Existing v0.1 and RFF-LIB-REQ-001 meanings and exact evidence are retained.
The new composition fixes shared topics/payload bounds and infallible lifecycle/
work errors; it does not establish interoperability of arbitrary applications.

The implemented Rust slices cover bounded logical lifecycle records, owned
synchronous start/work/stop/in-place-restart, bounded application messaging, a
bounded structured-event queue, an injected manual clock, a finite one-shot
work agenda, direct returned-work failure-event reporting, and one bounded
runtime configuration lifecycle. Public integration tests satisfy the complete
two-application RFF-REQ-002 scenario.
The routing core, lifecycle-owned availability, and caller-selected one-message
dispatch together verify RFF-REQ-003. The clock, one-item due-work operation,
stable equal-time ordering, and replayed work/lifecycle/event-timestamp trace
verify RFF-REQ-004. The runtime-generated event, bounded queue, failed state,
preserved work error, saturation outcome, and later peer work verify RFF-REQ-005
and RFF-REQ-008 at opt-in direct and messaging-owned ordinary-work boundaries.
The standalone table and runtime work-context evidence verify RFF-REQ-006
at the bounded in-memory ordinary-work boundary. The separate finite standalone
configuration history model supplements accepted/rejected replacement and
consume-once rollback evidence without changing that contract.
The separate direct-runtime configuration sequence model composes those rules
with work observations, selected stop/restart and returned-work failure.
Implementation and verification state remain separate so planned evidence is
not represented as completed behavior.

The user's 2026-10-08 [review delegation](../adr/0024-autonomous-host-review-authority.md)
permits documented autonomous host entry-point and architecture acceptance.
Routine human acceptance is no longer a development or milestone-review gate.
The [2026-10-09 host review](HOST_V0_1_REVIEW.md) now accepts current entry
points and architecture at `ba42f800d0b74637b28c833a55192fc541912fe5`.
Fresh locked checks pass 141 tests and the focused host/sample commands;
exact input hosted CI is confirmed separately. RFF-REQ-001 and Stage 4 are
accepted within the experimental serial host limits. Historical checkpoints
retain their original reviewer/evidence limits and do not establish human review.

The standalone configuration implementation is
`7dd237626f6a1207b6abffe3bee98830e8a9ada7`; runtime integration is
`9afc85686de192d66e36af950b1b63a29ca541ca`. The 2026-09-02 run passes all 83
production tests and the required Cargo baseline. Requirement rows retain exact
test names and the implementation commit containing their current evidence.

## Configuration integration evidence

[ADR-0018](../adr/0018-configuration-aware-work-context.md) implements one
ordinary work context and optional configuration owned at construction. Ten
public integration tests cover direct, scheduled, failure-event, and
messaging-owned work plus construction, lifecycle, revision, rollback, and
error boundaries. The separately invoked
[borrowing experiment](CONFIGURATION_CONTEXT_EXPERIMENT.md) now exercises one
positive owner/view probe and four intended compiler rejections. Its commands,
diagnostics, and limits are recorded there. Runtime tests establish behavior;
the probes establish only the selected borrowing constraints.

## Requirement evidence

The 2026-09-09 [host boundary implementation](../adr/0019-host-command-telemetry-boundary.md)
adds a private `host-echo` example and 13 integration tests loading its exact
mission source. `cargo test --test host_adapters` passes all 13; the full Cargo
baseline passes 96 tests, and `cargo run --example host-echo` prints the exact
documented output for 0, 42, and 100 percent. Implementation and test evidence
are in `2c337f311da7d62230d626bd10c7fbe1383b586e`. Existing evidence hashes and
their historical test counts below remain unchanged.

The adapter tests cover all 101 accepted percentages, all 255 unsupported
command identifiers, all 155 invalid percentage values, overlapping validation
faults, and rejection with occupied retained state. They assert staged dispatch,
original ordered reports, full/unavailable/absent routes, host-output slot
reuse, stop/restart retention, terminal full-output failure with zero remaining
queued discards, and replay. Wrong-topic and no-subscriber tests explicitly use
alternate subscriptions; oversized internal payloads fail message construction.
Source review confirms one business call after validation and original
allocation-error preservation; neither is an injected allocation-failure test.

The separately invoked [mailbox experiment](HOST_MAILBOX_EXPERIMENT.md) still
passes one executable with three scenarios, plus extracted rustfmt and Clippy.
Its two-slot clearing fixture remains distinct from the real mission's one-slot
inboxes. Adapter evidence does not complete the integrated v0.1 service sample,
CI, physical delivery, or architecture review.

| Requirement | Implementation state | Planned verification | Exact verification evidence | Last verified commit | Verification state |
| --- | --- | --- | --- | --- | --- |
| RFF-REQ-001 | Implemented for current entry points; future entry points remain in scope | Renew entry-point review when user-facing claims change, retaining exact revision, reviewer, evidence, findings and disposition under ADR-0024 | [Completed Codex host review](HOST_V0_1_REVIEW.md): README/charter/contributor and current project docs, manifest, generated public rustdoc, sample source/guide/executed notice; no unsupported positive claim; earlier [inventory](DEPENDENCY_SCOPE_REVIEW.md) remains historical evidence | `ba42f800d0b74637b28c833a55192fc541912fe5` reviewed input; documentation reconciliation reviewed before publication | Verified by documented autonomous review for current host entry points |
| RFF-REQ-002 | Implemented: bounded logical LC1 transitions plus two statically composed applications completing owned registration, start, work, stop, restart, and work | Preserve exhaustive lifecycle and complete two-application scenario regression coverage | `lifecycle::tests::registry_enforces_every_state_operation_pair`; `configured_capacity_bounds_registration_without_mutating_existing_records`; `approved_lc1_sequence_preserves_identity_and_registry_bound`; `invalid_transition_is_typed_and_leaves_state_unchanged`; `two_lifecycle_records_transition_independently`; `two_applications_complete_lifecycle_with_running_work`; `unknown_identity_is_rejected_before_application_code_runs`; `cargo test --workspace --all-features` (83 passed) | `9afc85686de192d66e36af950b1b63a29ca541ca` | Verified |
| RFF-REQ-003 | Implemented: inline payload bound, immutable positive-capacity topology, registration-order routing, cross-topic FIFO, reject-newest saturation, unaffected fan-out, ordered outcomes, lifecycle unavailability, exact stop/failure clearing, empty restart reconnection, and running-only one-message application dispatch through a publish-only context | Preserve exact-boundary routing, lifecycle ownership, oldest-only dispatch, self-publication, refreshed availability, and callback-error regressions | `inline_payload_accepts_its_exact_limit_and_rejects_one_more_byte`; `topology_validation_rejects_invalid_inboxes_without_a_partial_bus`; `reject_newest_saturation_preserves_older_entries_and_healthy_fan_out`; `publication_distinguishes_all_full_from_no_subscribers`; `one_inbox_preserves_cross_topic_publish_order`; `selective_routing_skips_nonmatching_endpoints_and_preserves_route_order`; `registered_subscribers_are_known_but_unavailable`; `stop_clears_one_inbox_and_restart_reconnects_it_empty`; `lifecycle_gate_and_empty_inbox_never_invoke_application_code`; `dispatch_presents_one_oldest_message_per_call`; `self_publication_uses_the_freed_slot_and_preserves_peer_outcomes`; `dispatch_refreshes_peer_availability_after_lifecycle_change`; `callback_error_clears_selected_queue_but_retains_peer_publication`; `cargo test --workspace --all-features` (83 passed) | `9afc85686de192d66e36af950b1b63a29ca541ca` | Verified |
| RFF-REQ-004 | Implemented at the finite one-shot boundary: ordered `FrameworkInstant`, injected `Clock`, explicit `ManualClock` advancement, typed non-mutating overflow, fixed nondecreasing `WorkSchedule`, stable equal-time order, one due or overdue attempt per call, exact lifecycle/error outcomes, and identical replayed work/lifecycle/event-timestamp traces | Preserve manual-clock, schedule-order, one-item, lifecycle/error, and complete replay regressions; evaluate recurrence only through a separate decision | `manual_clock_starts_at_origin_and_reads_do_not_advance`; `manual_clock_advances_only_by_explicit_durations`; `advance_overflow_is_typed_and_preserves_current_time`; `schedule_rejects_descending_instants_and_accepts_an_empty_agenda`; `complete_reads_no_clock_and_each_pending_item_decision_reads_once`; `waiting_preserves_the_item_and_manual_clock_until_its_inclusive_instant`; `equal_time_order_is_stable_and_overdue_work_runs_one_item_per_call`; `lifecycle_rejection_consumes_one_item_without_blocking_a_due_peer`; `returned_work_error_consumes_one_item_without_blocking_a_due_peer`; `identical_manual_scenarios_replay_the_same_work_and_event_timestamp_trace`; `cargo test --workspace --all-features` (83 passed) | `9afc85686de192d66e36af950b1b63a29ca541ca` | Verified |
| RFF-REQ-005 | Implemented at the direct cooperative returned-work boundary: structured source, error severity, mission-defined copied identifier, one injected timestamp read, positive-capacity FIFO queueing, caller-visible reject-newest saturation, and the exact rejected event retained for explicit handling | Preserve structured-field, exact-capacity, single-attempt, no-event-on-success/rejection, saturation, retry, and timestamp regressions; add broader event paths only through separate decisions | `event_exposes_structured_fields_without_text_parsing`; `queue_requires_positive_capacity`; `queue_accepts_its_exact_limit_and_dequeues_fifo`; `reject_newest_preserves_older_events_and_allows_explicit_retry`; `returned_work_error_records_clock_captured_event_and_preserves_peer_progress`; `saturated_failure_event_retains_error_and_exact_event_for_retry`; `lifecycle_rejections_do_not_read_clock_or_emit`; `successful_work_does_not_read_clock_or_emit`; `cargo test --workspace --all-features` (83 passed) | `9afc85686de192d66e36af950b1b63a29ca541ca` | Verified |
| RFF-REQ-006 | Implemented at the bounded in-memory runtime boundary: validated immutable snapshots, typed rejection without mutation, never-reused revisions, consume-once rollback, constructor ownership recovery, optional ordinary-work visibility, restart retention, and no automatic rollback after returned errors | Preserve standalone transition/exhaustion tests and configured direct, scheduled, failure-event, messaging, lifecycle, ownership, error, and borrowing regressions; select any host loader separately | `initial_configuration_is_validated_and_has_no_rollback_history`; `rejected_replacements_preserve_active_history_and_revision_allocation`; `rollback_is_consumed_once_and_does_not_reuse_issued_revisions`; `configuration::tests::final_revision_and_exhaustion_preserve_snapshots_and_high_water`; `unconfigured_work_reports_absence_and_rejects_table_operations`; `zero_byte_configured_runtime_is_distinct_from_absence`; `work_context_exposes_only_the_used_configuration_prefix`; `configured_construction_failures_return_the_unchanged_table_lineage`; `work_observes_activation_rejection_rollback_and_revision_non_reuse`; `lifecycle_rejection_suppresses_work_and_restart_retains_configuration_history`; `returned_work_error_retains_configuration_history_and_peer_progress`; `scheduled_work_observes_the_active_configuration_through_runtime_work`; `failure_event_work_observes_configuration_and_retains_history`; `messaging_work_preserves_configuration_and_failed_inbox_cleanup`; `cargo test --test configuration_table` (12 passed); `cargo test --test configuration_runtime` (10 passed); standalone rustdoc experiment (1 executable and 4 compile-fail probes passed); `cargo test --workspace --all-features` (83 passed) | `9afc85686de192d66e36af950b1b63a29ca541ca` | Verified |
| RFF-REQ-007 | Implemented at the local caller-framed slice/returned-array boundary: private validated codec, explicit ingress report, two message applications, separate dispatch, and capacity-one host output | Preserve exact command/telemetry, malformed-input, publication, bounded-output, lifecycle, and replay evidence; integrate into the full service sample separately | `every_valid_percentage_requires_separate_dispatch_and_consume_once_drain`; `malformed_host_records_preserve_occupied_inbox_and_output_with_exact_precedence`; `internal_payload_validation_precedes_business_logic_and_full_mailbox`; `full_telemetry_destination_preserves_report_and_older_peer_delivery`; `full_host_output_preserves_older_record_and_drain_does_not_recover_failure`; `host_output_survives_stop_restart_while_queued_telemetry_is_cleared`; `identical_ordered_inputs_dispatches_and_drains_replay_identically`; `cargo test --test host_adapters` (13 passed); `cargo test --workspace --all-features` (96 passed); `cargo run --example host-echo` (documented output matched) | `2c337f311da7d62230d626bd10c7fbe1383b586e` | Verified at selected adapter boundary |
| RFF-REQ-008 | Implemented at the selected cooperative returned-work fault boundary: the complete concrete error is preserved through its source chain, only the selected application enters terminal `Failed`, one clock-captured bounded event is attempted with explicit saturation, and a healthy peer completes later work | Preserve failed-state, original-error, event-attempt, saturation, no-duplicate, and peer-progress regressions; do not extend this verification to panics, hangs, cleanup, or other callback event paths without separate evidence | `returned_work_error_fails_only_the_selected_application`; `returned_work_error_records_clock_captured_event_and_preserves_peer_progress`; `saturated_failure_event_retains_error_and_exact_event_for_retry`; `cargo test --workspace --all-features` (83 passed) | `9afc85686de192d66e36af950b1b63a29ca541ca` | Verified |

## Messaging-owned work event evidence

The 2026-09-10 [ADR-0020](../adr/0020-messaging-work-failure-events.md)
increment adds `MessagingRuntime::work_with_failure_event(...)` and six focused
public tests. `cargo test --test messaging_work_events` passes all six;
`cargo test --workspace --all-features` passes 102 tests. The complete required
Cargo baseline also passes. Implementation and test evidence are committed at
`0d1ddb81a8dd41ef8a96ffc5d7afefea3b1c12bc`; the table above retains its earlier
committed baselines. This section extends that evidence only at the new
messaging-owned ordinary-work boundary.

Additional evidence for RFF-REQ-003, RFF-REQ-005, RFF-REQ-006, and RFF-REQ-008:

- `returned_work_error_clears_selected_inbox_and_preserves_peer_dispatch`
  proves two selected queued deliveries are discarded, the exact work error
  and recorded event are retained, and the peer later dispatches its unchanged
  FIFO contents and completes work.
- `saturated_event_preserves_original_error_and_exact_event_for_explicit_retry`
  proves a full event queue preserves the older event, original error/source
  chain, exact rejected event and timestamp, inbox cleanup, and peer work.
- `successful_work_preserves_inboxes_without_reading_clock_or_emitting`,
  `non_running_work_preserves_peer_inbox_and_suppresses_event_effects`, and
  `unknown_work_preserves_all_inboxes_without_clock_or_event_effects` prove
  success and lifecycle rejection do not cause reporting effects.
- `failed_work_observes_active_configuration_without_automatic_rollback`
  proves active configuration visibility during failure, retained peer
  visibility/history, rejection, consume-once rollback, and revision non-reuse.

Source review establishes cleanup-before-clock ordering. The tests assert
post-return state, counts, and effects; they do not inspect the exclusively
borrowed runtime during clock invocation. No message-callback or scheduled
event behavior, full-service sample, CI result, or arbitrary fault containment
is established by this increment.

## Messaging-owned scheduled-work evidence

[ADR-0021](../adr/0021-messaging-owned-scheduled-work.md) extends the finite
RFF-REQ-004 boundary through the messaging owner. It preserves RFF-REQ-003
selected-inbox cleanup and RFF-REQ-006 ordinary-work configuration visibility.
The implementation and focused evidence are part of this ADR-0021 increment.
The full required Cargo baseline passes 109 tests, and
`cargo test --test messaging_scheduled_work` passes seven focused tests:

- `complete_waiting_and_due_work_observe_clock_bounds_and_preserve_inboxes`
  verifies zero reads when complete, one per pending decision, inclusive work,
  final consumption, and retained inboxes on success.
- `equal_time_and_overdue_items_follow_caller_order_one_per_call` verifies
  stable configured order and one due or overdue callback per caller request.
- `lifecycle_rejections_consume_once_and_leave_due_peer_available` covers
  registered/stopped/failed callback suppression, zero discards, and later work.
- `unknown_identity_is_consumed_without_touching_owned_inboxes` preserves the
  exact unknown-identity error, both full inboxes, and later peer work.
- `returned_failure_clears_exact_selected_inbox_and_preserves_peer_fifo`
  observes terminal failure, exactly two discards, nested original error
  sources, consumed item/observed time, and later peer work plus FIFO dispatch.
- `scheduled_failure_retains_active_configuration_and_consume_once_rollback`
  checks active revision/bytes on failed and peer work, rejected replacement,
  retained history, and explicit consume-once rollback visibility.
- `identical_manual_readings_and_caller_order_replay_the_same_trace` compares
  successful outcomes, work/configuration observations, final states, and
  clock-read counts from fresh owners with identical ordered manual readings.

The existing seven direct scheduled-work tests remain regression evidence for
the shared private timing/consumption decision. These new tests use a controlled
counting clock and do not claim scheduled failure-event timestamps, panic/hang
containment, recurrence, or the complete v0.1 sample. Source review separately
checks that cursor consumption precedes owner invocation; public tests observe
post-return state rather than access a mutably borrowed schedule in a callback.

## Combined host sample evidence

The 2026-09-12 [ADR-0022](../adr/0022-combined-host-sample.md) increment
extends `host-echo` with one fixed driver shared by the executable and
`tests/host_sample.rs`. It re-demonstrates RFF-REQ-002 through RFF-REQ-008 in
one scenario; the earlier requirement rows retain their historical baselines.
The [sample guide](HOST_SAMPLE.md) records exact fields, resource bounds,
driver order, and limits. Implementation and exact test evidence are committed
at `4ef42bdd66997aeeefbbfe0ea95c647cdc6e6fa2`; the following documentation-only
commit records that reference without changing the verified Rust source.

`cargo test --test host_sample` passes five tests:

- `combined_sample_runs_both_lifecycles_and_preserves_exact_adapter_records`
  observes both independent applications' registration/start/stop/restart
  states, overlapping invalid-command precedence, and all three exact outputs.
- `combined_sample_waits_then_runs_equal_time_work_with_observed_configuration`
  asserts waiting at zero, echo then telemetry at 10 ms, completed schedule,
  and callback-observed revision 1/value 10.
- `combined_sample_observes_rejection_rollback_revision_non_reuse_and_restart_retention`
  asserts revisions 2/1/3, typed rejection, unchanged rejected state, one-use
  rollback, and fresh post-restart observations by both applications.
- `combined_sample_records_exact_failure_and_preserves_peer_work_and_queued_telemetry`
  checks the original concrete injected error/source chain, one selected
  discard, retained peer queue, fresh failed/peer configuration observations,
  later successful peer work and telemetry 7, exact error event at 20 ms,
  emission outcome, empty post-drain event queue, and final lifecycle states.
- `combined_sample_replays_the_complete_fixed_observable_report` compares two
  fresh executions, including errors, ordered work outcomes, lifecycle,
  configuration, telemetry, and event timestamps.

The adapter target passes 14 tests, including
`observed_work_records_configuration_and_injects_only_one_echo_failure` for
fresh consume-on-read observations, telemetry not consuming the fault request,
and a consumed echo switch on a fresh owner. That fresh owner is a test fixture,
not recovery of the failed runtime. The unchanged codec and original 13 tests
retain their malformed-input, saturation, lifecycle, and replay coverage.

The final required Cargo baseline passes 115 tests with warnings-denied
Clippy and rustdoc. `cargo run --example host-echo` completes, and the
documented three command/telemetry lines and structured report were inspected.
Source review confirms no new library API, dependency, unsafe code, or waiver.
ADR-0018/0019 experiments are unchanged and not separately rerun. CI,
RFF-REQ-001's human entry-point review, dependency review, and human v0.1
architecture review are not established by this sample increment.

## CI configuration checkpoint

[ADR-0023](../adr/0023-host-ci-baseline.md) and the
[CI verification record](CI_BASELINE.md) encode the Stage 4 Cargo/sample job.
The initial required baseline and locked workflow command replay pass locally
with 115 tests; focused adapter/sample reruns pass 14/five tests respectively.
Rust source and requirement meanings are unchanged from
`634941453be2503371d962f5d80ec865448a730a`. Existing evidence hashes above
remain valid for their recorded boundaries. This checkpoint does not change
any requirement's verification status or complete the CI release gate.
This initially local checkpoint was followed by the user's source-publication
approval. The first
[hosted run](https://github.com/LunaMeerkats/flight-software-framework/actions/runs/34697541024)
passes at `abb1293790136128d5f27d8c48c1e3d98a355540`: one job, all 20 steps,
115 workspace tests, both focused targets, rustdoc, and the sample. The
[CI baseline](CI_BASELINE.md) records the actual image/toolchain and review
boundary. This establishes the hosted CI release gate at that revision;
human entry-point, dependency/scope, and architecture acceptance remain open.

## Messaging construction resource checkpoint

The 2026-09-14
[constructor review](MESSAGING_CONSTRUCTION_REVIEW.md) supplements RFF-REQ-003
without changing its meaning or the historical evidence hashes above.
`oversized_later_inbox_returns_exact_reservation_error` asserts the exact
later-inbox capacity-overflow error; through the owner,
`oversized_later_inbox_preserves_runtime_for_corrected_attachment` observes
registered identities/count/capacity, corrected attachment with fresh inboxes,
preserved application behavior, and healthy peer publication/work.
The focused command `cargo test --locked --test message_bus --test runtime_messaging`
passes eight/11 tests. These are public capacity-overflow and ownership-return
regressions, not allocator-exhaustion injection or a complete Stage 4 audit.
The review record separates source-inspected branches and remaining work.
Tests and review are committed at
`4db1a8074b014abc1c9b5cf3df5daef3cfca2b55`; its
[hosted run](https://github.com/LunaMeerkats/flight-software-framework/actions/runs/34780028767)
passes 117 workspace tests, both focused host targets, and the full configured
baseline/sample. This documentation-only follow-up records that exact evidence.

## Returned-message failure checkpoint

The 2026-09-15 [dispatch failure review](MESSAGE_FAILURE_REVIEW.md) supplements
RFF-REQ-003 with stronger observations for its existing callback-error contract.
`callback_error_clears_selected_queue_but_retains_peer_publication` follows the
actual returned source chain and drains the complete retained peer FIFO,
including the reply accepted before publisher failure. It also checks exact
selected cleanup and no repeated callback effects after rejection or empty
dispatch. `dispatch_refreshes_peer_availability_after_message_failure` checks
later callback publication against the newly failed lifecycle state.

The review distinguishes these observations from source-inspected ordering,
allocator failure, concurrency, and arbitrary containment. No requirement
meaning or historical evidence hash above changes.
`cargo test --locked --test message_dispatch` passes six tests; the complete
required baseline passes 118 workspace tests. Complete source/document review
passes. The test/review checkpoint is committed at
`63b149fcaeaae5c9842d75a5493e8809da6a9eba`; its
[hosted run](https://github.com/LunaMeerkats/flight-software-framework/actions/runs/34901286073)
passes all 20 steps, 118 workspace tests, both focused host targets, and the
sample. This documentation-only follow-up records that exact evidence;
subsequent revisions require their own CI result.

## Schedule construction checkpoint

The 2026-09-16 [constructor review](SCHEDULE_CONSTRUCTION_REVIEW.md)
supplements RFF-REQ-004 without changing its meaning or historical evidence.
`construction_reports_the_first_descending_pair_at_nanosecond_precision`
asserts exact first-descent diagnostics after valid/equal-time prefixes.
`copied_agenda_preserves_items_after_caller_storage_is_changed_and_dropped`
observes the original agenda through dispatch after the caller replaces and
releases its input vector, including exact items, order, and remaining counts.
`cargo test --locked --test scheduled_work` passes nine tests. Allocation-error
execution remains unverified; validation/reservation order and retained storage
bounds are source-inspected. The full required baseline passes 120 tests;
source and document review pass with the review record's screenshot limitation.
The tests/review are committed at
`1b7d8281f9a6f987ce8608ad51bcf375837acbbd`; its
[hosted run](https://github.com/LunaMeerkats/flight-software-framework/actions/runs/35017990579)
passes all 20 steps, 120 workspace tests, both focused host targets, and the
sample. This documentation-only follow-up records that exact result;
later revisions need their own CI evidence.

## Event-queue boundary checkpoint

The 2026-09-20 [event-queue review](EVENT_QUEUE_REVIEW.md) supplements
RFF-REQ-005 without changing its meaning or historical evidence hashes.
`oversized_event_capacity_returns_exact_reservation_error` checks the typed
error and requested count for `usize::MAX` nonzero-sized records.
`repeated_saturation_and_reuse_preserve_exact_fifo_and_logical_capacity`
observes eight fill/reject/dequeue/retry/drain cycles at each of capacities one
and three, exact complete records, counts, and logical limits. Only the
successfully retried rejection appears in the retained FIFO.

The focused command `cargo test --locked --test event_queue` passes six tests.
This is capacity-overflow evidence, not allocator-exhaustion injection or
internal deque-layout instrumentation. The full locked baseline passes 122
tests; source/document review passes with the recorded screenshot limitation.
The tests/review are committed at
`adb77e76ca47b629e2cdc18fd64bd29be58cf472`; its
[hosted run](https://github.com/LunaMeerkats/flight-software-framework/actions/runs/35466593661)
passes all 20 steps, 122 workspace tests, both focused host targets, and the
sample executable. This documentation-only follow-up records that exact
result; later revisions need their own CI evidence.

## Lifecycle construction checkpoint

The 2026-09-21
[lifecycle construction review](LIFECYCLE_CONSTRUCTION_REVIEW.md) supplements
RFF-REQ-002 without changing its meaning or historical evidence hash above.
`oversized_registry_capacity_returns_exact_reservation_error` and
`oversized_runtime_capacity_returns_exact_reservation_error` assert the exact
typed error and requested `usize::MAX` count through the standalone registry
and unconfigured owned runtime public constructors.

The focused command
`cargo test --locked --test lifecycle_registry --test application_runtime`
passes five and eleven tests respectively. These deterministic inputs exercise
capacity overflow for nonzero-sized records, not allocator exhaustion or
whole-process memory bounds. Existing registration saturation, returned-value
ownership, configured-runtime table-lineage, transition, and identity tests
remain the evidence for those separate behaviors. The complete locked baseline
passes 124 tests with source, link, diff, and rendered-document review;
the checkpoint is committed at
`15e4166bbead2d824e732460fa1a67266386f648`. Its
[hosted run](https://github.com/LunaMeerkats/flight-software-framework/actions/runs/35534767664)
passes all configured steps, 124 workspace tests, both new regressions, both
focused host targets, and the sample executable. This documentation-only
follow-up records that exact evidence; later revisions need their own CI result.

## Application identity scope checkpoint

The 2026-09-22
[identity scope review](APPLICATION_ID_SCOPE_REVIEW.md) supplements RFF-REQ-002
and ADR-0003 without changing their caller-scoped identity decision.
`equal_position_id_from_another_registry_addresses_the_local_record` proves
that a same-position key from another registry compares equal and transitions
the receiving registry's local record. Through the owned callback boundary,
`equal_position_id_from_another_runtime_invokes_the_local_application` proves
that only the receiving runtime's application is invoked and mutated.

The focused command passes six registry and twelve application-runtime tests.
These regressions demonstrate the existing lack of issuer provenance; they do
not authorize cross-owner key mixing or establish a globally unique, persistent,
or origin-checked identity. Human architecture acceptance and any redesign
before API stabilization remain separate. The checkpoint is committed at
`9ea7f48f827031fcbeb63f712c97dfbe14cc629c`; its
[hosted run](https://github.com/LunaMeerkats/flight-software-framework/actions/runs/35658016416)
passes every configured step, 126 workspace tests including both regressions,
both focused host targets, and the sample executable. This documentation-only
follow-up records that exact result; later revisions need their own CI evidence.

## Detached message identity scope checkpoint

The 2026-09-23
[detached-message identity review](MESSAGE_IDENTITY_SCOPE_REVIEW.md) supplements
RFF-REQ-003 and ADR-0010 without changing their caller-scoped identity contract.
`equal_position_foreign_identity_passes_topology_and_addresses_the_inbox`
proves that a first-position key from another registry passes detached topology
validation, identifies the same report destination, and accesses the configured
inbox through the equal local key. Both issuing registries remain unchanged.

The focused command passes nine message-bus tests. This regression demonstrates
the existing lack of issuer provenance; it does not authorize cross-owner key
mixing or establish a globally unique, persistent, or origin-checked identity.
`MessagingRuntime` internal topology assignment and human architecture
acceptance remain separate. The checkpoint is committed at
`f6786d0ada7812bc10b2d7aec03a0f4b8f48b4b3`; its
[hosted run](https://github.com/LunaMeerkats/flight-software-framework/actions/runs/35778516818)
passes every configured step, 127 workspace tests including the regression,
both focused host targets, and the sample executable. This documentation-only
follow-up records that exact result; later revisions need their own CI evidence.

## Scheduled-work identity scope checkpoint

The 2026-09-24
[scheduled-work identity review](SCHEDULE_IDENTITY_SCOPE_REVIEW.md) supplements
RFF-REQ-004 and ADR-0015/0021 without changing their caller-scoped identity or
clock-origin contracts.
`equal_position_foreign_identity_schedules_the_receiving_runtime_application`
proves that a due foreign same-position key invokes only the receiving direct
runtime's local callback. Through the lifecycle/inbox owner,
`equal_position_foreign_identity_schedules_the_receiving_messaging_application`
proves the same local callback selection while preserving both receiving
inboxes and leaving the foreign owner's trace, inboxes, and state unchanged.

The focused command passes ten direct and eight messaging-owned scheduled-work
tests. These regressions demonstrate the existing lack of issuer provenance;
they do not authorize cross-owner key mixing or establish global identity,
clock-origin validation, failure cleanup under an aliased selector, or human
architecture acceptance. The checkpoint is committed at
`9f3aac6947943c3f9affbe38383e5e4ad09f382d`; its
[hosted run](https://github.com/LunaMeerkats/flight-software-framework/actions/runs/35914683806)
passes every configured step, both new regressions, 129 workspace tests in
aggregate, both focused host targets, and the sample executable. This
documentation-only follow-up records that exact result; later revisions need
their own CI evidence.

## Clock-origin scope checkpoint

The 2026-09-25
[clock-origin review](CLOCK_IDENTITY_SCOPE_REVIEW.md) supplements RFF-REQ-004
and ADR-0014/0015/0021 without changing their caller-scoped clock contract.
`unrelated_clock_elapsed_value_drives_direct_schedule` proves that a deadline
obtained from one manual clock waits for and is released by an unrelated clock
through the direct runtime solely according to elapsed value. Through the
lifecycle/inbox owner,
`unrelated_clock_elapsed_value_drives_messaging_schedule` proves the same
behavior while preserving both full inboxes.

The focused command passes eleven direct and nine messaging-owned scheduled-
work tests; the complete locked baseline passes 131 workspace tests. These
regressions demonstrate the existing lack of clock provenance. They do not
authorize cross-clock comparison or establish a meaningful shared origin,
wall-clock mapping, real-time behavior, or human architecture acceptance.
The checkpoint is committed at
`11d9fcde908de38174f70cb4b92fb6d1c1e1f0a0`; its
[hosted run](https://github.com/LunaMeerkats/flight-software-framework/actions/runs/36053097771)
passes every configured step, both new regressions, 131 workspace tests in
aggregate, both focused host targets, and the sample executable. This
documentation-only follow-up records that exact result; later revisions need
their own CI evidence.

## Configured messaging-attachment recovery checkpoint

The 2026-09-26
[configured attachment review](CONFIGURATION_ATTACHMENT_REVIEW.md) supplements
RFF-REQ-003 and RFF-REQ-006 without changing their messaging or configuration
contracts. `failed_messaging_attachment_preserves_configuration_lineage`
forces an unrepresentable inbox reservation after a configured runtime owns one
registered application. It observes the exact typed attachment error, consumes
the returned runtime, attaches corrected topology, and proves through ordinary
work that revision 2 remains active, rollback restores revision 1, and the next
replacement receives revision 3.

The focused configuration-runtime target passes eleven tests. This regression
proves ownership and lineage preservation at one capacity-overflow attachment
path; it does not inject allocator exhaustion, execute every constructor error,
or establish human architecture acceptance. The checkpoint is committed at
`b21b59bff68fe6c16b0d153661865a67a28f8df2`; its
[hosted run](https://github.com/LunaMeerkats/flight-software-framework/actions/runs/36184310315)
passes every configured step, the regression, 132 workspace tests in aggregate,
both focused host targets, and the sample executable. This documentation-only
follow-up records that exact result; later revisions need their own CI evidence.

## Failure-event identity scope checkpoint

The 2026-09-27
[failure-event identity review](FAILURE_EVENT_IDENTITY_SCOPE_REVIEW.md)
supplements RFF-REQ-005, RFF-REQ-008, and ADR-0016/0020 without changing their
event, failure, or caller-scoped identity contracts.
`equal_position_foreign_identity_records_receiving_runtime_failure_event`
proves that a foreign same-position key fails only the receiving direct
runtime's local application, is copied into the recorded event source, and
leaves the foreign owner running and uninvoked. Through the lifecycle/inbox
owner,
`equal_position_foreign_identity_records_receiving_messaging_failure_event`
proves the same attribution while clearing only the receiving selected inbox
and preserving its peer inbox plus both foreign inboxes.

The focused command passes five direct and seven messaging-owned event tests;
the complete locked baseline passes 134 workspace tests. These regressions
demonstrate the existing lack of issuer provenance; they do not authorize
cross-owner key mixing or establish global identity, panic/hang containment,
guaranteed event delivery, or human architecture acceptance. The checkpoint is
committed at `ce232c6a9d1a49dcf6764e0cd6ac2a1d64331241`; its
[hosted run](https://github.com/LunaMeerkats/flight-software-framework/actions/runs/36276474765)
passes every configured step, both new regressions, 134 workspace tests in
aggregate, both focused host targets, and the sample executable. This
documentation-only follow-up records that exact result; later revisions need
their own CI evidence.

## Scheduled-failure diagnostics checkpoint

The 2026-09-28
[scheduled-failure diagnostics review](SCHEDULE_FAILURE_DIAGNOSTICS_REVIEW.md)
supplements RFF-REQ-004 and ADR-0015/0021 without changing their finite
one-shot behavior. The direct
`lifecycle_rejection_consumes_one_item_without_blocking_a_due_peer` regression
now proves the standard source chain from `ScheduledWorkError` through
`RuntimeWorkError` to the exact `LifecycleError`. The direct
`returned_work_error_consumes_one_item_without_blocking_a_due_peer` regression
proves the corresponding chain to the concrete application error.

The unchanged messaging-owned returned-failure regression continues through
one additional owner wrapper and preserves its exact selected-inbox cleanup.
The focused direct and messaging targets pass 11 and nine tests. These
observations establish diagnostic traversal, final item consumption, and later
peer progress for cooperative errors; they do not add scheduled events, retry,
panic or hang containment, API stabilization, or human acceptance.

The checkpoint is committed at
`6eefde2b49c6f4c93a82c97719f4673c93f1babf`; its
[hosted run](https://github.com/LunaMeerkats/flight-software-framework/actions/runs/36346952408)
passes every configured step, both strengthened direct regressions, 134
workspace tests in aggregate, both focused host targets, and the sample
executable. This documentation-only follow-up records that exact result; later
revisions need their own CI evidence.

## Messaging-construction diagnostics checkpoint

The 2026-09-29
[messaging-construction diagnostics review](MESSAGING_CONSTRUCTION_DIAGNOSTICS_REVIEW.md)
supplements RFF-REQ-003 and ADR-0010/0011 without changing attachment behavior.
`oversized_later_inbox_preserves_runtime_for_corrected_attachment` now proves
`MessagingRuntimeCreateError -> MessagingRuntimeCreateErrorKind ->
MessageBusCreateError` through `std::error::Error::source`, with exact agreement
between the traversed cause and typed construction kind.

The unchanged remainder of the regression proves returned-runtime ownership,
corrected attachment, fresh inboxes, retained application behavior, healthy
peer publication, and peer work. The focused runtime-messaging target passes
11 tests. This deterministic capacity-overflow evidence does not establish
allocator-exhaustion handling, every constructor error, automatic recovery,
API stabilization, or human acceptance. The checkpoint is committed at
`70beaedd8c315baeea3e399bb6a7cbf0a8ded9a9`; its
[hosted run](https://github.com/LunaMeerkats/flight-software-framework/actions/runs/36477080053)
passes every configured step, the strengthened regression, 134 workspace tests
in aggregate, both focused host targets, and the sample executable. This
documentation-only follow-up records that exact result; later revisions need
their own CI evidence.

## Configured-runtime construction diagnostics checkpoint

The 2026-09-30
[configured-runtime construction diagnostics review](CONFIGURATION_CONSTRUCTION_DIAGNOSTICS_REVIEW.md)
supplements RFF-REQ-006 and ADR-0018 without changing configured-runtime
construction. `configured_construction_failures_return_the_unchanged_table_lineage`
now proves `RuntimeConfigurationCreateError -> RuntimeCreateError` through
`std::error::Error::source` for zero capacity and deterministic `usize::MAX`
record-capacity overflow. Each traversed cause exactly matches the typed
`kind()` value.

The unchanged remainder of the regression proves that each returned table
retains active revision 2, rollback revision 1, and the next unused revision 3
after ownership recovery. The focused configuration-runtime target passes 11
tests. This evidence does not inject allocator exhaustion, execute unrelated
constructor wrappers, add automatic recovery, stabilize the public API, or
establish human acceptance. The checkpoint is committed at
`887f9965bc8db0939dc161ffc3a58ad7387d2910`; its
[hosted run](https://github.com/LunaMeerkats/flight-software-framework/actions/runs/36624191212)
passes every configured step, the strengthened regression, 134 workspace tests
in aggregate, both focused host targets, and the sample executable. This
documentation-only follow-up records that exact result; later revisions need
their own CI evidence.

## Configuration-operation diagnostics checkpoint

The 2026-10-01
[configuration-operation diagnostics review](CONFIGURATION_OPERATION_DIAGNOSTICS_REVIEW.md)
supplements RFF-REQ-006 and ADR-0017/0018 without changing configuration
behavior. `unconfigured_work_reports_absence_and_rejects_table_operations`
now proves that replacement and rollback terminate at the exact
`RuntimeConfigurationError::NotConfigured` value without a fabricated source.

`work_observes_activation_rejection_rollback_and_revision_non_reuse` now proves
the semantic chain `RuntimeConfigurationError -> ConfigurationError ->
MissionValidationError` and the structural chain `RuntimeConfigurationError ->
ConfigurationError` terminating at `NoRollbackAvailable`. Its unchanged state
observations retain active revision 2 after rejection, restore revision 1 once,
and assign revision 3 to the next accepted replacement.

The focused configuration-runtime target passes 11 tests; the locked workspace
baseline passes 134 tests. This evidence does not execute every standalone
configuration error through the runtime owner, add recovery or logging policy,
stabilize the API, or establish human acceptance. Publication and hosted
evidence remain separate. The checkpoint is committed at
`5372a52f888b38b0d725b74bbd330f40ef4a0a31`; its
[hosted run](https://github.com/LunaMeerkats/flight-software-framework/actions/runs/36770444600)
passes every configured step, both strengthened regressions, 134 workspace
tests in aggregate, both focused host targets, and the sample executable. This
documentation-only follow-up records that exact result; later revisions need
their own CI evidence.

## Returned-stop failure and peer dispatch checkpoint

The 2026-10-03 [returned-stop failure review](STOP_FAILURE_REVIEW.md)
supplements RFF-REQ-002, RFF-REQ-003, and the cooperative peer-operability
aspect of RFF-REQ-008. It adds stop-specific observations of full selected
inbox cleanup, terminal callback suppression, retained peer FIFO dispatch,
and later peer work. It does not add the work-failure event behavior required
by RFF-REQ-008; that requirement retains its existing event evidence.

`returned_stop_failure_preserves_peer_fifo_and_terminal_callback_gates`
passes with `cargo test --locked --test messaging_stop_failure` (one test).
The final locked workspace baseline passes 135 tests. It observes the concrete
stop-error chain, exact discard count two, peer FIFO with two old messages and
one new message, and unchanged state/inbox/callback traces after every terminal
rejection. The checkpoint is committed at
`cd7318e0bfdcedb33610e887cfd794f90d6f16cf`; its
[hosted run](https://github.com/LunaMeerkats/flight-software-framework/actions/runs/37018451102)
passes every configured step, the regression, 135 workspace tests in aggregate,
both focused host targets, and the sample executable. The
[CI baseline](CI_BASELINE.md) records the required hosted toolchain re-audit.
This documentation-only follow-up records that exact result; later revisions
need their own CI evidence. Human architecture acceptance remains separate.

## Copied message-topology ownership checkpoint

The 2026-10-04 [copied topology review](MESSAGE_TOPOLOGY_OWNERSHIP_REVIEW.md)
supplements RFF-REQ-003 and ADR-0010/0011 without changing their contracts.
`copied_topology_survives_caller_configuration_and_topic_changes` proves
original capacities, identities, route order, selective subscriptions, exact
FIFO and exhaustion after configuration/topic mutation and destruction.
`copied_runtime_topology_survives_caller_storage_changes_and_drop` proves
original capacities/subscriptions through registered unavailability, running
saturation, exact selected stop clearing, and restart reconnection after caller
storage changes and drops. Replacement topics remain unrouted in both owners.

The focused command `cargo test --locked --test message_bus --test runtime_messaging`
passes 10 standalone and 12 runtime tests. The runtime scenario observes
counts; it does not independently inspect queued payloads. The final locked
workspace baseline passes 137 tests with formatting, all-target check,
warnings-denied Clippy/rustdoc, and whitespace passing. The checkpoint is
committed at `ab9914618a739d4b7c8a46f0e14d7e12c55b6649`; its
[hosted run](https://github.com/LunaMeerkats/flight-software-framework/actions/runs/37128965033)
passes every configured step, both regressions, 137 workspace tests, both
focused host targets, and the sample executable. This documentation follow-up
records that exact result; later revisions need their own CI evidence.
Arbitrary shared topic
referents, dynamic subscriptions, allocator accounting, identity provenance,
API stabilization, and human acceptance remain outside this checkpoint.

## Inline message payload ownership checkpoint

The 2026-10-05 [inline payload review](MESSAGE_PAYLOAD_OWNERSHIP_REVIEW.md)
supplements RFF-REQ-003 and ADR-0010 without changing their contracts.
`inline_message_owns_payload_after_source_buffer_changes_and_drop` proves
original empty, short, and exact-limit payload slices after caller-vector
overwrite, clear, reuse, and destruction.
`queued_copies_survive_publisher_replacement_and_independent_consumption`
proves complete ordered fan-out, exact retained FIFO values after publisher
binding replacement/scope exit, and peer independence after selected dequeue
and returned-binding replacement. Both inboxes reach exact exhaustion.

`cargo test --locked --test message_bus` passes 12 tests. This standalone
checkpoint does not independently execute runtime dispatch with a mutated
publisher, validate shared topic referents, measure allocator behavior,
establish secure erasure, or complete human v0.1 acceptance. The final locked
workspace passes 139 tests with formatting, all-target check, warnings-denied
Clippy/rustdoc, and whitespace passing. Source/document/full-diff review passes.
The checkpoint is committed at `97e590f25d8a9845bb40452a50741639beea3999`;
its [hosted run](https://github.com/LunaMeerkats/flight-software-framework/actions/runs/37204799708)
passes the exact logged checkout and every configured step, both new tests,
139 workspace tests, both focused host targets, and the sample executable.
This documentation follow-up records that result; later revisions need their
own CI evidence. Human architecture acceptance remains separate.

## Event-record ownership checkpoint

The 2026-10-06 [event-record ownership review](EVENT_RECORD_OWNERSHIP_REVIEW.md)
supplements RFF-REQ-005 and ADR-0013 without changing their contracts.
`queued_records_survive_producer_replacement_and_scope_exit` proves exact
accepted metadata/FIFO after producer binding replacement, full rejection,
and scope exit. `dequeued_record_survives_slot_reuse_and_queue_destruction`
proves exact caller-retained metadata after the freed logical slot is reused
and a nonempty queue is destroyed. Existing scheduled replay already provides
indirect scope-exit and emptied-queue destruction observations.

`cargo test --locked --test event_queue` passes eight tests. The final locked
workspace passes 141 tests with formatting, all-target check, warnings-denied
Clippy/rustdoc, and whitespace passing. Source/document/full-diff review passes.
The checkpoint is committed at `814adcafe892aad3ecf960054ec1c6ff64ac98c7`;
its [hosted run](https://github.com/LunaMeerkats/flight-software-framework/actions/runs/37315061868)
passes the exact logged checkout, both new regressions, 141 workspace tests,
both focused host targets, the executed sample, and all configured steps.
This documentation follow-up records that result; later revisions require
their own CI evidence.
These plain enum observations do not establish shared-referent isolation,
deallocation instrumentation, whole-process bounds, identity/clock provenance,
broader event production, or human architecture acceptance.

## Ordinary-work configuration-view refresh checkpoint

The 2026-10-07
[configuration-view refresh review](CONFIGURATION_VIEW_REFRESH_REVIEW.md)
supplements RFF-REQ-006 and ADR-0017/0018 without changing their contracts.
The extended `work_context_exposes_only_the_used_configuration_prefix`
regression observes four ordinary callbacks: revision 1 with exact-capacity
`[4, 5, 6, 7]`, revision 2 with `[8]`, revision 3 with configured empty bytes,
then revision 2 with `[8]` after rollback. It checks four callback calls and the
exact complete copied observations after the runtime is destroyed.

Standalone tests already cover shorter snapshot storage, runtime tests cover
fixed-length activation/rejection/rollback, and the returned host report
retains copied scalar observations after runtime destruction. Borrowing probes
already reject mutable storage and callback-byte escape. This checkpoint
targets used-length refresh through production ordinary work rather than
introducing another borrowing claim. The focused target passes 11 tests and
the final locked baseline passes 141 without a new exception. Source/document/
diff review passes. Checkpoint `16fb457f6ee7a49109ef1e245c59ea5ec9588922`
has [successful hosted verification](https://github.com/LunaMeerkats/flight-software-framework/actions/runs/37468611582)
for the exact logged checkout and all 20 reported steps, including the
strengthened regression, 141 workspace tests, both focused host targets, and
the sample executable. It does not add message/lifecycle callback access,
typed decoding, caller-copy resource bounds,
allocator instrumentation, API stabilization, or human v0.1 acceptance.

## Dispatch availability refresh evidence

The 2026-10-08
[dispatch availability review](DISPATCH_AVAILABILITY_REFRESH_REVIEW.md)
supplements RFF-REQ-003 and ADR-0011/0012 without changing their contracts.
The extended `dispatch_refreshes_peer_availability_after_lifecycle_change`
regression runs three publisher callbacks while a peer is running, stopped,
and restarted. Callback reports change from delivered to unavailable
and back to delivered. Stop clears the initial reply, the unavailable
publication queues nothing, and the reconnected peer consumes exactly the new
reply before an empty dispatch produces no additional callback.

External publication already covers empty restart reconnection, and the
original dispatch regression covers the transition to stopped availability.
The extension checks refresh of a previously stopped callback snapshot.
The focused target passes six tests and the final locked baseline passes 141
without a new lint exception or production change. Exact publication-report
classifications and complete one-destination outcomes are asserted.
Source/document/diff review passes. Checkpoint
`44709878005d8b91df8411f9e2ccc8179d21ddde` has
[successful hosted verification](https://github.com/LunaMeerkats/flight-software-framework/actions/runs/37626284281)
for the exact logged checkout and all 20 reported steps, including the
strengthened regression, 141 workspace tests, both focused host targets, and
the sample executable.
It does not add automatic retry, failed-record recovery, concurrency, or
human v0.1 acceptance.

## Finite standalone message-sequence evidence

The 2026-10-10 [sequence review](MESSAGE_SEQUENCE_REVIEW.md) supplements
RFF-REQ-003 and ADR-0004/0010. The public integration test
`all_bounded_publication_dequeue_sequences_match_reference_history` explores
55,987 traces of lengths zero through six, totaling 324,726 generated
operations plus final observational drains. One fixed topology uses capacities
[1,2,2], Command/Telemetry/Unrouted publication and dequeue operations for each inbox.
An independent accepted-history/cursor oracle checks exact ordered destination
outcomes, classification, capacities, pending counts, every semantic dequeue
and all retained FIFO suffixes. Six isolated faulty source copies compile and
are rejected by test assertions; production source is unchanged.

This adds finite sequence-composition evidence beyond selected traces, not a
proof of arbitrary sequence lengths, topologies, payloads, lifecycle dispatch,
allocation failures, concurrency or whole-process resource bounds. Local
evidence is recorded in the linked review. Checkpoint
`82078b3656481ec9527aaa059e159ca446c54aec` has
[successful hosted verification](https://github.com/LunaMeerkats/flight-software-framework/actions/runs/37935055379)
for its exact logged checkout and all 20 reported steps, including 142 workspace
tests and the configured host/sample checks. Existing
requirements, host review dispositions and consequential gates are unchanged.

## Finite runtime lifecycle sequence evidence

The 2026-10-11 [runtime sequence review](RUNTIME_MESSAGE_SEQUENCE_REVIEW.md)
supplements RFF-REQ-002/003 and ADR-0003/0004/0011/0012. The public integration
test `all_bounded_publication_stop_restart_sequences_match_reference_history`
enumerates 19,531 traces and 112,305 generated operations: publication and stop/
restart for each of two initially Running successful passive applications,
capacities [1,2], one shared topic, lengths zero through six. An independent
Active/Paused model with accepted histories and discard watermarks predicts
exact ordered reports/classification, selected discard counts, lifecycle
outcomes, callback suppression, capacities and pending counts. Supplemental
final dispatch compares each retained topic/payload FIFO suffix, empty outcomes
and stopped rejection. Every generated prefix is itself enumerated.

This is finite successful-lifecycle composition evidence, not an exhaustive
dispatch model or coverage of Registered/Failed, callback failure, callback
publication, work, arbitrary topology, allocation failure or concurrency.
Checkpoint `c3eaa10cb013d1d4f5dbd11f6f0c4a3d4d98d37b` has
[successful hosted verification](https://github.com/LunaMeerkats/flight-software-framework/actions/runs/38054603275)
for its exact logged checkout/all 20 steps, 143 workspace tests and the
configured host/sample checks. The linked review distinguishes local/source
review from hosted execution and later documentation revisions.
Requirement meanings and prior host acceptance remain unchanged.

## Finite runtime ordinary-work failure sequence evidence

The 2026-10-12 [failure sequence review](RUNTIME_WORK_FAILURE_SEQUENCE_REVIEW.md)
supplements RFF-REQ-002/003 and the peer-operability aspect of RFF-REQ-008 under
ADR-0003/0009/0011. Public integration test
`all_bounded_work_failure_sequences_match_reference_history` runs both fault
roles across 39,062 traces and 224,610 generated operations. Independent
Active/Paused/Terminal states and accepted-history watermarks predict concrete
errors/source chains, exact selected discards, terminal publication outcomes,
rejected callback suppression and unchanged peers. Supplemental final healthy
work and passive topic/payload FIFO observations cover each enumerated prefix.
The final focused/full locked local checks pass one/144 workspace tests.

This does not add event, schedule, configuration, generated dispatch or arbitrary
fault-policy evidence. RFF-REQ-008's event aspect retains its existing tests;
requirements and historical evidence hashes remain unchanged. The linked review
records exact source blob, actual Codex reviewers, selected fault sensitivity,
local/source review and separate publication/hosted evidence.

Checkpoint `d40cd8f3810e41dc5b97e895c21df5bb9635de57` has
[successful hosted verification](https://github.com/LunaMeerkats/flight-software-framework/actions/runs/38141934356)
for its exact logged checkout/all 20 steps, 144 workspace tests and the configured
host/sample checks. Later documentation revisions require their own hosted result.

## Finite runtime message-callback failure sequence evidence

The 2026-10-13 [message sequence review](RUNTIME_MESSAGE_FAILURE_SEQUENCE_REVIEW.md)
supplements RFF-REQ-002/003 and peer operability under RFF-REQ-008 using ADR-0012.
Public test `all_bounded_message_failure_sequences_match_reference_history`
enumerates both fault roles across 2,186 traces and 12,030 generated
operations: publication and selected/peer dispatch through length six.
Independent Active/Terminal states and accepted histories/cursors predict oldest
input, immediate callback publication, selected clearing excluding in-flight,
exact error/source chains and retained peer FIFO. Final peer drains and already-
terminal fault rejection are supplemental observations.

Focused/full locked local checks pass one/145 workspace tests. The linked
review records source/sensitivity review and separate hosted evidence. This fixed
cooperative fault policy does not add message-error events, recovery, arbitrary
domains, lifecycle operations, allocation failure or concurrency evidence.
Existing requirement meanings, event evidence and historical hashes remain.

Checkpoint `fe40d592eb434a0730eac8c14744361e9d685200` has
[successful hosted verification](https://github.com/LunaMeerkats/flight-software-framework/actions/runs/38253819562)
for its exact logged checkout/all 20 steps, 145 workspace tests and the configured
host/sample checks. Later documentation revisions require their own hosted result.

## Finite messaging-owned schedule sequence evidence

The 2026-10-14 [schedule sequence review](MESSAGING_SCHEDULE_SEQUENCE_REVIEW.md)
supplements RFF-REQ-003/004 and peer operability under RFF-REQ-008 using
ADR-0015/0021. Public integration test
`all_bounded_messaging_schedule_sequences_match_reference_history` enumerates
both fault positions across 19,682 traces/147,624 generated operations:
Publish/Advance1s/Attempt through length eight with fixed physical agenda
[(0,1s),(1,1s),(0,2s),(1,2s)] and inbox capacities [1,2]. Independent time,
consumed-item and accepted-payload histories predict exact timing/clock reads,
final consumption on failure/rejection, concrete error/source chains, selected
discard counts, publication outcomes and retained peer progress. Final healthy
work/passive FIFO probes are supplemental observations.

Focused/full locked local checks pass one/146 workspace tests. Independent
source/oracle review accepts the model. This finite domain does not add
event/configuration, arbitrary agenda/clock, generated lifecycle/dispatch,
allocator-failure or concurrency evidence. Existing requirement meanings,
event evidence and historical hashes
remain. The linked review separates local, source and hosted evidence.

Checkpoint `0ca95560041f249911eb9d107cedd06f731ea159` has
[successful hosted verification](https://github.com/LunaMeerkats/flight-software-framework/actions/runs/38403821340)
for its exact logged checkout/all 20 steps, 146 workspace tests and configured
host/sample checks. Later documentation revisions require their own hosted result.

## Standalone configuration sequence checkpoint

The 2026-10-15 [configuration sequence review](CONFIGURATION_SEQUENCE_REVIEW.md)
supplements RFF-REQ-006 and ADR-0005/0017 without changing their contracts.
`all_bounded_configuration_sequences_match_reference_history` independently
checks accepted/rejected replacement and consume-once rollback against an
append-only acceptance/predecessor and movement history. One standalone table,
bound two, initial [1] and five operations through length six produce 19,531
traces/112,305 generated operations. Supplemental Rollback/ReplaceA/Rollback
probes add 58,593 observations outside generated counts.

Exact typed outcomes/source relationships, original revisions and used bytes
match after every step. Focused/full locked local checks pass one/147 workspace
tests. Runtime integration, exhaustion and validator suppression remain their
separate existing scenario/private evidence. Arbitrary candidates/validators/
bounds, initial rejection, runtime composition, allocation failures, panics/hangs
and concurrency are outside this model. Independent oracle/source review
accepts the frozen scope. Six selected final-copy faults compile then fail model
assertions; clean isolated control passes. Complete source/document/diff and
rendered content/structure reviews pass with Codex provenance.

Checkpoint `56a68a0c7c860dee02ac42e441f9857421aad164` has
[successful hosted verification](https://github.com/LunaMeerkats/flight-software-framework/actions/runs/38569938802)
for its exact logged checkout/all 20 steps, 147 workspace tests and configured
host/sample checks. Later documentation revisions require their own hosted
result. Existing requirement meanings and historical evidence remain.

## Runtime configuration/work sequence checkpoint

The 2026-10-16 [runtime configuration sequence review](RUNTIME_CONFIGURATION_SEQUENCE_REVIEW.md)
supplements RFF-REQ-006 and its lifecycle/peer-operability composition with
RFF-REQ-002/008. `all_bounded_runtime_configuration_sequences_match_reference_history`
uses a separate direct-runtime model: two initially Running applications, bound
two, initial [1], replacements [1]/[2,3], rejection [0], rollback, selected/peer
work and selected stop/restart, through length five for both selected indices.
The selected application fails on its second invoked work. The 74,898 traces /
363,792 generated operations compose changes while stopped or failed, retained
restart state, fresh copied work views, exact callback suppression and errors,
and healthy peer progress. Seven terminal probes per trace expose active content,
rollback history and next revision in 524,286 separate supplemental operations.
Independent acceptance/movement and lifecycle/callback histories supply the
reference. Existing standalone, exhaustion, service-owner and borrowing evidence
remains separate; requirement meaning and production behavior are unchanged.
Focused/full locked checks pass one/148 workspace tests. Independent oracle/
source/document/diff review accepts the scope; six selected compiling faults
fail behavioral assertions while the clean isolated control passes.
Checkpoint `283b07c280746dd6ac7c26b60bdaf0ab14e5bad3` has
[successful hosted verification](https://github.com/LunaMeerkats/flight-software-framework/actions/runs/38739984030)
at its exact logged checkout, all 20 steps and configured host/sample checks.
This does not establish a later documentation revision's hosted result.

## Standalone event-queue sequence evidence

The 2026-10-17 [event history review](EVENT_QUEUE_SEQUENCE_REVIEW.md)
supplements RFF-REQ-005's existing standalone queue evidence. The frozen domain
explores Emit(A), Emit(B), Dequeue at capacities one, two and three through
length eight: 29,523 traces and 221,436 generated operations. An append-only
accepted-record ledger and consumed ordinal predict exact results and retained
FIFO, including repeated equal records and opposing timestamp order. Terminal
drains are separate observations; runtime event production, ownership and
construction scenarios retain their distinct evidence. The public regression
`all_bounded_event_sequences_match_reference_history` and full locked baseline
pass one/149 workspace tests. Independent oracle/source review accepts test blob
`d865bbab4187415cd2460c8bd3ab13bfdbd06e54`. Requirement meaning and production
behavior are unchanged. Whole-tree/rendered-document/complete-diff review and
six compiling fault trials pass their defined expectations. Publication and
exact-revision hosted evidence are recorded in the focused checkpoint.
Checkpoint `7137e924819b8cc35f0c4f3464f80c3d8df1b149` has
[successful hosted verification](https://github.com/LunaMeerkats/flight-software-framework/actions/runs/38905783350)
at its exact logged checkout, all 20 steps and configured host/sample checks.
The [CI baseline](CI_BASELINE.md) records the 1.99.1 hosted toolchain and updated
image re-audit. A later documentation head requires its own completed result.

## Direct-runtime failure-event sequence evidence

The 2026-10-18 [runtime event history review](RUNTIME_EVENT_SEQUENCE_REVIEW.md)
supplements RFF-REQ-005/008 with two distinct returned-work errors, a healthy
peer, manual time, event dequeue and explicit rejected-event retry. The frozen
direct Runtime domain covers capacities one/two with an older diagnostic and
all seven-operation strings through length five: 39,216 traces and 189,546
generated operations. The symbolic accepted ledger/cursor, failure/invocation
history and numeric elapsed time remain independent of production storage and
transition helpers. Terminal peer work and retained FIFO drains are separate
observations. The public regression
`all_bounded_runtime_event_sequences_match_reference_history`, focused Clippy and
full locked baseline pass one/150 workspace tests. Independent source/oracle
review accepts test blob `0a175efa31066e00e05eb6ac7a13203292b1258e`.
Whole-tree/rendered-document review and six selected compiling fault trials pass
their defined expectations. Complete source/document/diff review accepts the
checkpoint. Published revision `9fc7e0240b36f7eca76f81c5b48030ff8904a338` has
[successful hosted verification](https://github.com/LunaMeerkats/flight-software-framework/actions/runs/39035017652)
at its exact logged checkout, all 20 steps and configured host/sample checks.
This does not establish a later documentation head's hosted result. Production
and requirement meanings are unchanged.
Messaging ownership/cleanup and internal commit-before-clock ordering remain
separate evidence boundaries.

## Messaging-owned failure-event sequence evidence

The 2026-10-19 [messaging event history review](MESSAGING_EVENT_SEQUENCE_REVIEW.md)
supplements RFF-REQ-003/005/008 by joining selected-inbox clearing and healthy
peer FIFO with event saturation, changing time and explicit rejected-event
retry. The separate frozen model uses two initially Running applications,
inbox capacities [1,2], both fault roles and event capacities one/two with an
older diagnostic. All seven-action strings through length five comprise
78,432 traces and 379,092 generated operations. Append-only message acceptance
histories, consumed ordinals/discard watermark, symbolic event ledger/cursor
and independent failure/time/invocation histories predict effects. Terminal
healthy peer work and message/event drains are separate observations.
`all_bounded_messaging_event_sequences_match_reference_histories` is the public
regression; focused test/Clippy and full locked checks pass one/151 workspace
tests. Independent oracle/source review accepts blob
`6d1d8c2dbcd45ca79d3914cdd7cc5ac73c3fa1af`; six selected compiling owner
faults fail behavioral assertions. Whole-tree/rendered-document and root complete-
diff review pass with independent Codex records_review acceptance. Published
checkpoint `27194287b8670b75efac05f3a3f0a7de38a312d5` has
[successful hosted verification](https://github.com/LunaMeerkats/flight-software-framework/actions/runs/39130580285)
at its exact logged checkout, all 20 steps and configured host/sample evidence.
Later documentation requires its own completed hosted result. Existing
requirement meanings and production behavior are unchanged. Other lifecycle operations,
configuration, schedules, arbitrary callbacks and multiple work failures remain
separate evidence boundaries.

## Practical-library direction beyond the v0.1 baseline

[ADR-0025](../adr/0025-practical-library-development.md) records the user's
2026-10-19 product direction and autonomous progression authority. RFF-REQ-001
through RFF-REQ-008 retain their recorded meanings and exact host evidence.
They are the first milestone's baseline rather than an exhaustive product scope.
Later behavior and consumer-readiness claims require versioned requirements and
actual public-API integration/review evidence; direction alone verifies neither.

## Evidence policy

"Verified" requires all of the following:

- an exact test, review artefact, or other observable evidence;
- the successful command that exercised it when applicable, or the documented
  procedure and result for a review, identifying the actual autonomous or human
  reviewer;
- the commit hash containing the evidence; and
- requirement wording that matches what was actually demonstrated.

A compiled interface, an ignored test, an unexecuted test, or a planned command
is not verification. Environment-only failures must be recorded as failures or
blocked checks, not silently treated as passes.
