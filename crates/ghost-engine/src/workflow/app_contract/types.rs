use serde::{Deserialize, Serialize};

#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Contract {
    pub schema_version: u32,
    pub profile: String,
    pub original_request_sha256: String,
    pub title: String,
    pub goal: String,
    pub requirements: Vec<Requirement>,
    pub assumptions: Vec<String>,
    pub non_goals: Vec<String>,
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Requirement {
    pub id: String,
    pub text: String,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Proposal {
    pub schema_version: u32,
    pub tasks: Vec<Task>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Task {
    pub id: String,
    pub goal: String,
    pub depends_on: Vec<String>,
    pub requirement_ids: Vec<String>,
    pub owns: Vec<String>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Bindings {
    pub schema_version: u32,
    pub contract_sha256: String,
    pub proposal_sha256: String,
    pub policy_id: String,
    pub requirements: Vec<RequirementBinding>,
    pub tasks: Vec<TaskBinding>,
    pub final_command: String,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct RequirementBinding {
    pub requirement_id: String,
    pub evaluator_id: String,
    pub command: String,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct TaskBinding {
    pub task_id: String,
    pub test_command: String,
}
