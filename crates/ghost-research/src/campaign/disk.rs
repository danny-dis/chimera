//! Conservative regular-file payload allowances, not filesystem allocation quotas.
//! Controlled trial files: 4*4MiB bundle, 2*4MiB inputs, 2*8MiB Python
//! outputs, 4*4MiB streams, 4*4MiB birth/receipt records, 13*4MiB artifact
//! copies/diagnostic. A 40*4MiB reservation exceeds that 124MiB sum.
//! Metadata covers both 16MiB snapshots, both 4MiB registries, artifact staging,
//! initialization journals and termination bookkeeping. No failed spend refunds.
pub const METADATA_CAPACITY: u64 = 64 * 1024 * 1024;
// Captured request, registered adapter, bounded streams, receipt and artifact copies.
pub const PROPOSAL_CAPACITY: u64 = 2 * 1024 * 1024;
pub const TRIAL_CAPACITY: u64 = 40 * 4 * 1024 * 1024 + 65536;
