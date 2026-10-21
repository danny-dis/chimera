use std::process::Command;
#[test]
fn exposes_evidence_workflows_without_api_client() {
    let output=Command::new(env!("CARGO_BIN_EXE_ghost-cli")).args(["ree","workflow","--help"]).output().unwrap();
    assert!(output.status.success(),"{}",String::from_utf8_lossy(&output.stderr));
    let text=String::from_utf8_lossy(&output.stdout);
    for name in ["trace-feature","trace-semantics","compare-versions","compare-export-shapes","view","--investigation","--query","--output"] {assert!(text.contains(name),"missing {name}: {text}");}
}
