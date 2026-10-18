//! Explicit, trusted-local native analysis. Engines run; target programs do not.
use anyhow::{ensure, Result};
use clap::ValueEnum;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::path::PathBuf;

pub use crate::native_evidence::{summarize_native, NativeReport};
#[path = "native_run.rs"]
mod run;
pub use run::inspect_native;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ValueEnum)]
#[serde(rename_all = "kebab-case")]
pub enum NativeOperation {
    Function,
    Instructions,
}
impl NativeOperation {
    pub fn operation(self) -> &'static str {
        match self {
            Self::Function => "analyze_function",
            Self::Instructions => "read_function_instructions",
        }
    }
    pub(crate) fn command(self) -> &'static str {
        match self {
            Self::Function => "function",
            Self::Instructions => "instructions",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NativeQuery {
    pub operation: NativeOperation,
    pub selector: String,
}
impl NativeQuery {
    pub fn validate(&self) -> Result<()> {
        ensure!(
            !self.selector.trim().is_empty()
                && self.selector.chars().count() <= 256
                && !self.selector.chars().any(char::is_control),
            "native procedure selector must be nonempty, bounded literal text"
        );
        Ok(())
    }
    pub fn parameters(&self) -> Value {
        json!({"procedure":self.selector})
    }
    pub fn arguments(&self, target: &str) -> Vec<String> {
        vec![
            self.operation.command().into(),
            target.into(),
            format!("--procedure={}", self.selector),
            "--provider=ghidra".into(),
            "--json".into(),
        ]
    }
}

#[derive(Debug, Serialize)]
pub struct NativeEngine {
    pub ghidra: PathBuf,
    pub java_home: PathBuf,
    pub heap_mb: u32,
    pub allow_execution: bool,
    pub allow_loopback: bool,
}
impl NativeEngine {
    pub(crate) fn validate_permissions(&self) -> Result<()> {
        ensure!(
            self.allow_execution,
            "explicit native engine execution permission required"
        );
        ensure!(
            self.allow_loopback,
            "explicit native loopback IPC permission required"
        );
        ensure!(
            (128..=1024).contains(&self.heap_mb),
            "native JVM heap outside 128..1024 MiB"
        );
        Ok(())
    }
}
