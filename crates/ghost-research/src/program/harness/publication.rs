use crate::adapters::artifact_store::FileArtifactStore;
use crate::campaign::project;
use crate::ports::ArtifactStore;
use crate::program::{bundle::Bundle, ProgramResult, MAX_BYTES};
use crate::state::StudySnapshot;
use serde_json::{json, Value};
use std::path::Path;

/// Metadata failure must not bypass native failure/cancellation publication.
pub(crate) fn annotate(root: &Path, snapshot: &StudySnapshot, value: &mut Value) {
    let metadata = || -> ProgramResult<Option<Value>> {
        let ledger = project(snapshot)?;
        let Some(policy) = &ledger.adaptive else {
            return Ok(None);
        };
        let artifacts = FileArtifactStore::open(root.join("artifacts"), MAX_BYTES)?;
        let bundle: Bundle = crate::parse_strict(
            &artifacts.read(ledger.manifest.as_ref().ok_or("missing manifest")?)?,
            MAX_BYTES,
        )?;
        super::report(root, &bundle, policy.max_proposals, value)
    }();
    match metadata {
        Ok(Some(mut metadata)) => {
            metadata["metadata_valid"] = true.into();
            value["harness"] = metadata;
        }
        Ok(None) => (),
        Err(error) => {
            if !matches!(
                value["status"].as_str(),
                Some("cancelled" | "interrupted" | "blocked_unknown_effect")
            ) {
                value["status"] = "failed".into();
            }
            value["finding"] = json!({"decision":"defer","adoption_eligible":false,"reasons":["harness_metadata_integrity_failure"]});
            value["harness"] = json!({"method":"propose_probe_compose_v1","metadata_valid":false,
                "error":error.to_string(),"experience_available":false,
                "real_model_qualified":false,"automatic_adoption":false});
        }
    }
}
