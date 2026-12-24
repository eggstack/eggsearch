//! Bounded `(subquery, provider)` dispatch with global and per-provider concurrency limits.
//! Results are ordered deterministically so task completion order cannot change aggregation.

mod execution;
mod types;

pub(crate) use execution::dispatch_parallel;
pub use types::{partition_roles_for_engine, RoleCapabilityPartition};
pub(crate) use types::{
    CapabilityDisposition, DispatchConfig, DispatchJob, DispatchOutput, RequestDeadlineStats,
};
