use serde::{Deserialize, Serialize};

use super::{
    validation::{ids, require},
    MetricName,
};
use crate::error::Result;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MetricUnit {
    Ratio,
    Count,
    Bytes,
    Milliseconds,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MetricDirection {
    Maximize,
    Minimize,
}

validated_struct!(MetricBounds { pub min: f64, pub max: f64 });

impl MetricBounds {
    pub fn validate(&self) -> Result<()> {
        require(
            self.min.is_finite() && self.max.is_finite() && self.min <= self.max,
            "metric bounds must be finite and ordered",
        )
    }
}

validated_struct!(CoverageRequirement { pub min_cases: u32, pub min_cohorts: u32 });

impl CoverageRequirement {
    pub fn validate(&self) -> Result<()> {
        require(
            self.min_cases > 0 && self.min_cohorts > 0,
            "coverage limits must be nonzero",
        )
    }
}

validated_struct!(MetricSpec {
    pub name: MetricName,
    pub unit: MetricUnit,
    pub direction: MetricDirection,
    pub bounds: MetricBounds,
    pub coverage: CoverageRequirement,
});

impl MetricSpec {
    pub fn validate(&self) -> Result<()> {
        self.name.validate()?;
        self.bounds.validate()?;
        self.coverage.validate()?;
        require(
            self.bounds.min >= 0.0,
            "metric units require nonnegative bounds",
        )?;
        if self.unit == MetricUnit::Ratio {
            require(
                self.bounds.max <= 1.0,
                "ratio metric bounds must be within 0..=1",
            )?;
        }
        Ok(())
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum UnknownReason {
    Missing,
    Failed,
    NotMeasured,
    NotComparable,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "status", rename_all = "snake_case", deny_unknown_fields)]
pub enum Measurement {
    Known { value: f64 },
    Unknown { reason: UnknownReason },
}

impl Measurement {
    pub fn validate(&self, spec: &MetricSpec) -> Result<()> {
        spec.validate()?;
        if let Self::Known { value } = self {
            require(
                value.is_finite() && *value >= spec.bounds.min && *value <= spec.bounds.max,
                format!("metric {} is nonfinite or outside its bounds", spec.name),
            )?;
        }
        Ok(())
    }
}

validated_struct!(MetricObservation { pub name: MetricName, pub measurement: Measurement });

impl MetricObservation {
    pub fn validate(&self) -> Result<()> {
        self.name.validate()?;
        if let Measurement::Known { value } = &self.measurement {
            require(value.is_finite(), "measurement must be finite")?;
        }
        Ok(())
    }
}

validated_struct!(Coverage { pub case_ids: Vec<String>, pub cohort_ids: Vec<String> });

impl Coverage {
    pub fn validate(&self) -> Result<()> {
        ids(&self.case_ids, "case coverage", true)?;
        ids(&self.cohort_ids, "cohort coverage", true)
    }
}
