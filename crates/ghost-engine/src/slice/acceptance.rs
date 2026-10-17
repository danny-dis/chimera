use crate::slice::{diff, shell};
use ghost_core::acceptance::{
    AcceptanceContract, CriterionEvidence, CriterionResult, CriterionStatus,
};
use ghost_core::error::{Error, Result};
use ghost_core::spec::NLSpec;
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

const CHECK_PLAN_VERSION: u32 = 1;
const OUTPUT_LIMIT: usize = 64 * 1024;

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct CheckPlan {
    schema_version: u32,
    policy_id: String,
    checks: Vec<CriterionCheck>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct CriterionCheck {
    criterion_id: String,
    criterion_text: String,
    evaluator_id: String,
    command: String,
}

#[derive(Debug, Serialize)]
struct CheckReceipt {
    criterion_id: String,
    command: String,
    exit_code: i32,
    output_ref: String,
}

#[derive(Debug, Serialize)]
struct AcceptanceReport<'a> {
    status: &'static str,
    reason: String,
    evidence: Option<&'a CriterionEvidence>,
    checks: Option<&'a [CheckReceipt]>,
    attempt: u32,
}

pub struct AcceptanceGate {
    spec_path: PathBuf,
    plan_path: PathBuf,
    spec_bytes: Vec<u8>,
    plan_bytes: Vec<u8>,
    contract: AcceptanceContract,
    checks: Vec<CriterionCheck>,
}

pub struct CheckAssessment {
    pub evidence: CriterionEvidence,
    receipts: Vec<CheckReceipt>,
    outcome: AssessmentOutcome,
}

enum AssessmentOutcome {
    Completed,
    GuardFailed(String),
    Interrupted,
}

impl CheckAssessment {
    pub(crate) fn ensure_completed(&self) -> Result<()> {
        match &self.outcome {
            AssessmentOutcome::Completed => Ok(()),
            AssessmentOutcome::GuardFailed(reason) => Err(Error::Execution(format!(
                "criterion candidate guard failed; inspection required: {reason}"
            ))),
            AssessmentOutcome::Interrupted => Err(Error::Execution(
                "criterion checker terminated abnormally; inspection required".into(),
            )),
        }
    }
}

impl AcceptanceGate {
    pub fn freeze(spec_path: &Path, spec: &NLSpec, base_commit: &str) -> Result<Self> {
        let spec_bytes = std::fs::read(spec_path)?;
        let plan_path = PathBuf::from(format!("{}.checks.json", spec_path.display()));
        let plan_bytes = std::fs::read(&plan_path).map_err(|error| {
            Error::Validation(format!(
                "required criterion check plan {} is unavailable: {error}",
                plan_path.display()
            ))
        })?;
        let plan: CheckPlan = serde_json::from_slice(&plan_bytes).map_err(|error| {
            Error::Validation(format!(
                "criterion check plan {} is invalid: {error}",
                plan_path.display()
            ))
        })?;
        validate_plan(&plan, spec)?;
        let contract = AcceptanceContract::new(spec, base_commit, &plan.policy_id)
            .map_err(|error| Error::Validation(error.to_string()))?;
        Ok(Self {
            spec_path: spec_path.to_path_buf(),
            plan_path,
            spec_bytes,
            plan_bytes,
            contract,
            checks: plan.checks,
        })
    }

    pub fn persist_contract(&self, run_log_path: &Path) -> Result<()> {
        std::fs::write(
            run_log_path.with_extension("contract.json"),
            serde_json::to_vec_pretty(&self.contract)?,
        )?;
        Ok(())
    }

    pub fn ensure_unchanged(&self) -> Result<()> {
        ensure_same_bytes(&self.spec_path, &self.spec_bytes, "original specification")?;
        ensure_same_bytes(&self.plan_path, &self.plan_bytes, "criterion check plan")
    }

    pub async fn assess(
        &self,
        workspace: &Path,
        candidate_tree: &str,
        run_log_path: &Path,
        attempt: u32,
    ) -> Result<CheckAssessment> {
        self.assess_with_completion(workspace, candidate_tree, run_log_path, attempt, false)
            .await
    }

    pub(crate) async fn assess_with_completion(
        &self,
        workspace: &Path,
        candidate_tree: &str,
        run_log_path: &Path,
        attempt: u32,
        require_completion: bool,
    ) -> Result<CheckAssessment> {
        self.ensure_unchanged()?;
        let mut results = Vec::with_capacity(self.checks.len());
        let mut receipts = Vec::with_capacity(self.checks.len());
        let mut outcome = AssessmentOutcome::Completed;
        for (index, check) in self.checks.iter().enumerate() {
            if let Err(error) = self.ensure_candidate_tree(workspace, candidate_tree).await {
                outcome = AssessmentOutcome::GuardFailed(error.to_string());
                self.record_terminal_check_failure(
                    &mut results,
                    &mut receipts,
                    run_log_path,
                    attempt,
                    index,
                    format!("candidate tree was not stable before this criterion: {error}"),
                )?;
                self.record_unverified_remainder(
                    &mut results,
                    &mut receipts,
                    run_log_path,
                    attempt,
                    index + 1,
                    "not executed because an earlier criterion changed the candidate tree",
                )?;
                break;
            }
            let output = shell::shell(workspace, &check.command).await?;
            let exit_code = output.status.code().unwrap_or(-1);
            let tree_check = self.ensure_candidate_tree(workspace, candidate_tree).await;
            let mut output_text = bounded_output(&output.stdout, &output.stderr);
            let interrupted =
                require_completion && shell::normal_exit_code(&output.status).is_none();
            if let Err(error) = &tree_check {
                outcome = AssessmentOutcome::GuardFailed(error.to_string());
                output_text.push_str(&format!(
                    "\n[factory tree guard failed after this criterion: {error}]\n"
                ));
            } else if interrupted {
                outcome = AssessmentOutcome::Interrupted;
                output_text.push_str("\n[factory checker terminated abnormally]\n");
            }
            let output_ref = write_check_output(run_log_path, attempt, check, &output_text)?;
            let status = if output.status.success() && tree_check.is_ok() {
                CriterionStatus::Passed
            } else {
                CriterionStatus::Failed
            };
            results.push(
                CriterionResult::new(
                    check.criterion_id.clone(),
                    status,
                    check.evaluator_id.clone(),
                    vec![output_ref.clone()],
                )
                .map_err(|error| Error::Validation(error.to_string()))?,
            );
            receipts.push(CheckReceipt {
                criterion_id: check.criterion_id.clone(),
                command: check.command.clone(),
                exit_code,
                output_ref,
            });
            self.ensure_unchanged()?;
            if tree_check.is_err() || interrupted {
                self.record_unverified_remainder(
                    &mut results,
                    &mut receipts,
                    run_log_path,
                    attempt,
                    index + 1,
                    "not executed because earlier criterion verification could not complete safely",
                )?;
                break;
            }
        }
        Ok(CheckAssessment {
            evidence: CriterionEvidence::new(&self.contract, candidate_tree, results)
                .map_err(|error| Error::Validation(error.to_string()))?,
            receipts,
            outcome,
        })
    }

    pub fn all_criteria_pass(&self, evidence: &CriterionEvidence, candidate_tree: &str) -> bool {
        self.contract
            .validate_evidence(evidence, candidate_tree)
            .is_ok()
    }

    pub fn write_report(
        &self,
        run_log_path: &Path,
        attempt: u32,
        assessment: &CheckAssessment,
        passed: bool,
        reason: impl Into<String>,
    ) -> Result<()> {
        let report = AcceptanceReport {
            status: if passed { "passed" } else { "failed" },
            reason: reason.into(),
            evidence: Some(&assessment.evidence),
            checks: Some(&assessment.receipts),
            attempt,
        };
        let encoded = serde_json::to_vec_pretty(&report)?;
        std::fs::write(
            run_log_path.with_extension(format!("attempt-{attempt}.acceptance.json")),
            encoded,
        )?;
        Ok(())
    }

    pub fn write_final_report(
        &self,
        run_log_path: &Path,
        attempt: u32,
        assessment: Option<&CheckAssessment>,
        passed: bool,
        reason: impl Into<String>,
    ) -> Result<()> {
        let report = AcceptanceReport {
            status: if passed { "passed" } else { "failed" },
            reason: reason.into(),
            evidence: assessment.map(|value| &value.evidence),
            checks: assessment.map(|value| value.receipts.as_slice()),
            attempt,
        };
        std::fs::write(
            run_log_path.with_extension("acceptance.json"),
            serde_json::to_vec_pretty(&report)?,
        )?;
        Ok(())
    }

    pub fn output_refs_exist(&self, assessment: &CheckAssessment) -> bool {
        assessment
            .receipts
            .iter()
            .all(|receipt| Path::new(&receipt.output_ref).is_file())
    }

    pub fn checklist_markdown(&self, assessment: &CheckAssessment, run_log_path: &Path) -> String {
        let mut markdown = format!(
            "## Criterion acceptance\n\n- Controller checklist: `{}`\n\n",
            run_log_path.with_extension("acceptance.json").display()
        );
        for result in assessment.evidence.results() {
            let status = match result.status() {
                CriterionStatus::Passed => "passed",
                CriterionStatus::Failed => "failed",
                CriterionStatus::Unverified => "unverified",
            };
            markdown.push_str(&format!(
                "- {}: {} (controller output: `{}`)\n",
                result.criterion_id(),
                status,
                result.evidence_refs().join(", ")
            ));
        }
        markdown
    }

    pub fn repair_feedback(&self, assessment: &CheckAssessment, run_log_path: &Path) -> String {
        let checklist = self.checklist_markdown(assessment, run_log_path);
        let failed = assessment
            .evidence
            .results()
            .iter()
            .filter(|result| *result.status() != CriterionStatus::Passed)
            .map(|result| result.criterion_id())
            .collect::<Vec<_>>();
        if failed.is_empty() {
            checklist
        } else {
            format!(
                "{checklist}\nRepair these non-passing trusted-local criteria without changing the frozen spec or check plan: {}\n",
                failed.join(", ")
            )
        }
    }

    async fn ensure_candidate_tree(&self, workspace: &Path, candidate_tree: &str) -> Result<()> {
        let head = git_value(workspace, &["rev-parse", "HEAD"]).await?;
        if head != self.contract.base_commit() {
            return Err(Error::Repository(
                "criterion verification changed HEAD away from the frozen base commit".into(),
            ));
        }
        diff::capture(workspace).await?;
        let tree = git_value(workspace, &["write-tree"]).await?;
        if tree != candidate_tree {
            return Err(Error::Execution(
                "criterion verification changed the staged candidate tree".into(),
            ));
        }
        Ok(())
    }

    fn record_terminal_check_failure(
        &self,
        results: &mut Vec<CriterionResult>,
        receipts: &mut Vec<CheckReceipt>,
        run_log_path: &Path,
        attempt: u32,
        index: usize,
        message: String,
    ) -> Result<()> {
        let check = &self.checks[index];
        let output_ref = write_check_output(run_log_path, attempt, check, &message)?;
        results.push(
            CriterionResult::new(
                check.criterion_id.clone(),
                CriterionStatus::Failed,
                "factory-git-tree",
                vec![output_ref.clone()],
            )
            .map_err(|error| Error::Validation(error.to_string()))?,
        );
        receipts.push(CheckReceipt {
            criterion_id: check.criterion_id.clone(),
            command: check.command.clone(),
            exit_code: -1,
            output_ref,
        });
        Ok(())
    }

    fn record_unverified_remainder(
        &self,
        results: &mut Vec<CriterionResult>,
        receipts: &mut Vec<CheckReceipt>,
        run_log_path: &Path,
        attempt: u32,
        start: usize,
        message: &str,
    ) -> Result<()> {
        for check in &self.checks[start..] {
            let output_ref = write_check_output(run_log_path, attempt, check, message)?;
            results.push(
                CriterionResult::new(
                    check.criterion_id.clone(),
                    CriterionStatus::Unverified,
                    "factory-git-tree",
                    vec![output_ref.clone()],
                )
                .map_err(|error| Error::Validation(error.to_string()))?,
            );
            receipts.push(CheckReceipt {
                criterion_id: check.criterion_id.clone(),
                command: check.command.clone(),
                exit_code: -1,
                output_ref,
            });
        }
        Ok(())
    }
}

fn validate_plan(plan: &CheckPlan, spec: &NLSpec) -> Result<()> {
    if plan.schema_version != CHECK_PLAN_VERSION {
        return Err(Error::Validation(format!(
            "criterion check plan schema_version must be {CHECK_PLAN_VERSION}"
        )));
    }
    nonblank(&plan.policy_id, "policy_id")?;
    if plan.checks.len() != spec.acceptance_criteria.len() {
        return Err(Error::Validation(
            "criterion check plan must contain exactly one check for every acceptance criterion"
                .into(),
        ));
    }
    for (index, (check, criterion_text)) in plan
        .checks
        .iter()
        .zip(spec.acceptance_criteria.iter())
        .enumerate()
    {
        let expected_id = format!("criterion-{}", index + 1);
        if check.criterion_id != expected_id {
            return Err(Error::Validation(format!(
                "criterion check plan expected {expected_id}, found {}",
                check.criterion_id
            )));
        }
        if check.criterion_text != *criterion_text {
            return Err(Error::Validation(format!(
                "criterion check plan text for {expected_id} does not match the original specification"
            )));
        }
        nonblank(&check.criterion_id, "criterion_id")?;
        nonblank(&check.criterion_text, "criterion_text")?;
        nonblank(&check.evaluator_id, "evaluator_id")?;
        nonblank(&check.command, "command")?;
    }
    Ok(())
}

fn nonblank(value: &str, field: &str) -> Result<()> {
    if value.trim().is_empty() {
        return Err(Error::Validation(format!(
            "criterion check plan {field} must not be blank"
        )));
    }
    Ok(())
}

fn ensure_same_bytes(path: &Path, frozen: &[u8], name: &str) -> Result<()> {
    let current = std::fs::read(path)?;
    if current != frozen {
        return Err(Error::Execution(format!(
            "{name} changed after it was frozen: {}",
            path.display()
        )));
    }
    Ok(())
}

async fn git_value(workspace: &Path, args: &[&str]) -> Result<String> {
    let output = shell::git(workspace, args).await?;
    if !output.status.success() {
        return Err(Error::Repository(format!(
            "git {:?} failed: {}",
            args,
            String::from_utf8_lossy(&output.stderr)
        )));
    }
    Ok(String::from_utf8_lossy(&output.stdout).trim().to_owned())
}

fn write_check_output(
    run_log_path: &Path,
    attempt: u32,
    check: &CriterionCheck,
    output: &str,
) -> Result<String> {
    let output_path = run_log_path.with_extension(format!(
        "attempt-{attempt}.{}.output.txt",
        check.criterion_id
    ));
    std::fs::write(&output_path, output)?;
    Ok(output_path.canonicalize()?.to_string_lossy().to_string())
}

fn bounded_output(stdout: &[u8], stderr: &[u8]) -> String {
    format!(
        "[stdout]\n{}\n[stderr]\n{}",
        bounded_stream(stdout),
        bounded_stream(stderr)
    )
}

fn bounded_stream(bytes: &[u8]) -> String {
    let text = String::from_utf8_lossy(bytes);
    let count = text.chars().count();
    if count <= OUTPUT_LIMIT {
        return text.into_owned();
    }
    format!(
        "[truncated by factory: retained final {OUTPUT_LIMIT} of {count} characters]\n{}",
        text.chars().skip(count - OUTPUT_LIMIT).collect::<String>()
    )
}
