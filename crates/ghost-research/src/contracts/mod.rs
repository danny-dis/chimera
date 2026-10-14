//! Standalone research wire contracts; findings never authorize deployment.

macro_rules! validated_struct {
    ($name:ident { $(pub $field:ident: $ty:ty),* $(,)? }) => {
        #[derive(Clone, Debug, PartialEq, serde::Serialize)]
        pub struct $name { $(pub $field: $ty),* }

        impl<'de> serde::Deserialize<'de> for $name {
            fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> std::result::Result<Self, D::Error> {
                #[derive(serde::Deserialize)]
                #[serde(deny_unknown_fields)]
                struct Wire { $($field: $ty),* }
                let wire = <Wire as serde::Deserialize>::deserialize(deserializer)?;
                let value = Self { $($field: wire.$field),* };
                value.validate().map_err(serde::de::Error::custom)?;
                Ok(value)
            }
        }
    };
}

mod candidate;
mod digest;
mod finding;
mod metric;
mod name;
mod study;
mod trial;
mod validation;

pub use candidate::{CandidateArtifact, CandidateConfig, CandidateSearchSpace};
pub use digest::Digest;
pub use finding::{Finding, FindingDecision};
pub use metric::{
    Coverage, CoverageRequirement, Measurement, MetricBounds, MetricDirection, MetricObservation,
    MetricSpec, MetricUnit, UnknownReason,
};
pub use name::MetricName;
pub use study::{BudgetLimits, EvidenceKind, ExecutionMode, StudyPlan};
pub use trial::{Phase, TrialReceipt, TrialStatus};
