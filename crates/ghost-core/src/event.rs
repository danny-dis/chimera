// event.rs - Event model

use crate::ids::{EventId, JobId};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

/// The type of event
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Hash)]
#[serde(rename_all = "snake_case")]
pub enum EventType {
    // Job lifecycle
    JobCreated,
    JobStarted,
    JobCompleted,
    JobFailed,
    JobCancelled,

    // Task lifecycle
    TaskCreated,
    TaskStarted,
    TaskCompleted,
    TaskFailed,

    // Artifact lifecycle
    ArtifactCreated,

    // Command execution
    CommandStarted,
    CommandCompleted,
    CommandFailed,

    // Test execution
    TestStarted,
    TestCompleted,
    TestFailed,

    // Repository events
    RepositoryCloned,
    RepositoryAnalyzed,

    // System events
    SystemStartup,
    SystemShutdown,
    SystemError,
}

impl std::fmt::Display for EventType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            EventType::JobCreated => write!(f, "job.created"),
            EventType::JobStarted => write!(f, "job.started"),
            EventType::JobCompleted => write!(f, "job.completed"),
            EventType::JobFailed => write!(f, "job.failed"),
            EventType::JobCancelled => write!(f, "job.cancelled"),
            EventType::TaskCreated => write!(f, "task.created"),
            EventType::TaskStarted => write!(f, "task.started"),
            EventType::TaskCompleted => write!(f, "task.completed"),
            EventType::TaskFailed => write!(f, "task.failed"),
            EventType::ArtifactCreated => write!(f, "artifact.created"),
            EventType::CommandStarted => write!(f, "command.started"),
            EventType::CommandCompleted => write!(f, "command.completed"),
            EventType::CommandFailed => write!(f, "command.failed"),
            EventType::TestStarted => write!(f, "test.started"),
            EventType::TestCompleted => write!(f, "test.completed"),
            EventType::TestFailed => write!(f, "test.failed"),
            EventType::RepositoryCloned => write!(f, "repository.cloned"),
            EventType::RepositoryAnalyzed => write!(f, "repository.analyzed"),
            EventType::SystemStartup => write!(f, "system.startup"),
            EventType::SystemShutdown => write!(f, "system.shutdown"),
            EventType::SystemError => write!(f, "system.error"),
        }
    }
}

/// An event emitted by the system
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Event {
    /// Unique event ID
    pub id: EventId,
    /// When the event occurred
    pub timestamp: DateTime<Utc>,
    /// The type of event
    pub event_type: EventType,
    /// The job this event relates to (if any)
    pub job_id: Option<JobId>,
    /// Event-specific payload
    pub payload: serde_json::Value,
}

impl Event {
    /// Create a new event
    pub fn new(event_type: EventType, job_id: Option<JobId>, payload: serde_json::Value) -> Self {
        Self {
            id: EventId::new(),
            timestamp: Utc::now(),
            event_type,
            job_id,
            payload,
        }
    }

    /// Create a system-level event (no job)
    pub fn system(event_type: EventType) -> Self {
        Self::new(event_type, None, serde_json::json!({}))
    }

    /// Create a job-level event
    pub fn for_job(event_type: EventType, job_id: JobId) -> Self {
        Self::new(event_type, Some(job_id), serde_json::json!({}))
    }

    /// Create a job-level event with payload
    pub fn for_job_with_payload(
        event_type: EventType,
        job_id: JobId,
        payload: serde_json::Value,
    ) -> Self {
        Self::new(event_type, Some(job_id), payload)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn event_new_has_correct_fields() {
        let job_id = JobId::new();
        let event = Event::for_job(EventType::JobCreated, job_id);
        assert_eq!(event.event_type, EventType::JobCreated);
        assert_eq!(event.job_id, Some(job_id));
        assert!(!event.timestamp.timestamp() == 0);
    }

    #[test]
    fn event_system_has_no_job() {
        let event = Event::system(EventType::SystemStartup);
        assert_eq!(event.job_id, None);
    }

    #[test]
    fn event_with_payload() {
        let job_id = JobId::new();
        let payload = serde_json::json!({"message": "hello"});
        let event = Event::for_job_with_payload(EventType::JobCompleted, job_id, payload.clone());
        assert_eq!(event.payload, payload);
    }
}
