//! Versioned, replayable study state. This module does not execute trials or authorize adoption.

mod reducer;

use serde::{Deserialize, Serialize};

use crate::contracts::{Digest, Phase, StudyPlan, TrialReceipt};
use crate::evidence::TrialArtifacts;
use crate::{ResearchError, Result};

pub const MAX_EVENTS: usize = 4096;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum StudyStatus {
    Created,
    Running,
    Cancelled,
    Deferred,
    Completed,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub enum StudyEvent {
    Campaign {
        event: crate::campaign::CampaignEvent,
    },
    Begin,
    Prepare {
        attempt_id: String,
        candidate_id: String,
        candidate_digest: Digest,
        phase: Phase,
    },
    Launched {
        attempt_id: String,
    },
    Recorded {
        receipt: TrialReceipt,
    },
    RecordedWithArtifacts {
        receipt: TrialReceipt,
        artifacts: TrialArtifacts,
    },
    Interrupted {
        attempt_id: String,
    },
    Cancel,
    Finish,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct StudySnapshot {
    schema_version: u32,
    plan: StudyPlan,
    events: Vec<StudyEvent>,
}

impl<'de> Deserialize<'de> for StudySnapshot {
    fn deserialize<D: serde::Deserializer<'de>>(
        deserializer: D,
    ) -> std::result::Result<Self, D::Error> {
        #[derive(Deserialize)]
        #[serde(deny_unknown_fields)]
        struct Wire {
            schema_version: u32,
            plan: StudyPlan,
            events: Vec<StudyEvent>,
        }
        let wire = Wire::deserialize(deserializer)?;
        let snapshot = Self {
            schema_version: wire.schema_version,
            plan: wire.plan,
            events: wire.events,
        };
        snapshot.validate().map_err(serde::de::Error::custom)?;
        Ok(snapshot)
    }
}

impl StudySnapshot {
    pub fn new(plan: StudyPlan) -> Result<Self> {
        plan.validate()?;
        Ok(Self {
            schema_version: 1,
            plan,
            events: Vec::new(),
        })
    }

    pub fn plan(&self) -> &StudyPlan {
        &self.plan
    }

    pub fn revision(&self) -> u64 {
        self.events.len() as u64
    }

    pub fn events(&self) -> &[StudyEvent] {
        &self.events
    }

    pub fn status(&self) -> StudyStatus {
        self.replay()
            .expect("snapshot constructors validate replay")
            .status
    }

    pub fn validate(&self) -> Result<()> {
        self.replay().map(|_| ())
    }

    pub fn apply(&self, event: StudyEvent) -> Result<Self> {
        let mut projection = self.replay()?;
        admit_event(self.events.len(), &event)?;
        projection.apply(&self.plan, &event)?;
        let mut next = self.clone();
        next.events.push(event);
        Ok(next)
    }

    fn replay(&self) -> Result<reducer::Projection> {
        if self.schema_version != 1 {
            return Err(ResearchError::UnsupportedVersion(self.schema_version));
        }
        self.plan.validate()?;
        if self.events.len() > MAX_EVENTS {
            return Err(ResearchError::Validation(
                "study event limit exceeded".into(),
            ));
        }
        let mut projection = reducer::Projection::new();
        for (index, event) in self.events.iter().enumerate() {
            admit_event(index, event)?;
            projection.apply(&self.plan, event)?;
        }
        Ok(projection)
    }
}

fn admit_event(current_len: usize, event: &StudyEvent) -> Result<()> {
    if current_len >= MAX_EVENTS
        || (current_len == MAX_EVENTS - 1
            && !matches!(event, StudyEvent::Cancel | StudyEvent::Finish))
    {
        return Err(ResearchError::Validation(
            "study event limit reserves the final slot for termination".into(),
        ));
    }
    Ok(())
}
