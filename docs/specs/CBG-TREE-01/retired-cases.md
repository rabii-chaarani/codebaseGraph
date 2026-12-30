# D09 retirement coverage · coordinator

Original test names identify the retired scenario at 7ec50e9. The target key maps each case to the replacement boundary. Shared tests exercise the same absence guarantee for all paths to a removed producer. Surviving protections remain separately tested.

- `artifact_store` Legacy partition reuse, origin and corruption → storage::syntax::{tests,checked_tests} immutable receipt reuse and recovery, no duplicate cache in retirement::only_syntax_artifacts
- `db_writer` Database ingestion and extension boundary → retirement::removed_dependency_and_database_worker_cannot_be_selected rejects old executor and package, worker supervision remains in refresh_recovery_process
- `search_index` Database postings and ranking → api::graph_read::offline tests, syntax_api::syntax_contract and retirement::only_syntax_artifacts
- `syntax_materializer` Semantic node/edge construction → parser::tree_sitter::tests named grammar traversal and retirement::only_syntax_artifacts rejects semantic payloads
- `staging_writer` COPY import and spools → retirement::only_syntax_artifacts and removed_dependency_and_database_worker_cannot_be_selected, storage::syntax::checked_tests precommit preservation
- `partition_builder` Relational partitions → storage::syntax::tests incremental equivalence and retirement::only_syntax_artifacts
- `normalize` Semantic capture normalization → parser::tree_sitter::tests::comparison exact syntactic traversal
- `parser` Document parsing and semantic annotations → parser::tree_sitter::tests grammar comparison, rejects_unsupported_languages and retirement::only_syntax_artifacts
- `profiles` Document suffixes → profiles::tests::base_profiles_recognize_documented_language_suffixes asserts no md/mdx support
- `scan` Snapshot spool, v5 change detection → scan::syntax::tests, syntax_migration::plan_uses_current_syntax_inventory_without_publication and retirement::only_syntax_artifacts
- `execution` Legacy planning/build → syntax_migration and storage::syntax::tests incrementality, checked_tests and retirement::only_syntax_artifacts
- `api/materialization` Legacy publication → syntax_migration, storage::syntax::checked_tests and api::materialization::migration::tests authority, preserved evidence and retry

| Original file | Scenario | Target key |
|---|---|---|
| `src/api/materialization/execution/tests/mod.rs` | `refresh_rebuild_cannot_be_skipped` | `api/materialization` |
| `src/api/materialization/manifest/tests/mod.rs` | `nested_manifest_round_trip` | `api/materialization` |
| `src/api/materialization/publication/tests/mod.rs` | `retirement_failure_marks_direct_pending` | `api/materialization` |
| `src/api/materialization/publication/tests/mod.rs` | `deferred_recovery_keeps_maintenance_pending` | `api/materialization` |
| `src/api/materialization/publication/tests/mod.rs` | `unbound_publication_requires_no_identity` | `api/materialization` |
| `src/api/materialization/report/tests/mod.rs` | `ignored_paths_are_prefix_matched` | `api/materialization` |
| `src/api/materialization/storage/tests/mod.rs` | `cleanup_rejects_existing_directory` | `api/materialization` |
| `src/api/materialization/storage/tests/mod.rs` | `managed_candidate_recovers_run` | `api/materialization` |
| `src/api/materialization/storage/tests/mod.rs` | `rebuild_requires_explicit_unplanned_build` | `api/materialization` |
| `src/api/materialization/tests/cleanup.rs` | `dc_epoch_manifest_finalization_advances_tracked_reference_domain` | `api/materialization` |
| `src/api/materialization/tests/cleanup.rs` | `refresh_noop_aborts_prepared_writer_when_storage_identity_rebinds` | `api/materialization` |
| `src/api/materialization/tests/cleanup.rs` | `deferred_artifact_collection_preserves_unregistered_foreign_state` | `api/materialization` |
| `src/api/materialization/tests/cleanup.rs` | `committed_direct_graph_survives_deferred_artifact_collection` | `api/materialization` |
| `src/api/materialization/tests/cleanup.rs` | `committed_managed_graph_survives_deferred_artifact_collection` | `api/materialization` |
| `src/api/materialization/tests/cleanup.rs` | `committed_direct_graph_survives_real_workspace_cleanup_failure` | `api/materialization` |
| `src/api/materialization/tests/cleanup.rs` | `direct_abort_retains_candidate_staging_and_phase_evidence_while_lease_is_held` | `api/materialization` |
| `src/api/materialization/tests/cleanup.rs` | `prepublication_failures_close_managed_runs_and_clean_legacy_direct_run_state` | `api/materialization` |
| `src/api/materialization/tests/cleanup.rs` | `cleanup_errors_are_appended_without_hiding_the_primary_failure` | `api/materialization` |
| `src/api/materialization/tests/managed.rs` | `managed_committed_native_result_survives_real_run_disposal_failure` | `api/materialization` |
| `src/api/materialization/tests/managed.rs` | `managed_native_pointer_error_is_primary_and_retains_publishing_evidence` | `api/materialization` |
| `src/api/materialization/tests/managed.rs` | `managed_native_postreconcile_active_change_remains_primary` | `api/materialization` |
| `src/api/materialization/tests/managed.rs` | `bounded_measurement_counts_actual_native_graph_and_active_cache_without_following_foreign_link` | `api/materialization` |
| `src/api/materialization/tests/managed.rs` | `managed_native_verification_snapshot_drops_before_writer_release` | `api/materialization` |
| `src/api/materialization/tests/mod.rs` | `idle_refresh_retries_writer_contention_without_staging_a_build` | `api/materialization` |
| `src/api/materialization/validation/tests/mod.rs` | `physical_counts_require_both_matches` | `api/materialization` |
| `src/artifact_store/envelope.rs` | `header_requires_both_key_and_format_version` | `artifact_store` |
| `src/artifact_store/keys.rs` | `artifact_hex_rejects_uppercase_and_non_ascii` | `artifact_store` |
| `src/artifact_store/lookup.rs` | `listing_requires_a_valid_key_matching_its_prefix` | `artifact_store` |
| `src/artifact_store/publication/tests/mod.rs` | `comparison_rewinds_before_reading` | `artifact_store` |
| `src/artifact_store/publication/tests/mod.rs` | `only_a_missing_receipt_permits_attestation` | `artifact_store` |
| `src/artifact_store/publication/tests/mod.rs` | `temporary_name_includes_key_and_nonce` | `artifact_store` |
| `src/artifact_store/publication/tests/mod.rs` | `publication_requires_a_matching_partition_key` | `artifact_store` |
| `src/artifact_store/tests/cache.rs` | `transient_partition_loads_only_actual_created_file_and_preserves_replacement` | `artifact_store` |
| `src/artifact_store/tests/cache.rs` | `transient_fallback_selects_only_explicit_canonical_payload_conflict` | `artifact_store` |
| `src/artifact_store/tests/cache.rs` | `artifact_store_roundtrips_raw_partition_and_reuses_existing_payload` | `artifact_store` |
| `src/artifact_store/tests/cache.rs` | `artifact_store_treats_corrupt_or_mismatched_payloads_as_cache_miss` | `artifact_store` |
| `src/artifact_store/tests/cache.rs` | `artifact_store_rejects_prior_format_envelopes` | `artifact_store` |
| `src/artifact_store/tests/cache.rs` | `artifact_store_rejects_wrong_expected_content` | `artifact_store` |
| `src/artifact_store/tests/cache.rs` | `malformed_artifact_keys_are_treated_as_cache_miss_and_safe_delete_noops` | `artifact_store` |
| `src/artifact_store/tests/cache.rs` | `artifact_store_commits_only_durable_artifact_directories` | `artifact_store` |
| `src/artifact_store/tests/cache.rs` | `corrupt_existing_artifact_is_preserved_on_prepublication_failure` | `artifact_store` |
| `src/artifact_store/tests/cache.rs` | `artifact_cleanup_rejects_symlinked_entries` | `artifact_store` |
| `src/artifact_store/tests/cache.rs` | `dc_s3_artifact_producing_guard_covers_write_reuse_replace_and_failure` | `artifact_store` |
| `src/artifact_store/tests/mod.rs` | `artifact_key_changes_when_inputs_change` | `artifact_store` |
| `src/artifact_store/tests/mod.rs` | `streaming_partition_checksum_matches_the_legacy_canonical_payload` | `artifact_store` |
| `src/artifact_store/tests/origin.rs` | `dc_origin_parallel_parser_publications_both_retain_real_creation_receipts` | `artifact_store` |
| `src/artifact_store/tests/origin.rs` | `dc_origin_actual_fresh_publication_reuse_bounded_receipt_and_old_load_no_attestation` | `artifact_store` |
| `src/artifact_store/tests/origin.rs` | `dc_origin_missing_payload_is_republished_without_adopting_retained_directory` | `artifact_store` |
| `src/artifact_store/tests/origin.rs` | `dc_origin_missing_payload_refuses_unstamped_or_spoofed_receipt_birth` | `artifact_store` |
| `src/artifact_store/tests/origin.rs` | `dc_origin_unproven_empty_or_different_canonical_is_never_moved_or_overwritten` | `artifact_store` |
| `src/artifact_store/tests/origin.rs` | `dc_origin_created_temp_foreign_neighbor_stays_at_original_name_on_failure` | `artifact_store` |
| `src/artifact_store/tests/origin.rs` | `dc_origin_optional_busy_publisher_still_writes_rooted_untracked_payload` | `artifact_store` |
| `src/artifact_store/tests/origin.rs` | `dc_origin_optional_receipt_completion_failure_preserves_actual_published_payload` | `artifact_store` |
| `src/artifact_store/tests/origin.rs` | `dc_origin_completed_receipt_remains_origin_only_for_nonfinite_loader_failure` | `artifact_store` |
| `src/artifact_store/transient.rs` | `fallback_path_uses_the_full_nonce` | `artifact_store` |
| `src/db_writer/access.rs` | `literal_rejects_empty_path` | `db_writer` |
| `src/db_writer/access.rs` | `retry_recognizes_case_insensitive_busy` | `db_writer` |
| `src/db_writer/extensions/tests.rs` | `supports_prebuilt_and_source_built_ladybug_extension_cache_versions` | `db_writer` |
| `src/db_writer/extensions/tests.rs` | `bundled_extension_archives_decompress_before_cache_seed` | `db_writer` |
| `src/db_writer/extensions/tests.rs` | `extensions_preserve_install_order` | `db_writer` |
| `src/db_writer/phase.rs` | `workspace_scope_restores_previous_root` | `db_writer` |
| `src/db_writer/phase.rs` | `phase_registration_never_reuses_existing_workspace` | `db_writer` |
| `src/db_writer/phase/tests/mod.rs` | `phase_copy_target_preserves_quotes_and_rejects_incomplete_statements` | `db_writer` |
| `src/db_writer/phase/tests/mod.rs` | `phase_registry_scope_restores_nested_and_unwound_contexts` | `db_writer` |
| `src/db_writer/phase/tests/mod.rs` | `scoped_phase_request_lives_outside_candidate_and_preserves_database_path` | `db_writer` |
| `src/db_writer/phase/tests/mod.rs` | `phase_test_allocation_is_scoped_to_the_ready_loader` | `db_writer` |
| `src/db_writer/phase/tests/mod.rs` | `phase_test_allocation_requires_trigger_and_rejects_unbounded_memory` | `db_writer` |
| `src/db_writer/phase/tests/mod.rs` | `phase_protocol_requires_v2_containment_contract` | `db_writer` |
| `src/db_writer/phase/tests/mod.rs` | `error_tail_reads_at_most_the_limit_and_decodes_utf8_lossily` | `db_writer` |
| `src/db_writer/phase/tests/mod.rs` | `error_tail_reader_requests_no_more_than_the_limit` | `db_writer` |
| `src/db_writer/phase/tests/mod.rs` | `oversized_native_error_preserves_query_vs_explicit_checkpoint_boundary` | `db_writer` |
| `src/db_writer/phase/tests/mod.rs` | `isolated_error_keeps_context_inside_the_cap` | `db_writer` |
| `src/db_writer/phase/tests/mod.rs` | `phase_trace_process_instance_is_stable_across_calls_and_threads` | `db_writer` |
| `src/db_writer/phase/tests/mod.rs` | `copy_trace_metadata_reports_generated_file_bytes` | `db_writer` |
| `src/db_writer/phase/tests/mod.rs` | `phase_request_v2_preserves_thread_setting` | `db_writer` |
| `src/db_writer/phase/tests/mod.rs` | `utf8_truncation_does_not_split_codepoints` | `db_writer` |
| `src/db_writer/phase/tests/mod.rs` | `copy_source_decodes_tab_escape` | `db_writer` |
| `src/db_writer/phase/tests/mod.rs` | `allocation_rejects_oversized_values` | `db_writer` |
| `src/db_writer/phase/tests/mod.rs` | `phase_protocol_rejects_next_version` | `db_writer` |
| `src/db_writer/phase/tests/mod.rs` | `plain_request_creation_refuses_existing_files` | `db_writer` |
| `src/db_writer/phase/tests/mod.rs` | `local_request_path_includes_sequence` | `db_writer` |
| `src/db_writer/phase/tests/mod.rs` | `bound_workspace_survives_cleanup` | `db_writer` |
| `src/db_writer/phase/tests/mod.rs` | `registry_workspace_uses_request_parent` | `db_writer` |
| `src/db_writer/phase/tests/mod.rs` | `phase_query_keeps_successful_if_not_exists_idempotence_but_surfaces_native_error` | `db_writer` |
| `src/db_writer/schema/tests.rs` | `classifies_fts_indexes_after_copy_without_reordering_each_phase` | `db_writer` |
| `src/db_writer/schema/tests.rs` | `extension_setup_is_always_pre_copy` | `db_writer` |
| `src/db_writer/schema/tests.rs` | `disabled_fts_filters_provided_extension_and_index_statements` | `db_writer` |
| `src/db_writer/schema/tests.rs` | `fts_setup_ignores_case_and_trailing_space` | `db_writer` |
| `src/db_writer/tests/mod.rs` | `native_writer_loads_json_staging_through_ladybug_copy` | `db_writer` |
| `src/db_writer/tests/mod.rs` | `native_writer_loads_multiple_chunks_into_one_primary_key_table` | `db_writer` |
| `src/db_writer/tests/mod.rs` | `transient_database_error_detection_matches_ladybug_lock_failures` | `db_writer` |
| `src/db_writer/tests/mod.rs` | `transient_database_retry_replays_operation_until_success` | `db_writer` |
| `src/db_writer/tests/mod.rs` | `guarded_database_move_and_connection_retain_physical_family` | `db_writer` |
| `src/db_writer/tests/mod.rs` | `guarded_database_failed_native_open_releases_exclusion` | `db_writer` |
| `src/db_writer/tests/mod.rs` | `guarded_database_unwind_closes_native_handle_and_releases_exclusion` | `db_writer` |
| `src/db_writer/tests/mod.rs` | `guarded_database_rejects_symlink_and_hardlink_resources_before_open` | `db_writer` |
| `src/db_writer/tests/mod.rs` | `guarded_database_unicode_alias_retains_physical_parent_exclusion` | `db_writer` |
| `src/db_writer/tests/mod.rs` | `guarded_database_readonly_rejects_parent_without_coordination_write_access` | `db_writer` |
| `src/db_writer/tests/mod.rs` | `guarded_database_native_path_rejects_transforms_before_filesystem_effects` | `db_writer` |
| `src/db_writer/tests/mod.rs` | `guarded_database_native_path_rejects_full_non_utf8_before_effects` | `db_writer` |
| `src/db_writer/tests/mod.rs` | `guarded_database_relative_native_open_uses_one_absolute_guarded_resource` | `db_writer` |
| `src/db_writer/tests/mod.rs` | `guarded_database_symlink_parent_traversal_cannot_bind_another_native_resource` | `db_writer` |
| `src/db_writer/tests/mod.rs` | `guarded_database_native_path_rejects_unsupported_windows_prefixes` | `db_writer` |
| `src/db_writer/tests/mod.rs` | `guarded_database_windows_encoding_policy_checks_the_complete_native_path` | `db_writer` |
| `src/db_writer/tests/mod.rs` | `guarded_database_windows_preserves_disk_unc_and_canonical_namespace_spelling` | `db_writer` |
| `src/db_writer/tests/mod.rs` | `guarded_database_windows_canonicalized_parent_native_use_retains_exclusion` | `db_writer` |
| `src/db_writer/tests/mod.rs` | `guarded_database_windows_extended_long_native_path_retains_prefix_and_exclusion` | `db_writer` |
| `src/db_writer/tests/mod.rs` | `guarded_database_windows_non_ascii_parent_follows_effective_file_api_codepage` | `db_writer` |
| `src/db_writer/write/tests/mod.rs` | `isolated_phase_schedule_stops_after_first_error_without_replay` | `db_writer` |
| `src/db_writer/write/tests/mod.rs` | `query_errors_are_not_suppressed_by_duplicate_ddl_wording` | `db_writer` |
| `src/db_writer/write/tests/mod.rs` | `node_targets_exclude_connector_tables` | `db_writer` |
| `src/db_writer/write/tests/mod.rs` | `indexes_emit_early_table_once` | `db_writer` |
| `src/db_writer/write/tests/mod.rs` | `single_chunk_indexes_are_sorted_before_connectors` | `db_writer` |
| `src/execution/parallel/tests/mod.rs` | `execution_plan_uses_scanned_source_after_repository_is_removed` | `execution` |
| `src/execution/parallel/tests/mod.rs` | `parallelism_is_capped_by_the_configured_worker_pool` | `execution` |
| `src/execution/parallel/tests/mod.rs` | `bounded_worker_pool_delivers_results_in_path_order` | `execution` |
| `src/execution/parallel/tests/mod.rs` | `prior_manifest_schema_forces_rebuild_even_when_artifact_key_matches` | `execution` |
| `src/execution/parallel/tests/mod.rs` | `worker_limit_handles_empty_and_disabled_pools` | `execution` |
| `src/execution/parallel/tests/mod.rs` | `partition_budget_saturates_at_the_stream_buffer` | `execution` |
| `src/execution/parallel/tests/mod.rs` | `snapshot_lookup_reports_the_missing_path` | `execution` |
| `src/execution/parallel/tests/mod.rs` | `result_window_rejects_overwriting_an_unconsumed_slot` | `execution` |
| `src/execution/plan.rs` | `candidates_filter_changes_but_keep_unchanged_paths` | `execution` |
| `src/execution/run/tests/mod.rs` | `dc_s2_public_pipeline_keeps_use_guards_through_final_result_assembly` | `execution` |
| `src/execution/run/tests/mod.rs` | `dc_s2_pure_planning_does_not_create_use_coordination_files` | `execution` |
| `src/execution/run/tests/mod.rs` | `scanned_payload_completes_materialization_after_source_removal` | `execution` |
| `src/execution/run/tests/mod.rs` | `unchanged_partitions_reuse_artifacts_without_reparsing` | `execution` |
| `src/execution/run/tests/mod.rs` | `missing_or_corrupt_unchanged_artifacts_rebuild_from_scanned_sources` | `execution` |
| `src/execution/run/tests/mod.rs` | `cached_and_clean_builds_stage_identical_rows` | `execution` |
| `src/execution/run/tests/mod.rs` | `deleted_files_are_excluded_from_materialized_entries` | `execution` |
| `src/execution/run/tests/mod.rs` | `graph_summary_counts_unique_ids_once` | `execution` |
| `src/execution/run/tests/mod.rs` | `digest_only_build_changes_can_reuse_all_raw_artifacts` | `execution` |
| `src/execution/run/tests/mod.rs` | `artifact_reuse_preserves_materialization_output` | `execution` |
| `src/execution/run/tests/mod.rs` | `spill_chunk_conversion_checks_platform_overflow` | `execution` |
| `src/execution/run/tests/mod.rs` | `planned_key_reports_missing_manifest_path` | `execution` |
| `src/execution/run/tests/mod.rs` | `write_metrics_are_empty_until_database_loading` | `execution` |
| `src/execution/run/tests/mod.rs` | `progress_keeps_only_the_last_frame_for_each_phase` | `execution` |
| `src/execution/run/tests/mod.rs` | `transient_slots_are_reserved_empty_for_every_path` | `execution` |
| `src/execution/run/tests/mod.rs` | `staged_entries_start_empty` | `execution` |
| `src/normalize/tests.rs` | `contextual_mapping_precedes_fallback_and_keeps_manifest_order` | `normalize` |
| `src/parser/fields.rs` | `assignment_labels_retain_target_and_value` | `parser` |
| `src/parser/fields.rs` | `python_aliases_skip_blanks_and_keep_original_names` | `parser` |
| `src/parser/fields.rs` | `fallback_labels_skip_empty_and_non_string_fields` | `parser` |
| `src/parser/markdown.rs` | `headings_require_whitespace_and_at_most_six_markers` | `parser` |
| `src/parser/tests/mod.rs` | `rust_tree_sitter_parser_marks_profile_captures` | `parser` |
| `src/parser/tests/mod.rs` | `tree_sitter_parser_preserves_named_child_order_and_field_names` | `parser` |
| `src/parser/tests/mod.rs` | `markdown_parser_marks_children_without_grammar_field_names` | `parser` |
| `src/parser/tests/mod.rs` | `go_tree_sitter_parser_derives_import_and_call_labels` | `parser` |
| `src/parser/tests/mod.rs` | `css_tree_sitter_parser_preserves_stylesheet_structure` | `parser` |
| `src/parser/tests/mod.rs` | `typescript_tree_sitter_parser_marks_profile_captures` | `parser` |
| `src/parser/tests/mod.rs` | `tsx_tree_sitter_parser_uses_the_tsx_grammar` | `parser` |
| `src/parser/tests/mod.rs` | `javascript_tree_sitter_parser_marks_profile_captures_and_jsx` | `parser` |
| `src/parser/tests/mod.rs` | `html_tree_sitter_parser_preserves_document_structure` | `parser` |
| `src/parser/tests/mod.rs` | `webassembly_tree_sitter_parser_marks_named_semantics` | `parser` |
| `src/parser/tests/mod.rs` | `webassembly_tree_sitter_parser_keeps_anonymous_constructs_syntax_only` | `parser` |
| `src/parser/tests/mod.rs` | `c_tree_sitter_parser_marks_profile_captures` | `parser` |
| `src/parser/tests/mod.rs` | `cpp_tree_sitter_parser_marks_profile_captures` | `parser` |
| `src/parser/tests/mod.rs` | `fortran_tree_sitter_parser_marks_profile_captures` | `parser` |
| `src/parser/tests/mod.rs` | `shared_package_prioritizes_the_tsx_grammar` | `parser` |
| `src/partition_builder/tests/mod.rs` | `graph_partition_roundtrips_through_json` | `partition_builder` |
| `src/partition_builder/tests/mod.rs` | `duplicate_ids_are_counted_and_keep_last_type` | `partition_builder` |
| `src/profiles/tests.rs` | `base_profiles_recognize_documented_language_suffixes` | `profiles` |
| `src/scan/tests/mod.rs` | `snapshot_hashing_keeps_the_exclusive_creator_open_until_publication` | `scan` |
| `src/scan/tests/mod.rs` | `v1_manifest_forces_full_scan_even_with_candidate_paths` | `scan` |
| `src/scan/tests/mod.rs` | `prior_manifest_schema_forces_a_full_rebuild` | `scan` |
| `src/scan/tests/mod.rs` | `custom_profiles_require_a_non_empty_grammar_version` | `scan` |
| `src/scan/tests/mod.rs` | `scan_spools_only_paths_that_require_rebuilding` | `scan` |
| `src/scan/tests/mod.rs` | `snapshot_copy_rejects_content_that_no_longer_matches_scan_metadata` | `scan` |
| `src/scan/tests/mod.rs` | `snapshot_copy_reports_a_source_that_disappeared_after_discovery` | `scan` |
| `src/scan/tests/mod.rs` | `scan_prunes_unreadable_hard_excluded_subtrees_before_traversal` | `scan` |
| `src/scan/tests/mod.rs` | `scan_excludes_generated_output_unless_explicitly_included` | `scan` |
| `src/scan/tests/mod.rs` | `v2_manifest_scans_all_supported_files_even_with_candidate_paths` | `scan` |
| `src/scan/tests/mod.rs` | `digest_mismatch_forces_full_scan_but_atomic_rebuild_does_not` | `scan` |
| `src/scan/tests/mod.rs` | `candidate_paths_do_not_hide_other_changed_or_deleted_files` | `scan` |
| `src/scan/tests/mod.rs` | `missing_manifest_forces_rebuild_even_if_digest_check_is_skipped` | `scan` |
| `src/scan/tests/mod.rs` | `unsupported_snapshot_skips_io_and_preserves_relative_name` | `scan` |
| `src/scan/tests/mod.rs` | `stable_source_reuses_identical_snapshot_and_rejects_collision` | `scan` |
| `src/scan/tests/mod.rs` | `idle_probe_cancels_without_staging_source_bytes` | `scan` |
| `src/scan/tests/mod.rs` | `idle_probe_cancels_during_a_single_large_source` | `scan` |
| `src/search_index/build/tests.rs` | `occurrence_term_rejects_invalid_utf8_and_oversized_terms` | `search_index` |
| `src/search_index/build/tests.rs` | `merge_width_is_bounded_at_both_ends` | `search_index` |
| `src/search_index/build/tests.rs` | `posting_counts_repeated_terms_per_document` | `search_index` |
| `src/search_index/build/tests.rs` | `document_counts_detect_token_overflow` | `search_index` |
| `src/search_index/build/tests.rs` | `empty_stem_defaults_to_table` | `search_index` |
| `src/search_index/io.rs` | `little_endian_integer_round_trip` | `search_index` |
| `src/search_index/io/term_bytes.rs` | `limit_is_checked_before_consuming_any_input` | `search_index` |
| `src/search_index/model.rs` | `layer_decoding_rejects_unknown_wire_codes` | `search_index` |
| `src/search_index/read.rs` | `table_size_checks_header_overflow` | `search_index` |
| `src/search_index/read.rs` | `lexicon_rejects_repeated_term` | `search_index` |
| `src/search_index/read.rs` | `query_normalizes_duplicates` | `search_index` |
| `src/search_index/tests/mod.rs` | `sidecar_build_and_search_use_deterministic_bm25_ties` | `search_index` |
| `src/search_index/tests/mod.rs` | `checksum_validation_rejects_corrupt_postings` | `search_index` |
| `src/search_index/tests/mod.rs` | `occurrence_sorting_stays_within_the_configured_chunk` | `search_index` |
| `src/search_index/tests/mod.rs` | `builder_consumes_all_staging_chunks_in_sequence` | `search_index` |
| `src/search_index/tests/mod.rs` | `document_larger_than_batch_target_roundtrips_within_format_limit` | `search_index` |
| `src/search_index/tests/mod.rs` | `document_format_bound_still_rejects_an_unreadable_record` | `search_index` |
| `src/search_index/tests/mod.rs` | `tokenizer_indexes_unicode_identifiers_case_insensitively` | `search_index` |
| `src/staging_writer/accumulator.rs` | `source_order_overflow_does_not_wrap` | `staging_writer` |
| `src/staging_writer/accumulator/finish.rs` | `endpoint_resolution_rejects_wrong_side` | `staging_writer` |
| `src/staging_writer/accumulator/finish.rs` | `duplicate_node_types_keep_the_first_table` | `staging_writer` |
| `src/staging_writer/accumulator/finish.rs` | `intermediate_tables_are_confined_to_the_run_directory` | `staging_writer` |
| `src/staging_writer/accumulator/output.rs` | `csv_encodes_relation_fields_in_order` | `staging_writer` |
| `src/staging_writer/accumulator/records.rs` | `raw_key_sizes_use_encoded_bytes` | `staging_writer` |
| `src/staging_writer/accumulator/schema.rs` | `declared_constraints_filter_pairs_but_ignore_incomplete_relations` | `staging_writer` |
| `src/staging_writer/accumulator/tests/output.rs` | `unregistered_preexisting_output_preserves_plain_write_behavior_without_adoption` | `staging_writer` |
| `src/staging_writer/accumulator/tests/output.rs` | `registered_spool_drop_preserves_unreceipted_injected_child_for_terminal_collection` | `staging_writer` |
| `src/staging_writer/accumulator/tests/output.rs` | `legacy_staging_gate_survives_finish_and_result_clones_until_loader_owner_drops` | `staging_writer` |
| `src/staging_writer/accumulator/tests/output.rs` | `json_output_rotates_at_the_byte_limit` | `staging_writer` |
| `src/staging_writer/accumulator/tests/output.rs` | `json_chunk_can_hold_two_rows_at_the_exact_byte_limit` | `staging_writer` |
| `src/staging_writer/accumulator/tests/output.rs` | `final_output_limits_include_json_framing_and_csv_header` | `staging_writer` |
| `src/staging_writer/accumulator/tests/output.rs` | `oversized_rows_use_individual_chunks_without_rejection` | `staging_writer` |
| `src/staging_writer/files.rs` | `stage_names_and_quoted_csv_fields_are_stable` | `staging_writer` |
| `src/staging_writer/merge.rs` | `merge_preserves_false_and_zero_but_replaces_empty_metadata` | `staging_writer` |
| `src/staging_writer/spill/tests/mod.rs` | `metrics_saturate_without_overflow_or_underflow` | `staging_writer` |
| `src/staging_writer/spill/tests/mod.rs` | `metrics_preserve_concurrent_charges_and_written_totals` | `staging_writer` |
| `src/staging_writer/spill/tests/mod.rs` | `metrics_track_aggregate_live_buffers_and_release_on_drop` | `staging_writer` |
| `src/staging_writer/spill/tests/mod.rs` | `multi_level_merge_removes_consumed_runs_and_stays_heap_bounded` | `staging_writer` |
| `src/staging_writer/spill/tests/mod.rs` | `jumbo_records_merge_across_multiple_levels_without_a_budget` | `staging_writer` |
| `src/staging_writer/spill/tests/mod.rs` | `mixed_small_and_jumbo_records_keep_sorted_values` | `staging_writer` |
| `src/staging_writer/spill/tests/mod.rs` | `dropping_final_stream_removes_owned_run_files` | `staging_writer` |
| `src/staging_writer/spill/tests/mod.rs` | `written_bytes_include_the_prefix_for_each_record` | `staging_writer` |
| `src/staging_writer/spill/tests/mod.rs` | `spill_buffer_charges_reject_size_overflow` | `staging_writer` |
| `src/staging_writer/spill/tests/mod.rs` | `record_codec_preserves_little_endian_prefix_and_body` | `staging_writer` |
| `src/staging_writer/spill/tests/mod.rs` | `equal_keys_pop_in_reader_order` | `staging_writer` |
| `src/staging_writer/spill/tests/mod.rs` | `failed_stream_start_releases_memory_and_preserves_inputs` | `staging_writer` |
| `src/staging_writer/tests/encoding.rs` | `copy_path_normalizes_windows_separators_for_ladybug` | `staging_writer` |
| `src/staging_writer/tests/encoding.rs` | `copy_path_strips_windows_extended_prefix_for_ladybug` | `staging_writer` |
| `src/staging_writer/tests/encoding.rs` | `csv_field_streaming_escapes_quotes_without_building_a_second_string` | `staging_writer` |
| `src/staging_writer/tests/ordering.rs` | `deterministic_output_sorts_rows_connectors_and_copy_statements` | `staging_writer` |
| `src/staging_writer/tests/ordering.rs` | `small_budget_forces_spill_without_changing_deterministic_output` | `staging_writer` |
| `src/staging_writer/tests/ordering.rs` | `single_record_larger_than_chunk_target_roundtrips` | `staging_writer` |
| `src/staging_writer/tests/rows.rs` | `writes_typed_rows_and_connectors_without_bulk_protocol` | `staging_writer` |
| `src/staging_writer/tests/rows.rs` | `writes_grammar_provenance_and_ordered_syntax_child_rows` | `staging_writer` |
| `src/staging_writer/tests/rows.rs` | `duplicate_typed_rows_keep_first_non_empty_fields` | `staging_writer` |
| `src/staging_writer/tests/rows.rs` | `connector_generation_requires_existing_endpoints` | `staging_writer` |
| `src/staging_writer/tests/rows.rs` | `connector_generation_allows_target_in_later_partition` | `staging_writer` |
| `src/syntax_materializer/arena.rs` | `node_view_preserves_parent_and_children` | `syntax_materializer` |
| `src/syntax_materializer/builder/edges.rs` | `edge_key_includes_kind` | `syntax_materializer` |
| `src/syntax_materializer/builder/nodes.rs` | `scope_name_uses_label_without_qualification` | `syntax_materializer` |
| `src/syntax_materializer/builder/nodes.rs` | `syntax_fields_preserve_order` | `syntax_materializer` |
| `src/syntax_materializer/builder/semantic.rs` | `assignment_labels_are_language_specific` | `syntax_materializer` |
| `src/syntax_materializer/builder/semantic.rs` | `unnamed_parameters_use_position` | `syntax_materializer` |
| `src/syntax_materializer/builder/semantic.rs` | `unknown_import_owners_use_scope` | `syntax_materializer` |
| `src/syntax_materializer/builder/semantic.rs` | `reference_metadata_records_the_original_label` | `syntax_materializer` |
| `src/syntax_materializer/builder/traversal/tests/mod.rs` | `file_label_uses_last_component` | `syntax_materializer` |
| `src/syntax_materializer/builder/traversal/tests/mod.rs` | `only_declarations_and_components_form_scopes` | `syntax_materializer` |
| `src/syntax_materializer/capture.rs` | `captured_references_keep_specific_overrides` | `syntax_materializer` |
| `src/syntax_materializer/capture.rs` | `python_traversal_skips_parameter_container` | `syntax_materializer` |
| `src/syntax_materializer/capture.rs` | `metadata_label_prefers_name_over_type` | `syntax_materializer` |
| `src/syntax_materializer/ids.rs` | `graph_ids_use_stable_digest_prefix` | `syntax_materializer` |
| `src/syntax_materializer/relations.rs` | `call_edges_exclude_file_targets` | `syntax_materializer` |
| `src/syntax_materializer/rows.rs` | `graph_rows_roundtrip_through_json` | `syntax_materializer` |
| `src/syntax_materializer/rows.rs` | `absent_field_name_is_omitted` | `syntax_materializer` |
| `src/syntax_materializer/tests/mod.rs` | `syntax_materializer_builds_python_class_and_method_rows` | `syntax_materializer` |
| `src/syntax_materializer/tests/mod.rs` | `syntax_materializer_builds_rust_function_rows` | `syntax_materializer` |
| `src/syntax_materializer/tests/mod.rs` | `syntax_materializer_builds_go_function_rows` | `syntax_materializer` |
| `src/syntax_materializer/tests/mod.rs` | `syntax_materializer_builds_empty_module_tree` | `syntax_materializer` |
| `src/syntax_materializer/tests/mod.rs` | `syntax_materializer_deduplicates_repeated_nodes` | `syntax_materializer` |
| `src/syntax_materializer/tests/mod.rs` | `syntax_materializer_manifest_ids_remain_stable` | `syntax_materializer` |
| `src/syntax_materializer/tests/mod.rs` | `syntax_materializer_materializes_ordered_grammar_tree_with_provenance` | `syntax_materializer` |
| `src/syntax_materializer/tests/mod.rs` | `unresolved_symbol_preserves_source_language` | `syntax_materializer` |

Additional coordinator cases in src/api/materialization/tests/request.rs
build_request_reads_manifest_and_merges_config_rules now checks isolation
from the old manifest alongside all selection assertions. In tests/syntax_api.rs
syntax_contract's mixed process case uses a real stale protocol marker in
place of the removed mode switch. Rejected typed legacy health inputs map
to deserialization rejection. The environment bypass has its own negative
case in tests/retirement.rs.

src/api/lifecycle/tests/mod.rs managed_instruction_block_replaces_stale_guidance_and_preserves_surrounding_text
moves semantic and hybrid examples to negative assertions and verifies supported
syntax commands, hooks, updates and surrounding text. Coordinator owns it.
