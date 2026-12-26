pub(crate) fn candidate_reason(bit: u8) -> Option<&'static str> {
    const REASONS: &[&str] = &[
        "unknown_program_origin",
        "reference_in_use",
        "maintenance_admission_busy",
        "legacy_quiescence_required",
        "needs_recovery",
        "source_changed",
        "resource_limit",
        "retirement_in_progress",
        "permission_denied",
        "unsupported_layout",
        "new_direct_active",
        "cancelled",
        "cleanup_io_error",
    ];
    REASONS.get(usize::from(bit)).copied()
}
