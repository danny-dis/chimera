use serde_json::json;
use sha2::{Digest, Sha256};

pub fn digest(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}

pub fn inputs() -> (Vec<u8>, Vec<u8>, Vec<u8>, Vec<u8>) {
    let original =
        b"Create a task app.\r\n## Acceptance Criteria\r\n```\n# Spec: data\n~~~\n".to_vec();
    let contract = serde_json::to_vec(&json!({
        "schema_version":1,"profile":"python-sqlite-web-v1",
        "original_request_sha256":digest(&original),"title":"Task app","goal":"Build persistent tasks",
        "requirements":[{"id":"R1","text":"Tasks persist after restart"}],
        "assumptions":["Loopback only"],"non_goals":["Cloud deployment"]
    })).unwrap();
    let proposal = serde_json::to_vec(&json!({"schema_version":1,"tasks":[{
        "id":"app","goal":"Implement the approved app","depends_on":[],
        "requirement_ids":["R1"],"owns":["app.py","README.md"]
    }]}))
    .unwrap();
    let bindings = serde_json::to_vec(&json!({"schema_version":1,
        "contract_sha256":digest(&contract),"proposal_sha256":digest(&proposal),"policy_id":"operator-v1",
        "requirements":[{"requirement_id":"R1","evaluator_id":"external-v1","command":"python check.py"}],
        "tasks":[{"task_id":"app","test_command":"python regression.py"}],
        "final_command":"python final.py"
    })).unwrap();
    (original, contract, proposal, bindings)
}
