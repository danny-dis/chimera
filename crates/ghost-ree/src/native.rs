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
#[path = "native_address.rs"]
mod address;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ValueEnum)]
#[serde(rename_all = "kebab-case")]
pub enum NativeOperation {
    Function,
    Instructions,
    SearchProcedures,
    Overview,
    Xrefs,
    ReadBytes,
}
impl NativeOperation {
    pub fn operation(self) -> &'static str {
        match self {
            Self::Function => "analyze_function",
            Self::Instructions => "read_function_instructions",
            Self::SearchProcedures => "search_procedures",
            Self::Overview => "binary_overview",
            Self::Xrefs => "xrefs",
            Self::ReadBytes => "read_bytes",
        }
    }
    pub(crate) fn command(self) -> &'static str {
        match self {
            Self::Function => "function",
            Self::Instructions => "instructions",
            Self::SearchProcedures => "search",
            Self::Overview => "inspect",
            Self::Xrefs => "xrefs",
            Self::ReadBytes => "read-bytes",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(try_from = "NativeQueryInput")]
pub struct NativeQuery {
    pub operation: NativeOperation,
    pub selector: String,
    /// Explicit byte-read length; forbidden for every other operation.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub length: Option<u32>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct NativeQueryInput {
    operation: NativeOperation,
    selector: String,
    #[serde(default, deserialize_with = "provided_length")]
    length: Option<u32>,
}

fn provided_length<'de, D: serde::Deserializer<'de>>(
    deserializer: D,
) -> Result<Option<u32>, D::Error> {
    u32::deserialize(deserializer).map(Some)
}

impl TryFrom<NativeQueryInput> for NativeQuery {
    type Error = &'static str;
    fn try_from(input: NativeQueryInput) -> std::result::Result<Self, Self::Error> {
        if input.operation != NativeOperation::ReadBytes && input.length.is_some() {
            return Err("native operation does not accept a byte length");
        }
        Ok(Self {
            operation: input.operation,
            selector: input.selector,
            length: input.length,
        })
    }
}
impl NativeQuery {
    pub fn validate(&self) -> Result<()> {
        if self.operation == NativeOperation::ReadBytes {
            ensure!(
                self.length
                    .is_some_and(|length| (1..=65536).contains(&length)),
                "native byte read requires explicit length in 1..65536"
            );
            ensure!(
                address::explicit_address(&self.selector),
                "native byte read requires an explicit hexadecimal address"
            );
        } else {
            ensure!(
                self.length.is_none(),
                "native operation does not accept a byte length"
            );
        }
        if self.operation == NativeOperation::Overview {
            ensure!(
                self.selector.is_empty(),
                "native overview does not accept a selector"
            );
            return Ok(());
        }
        ensure!(
            !self.selector.trim().is_empty()
                && self.selector.chars().count() <= 256
                && !self.selector.chars().any(char::is_control),
            "native procedure selector must be nonempty, bounded literal text"
        );
        Ok(())
    }
    pub fn parameters(&self) -> Value {
        match self.operation {
            NativeOperation::Overview => json!({}),
            NativeOperation::Xrefs => json!({"address":self.selector}),
            NativeOperation::ReadBytes => json!({"address":self.selector,"length":self.length}),
            NativeOperation::SearchProcedures => {
                json!({"pattern":self.selector,"mode":"literal","case_sensitive":false})
            }
            _ => json!({"procedure":self.selector}),
        }
    }
    pub fn arguments(&self, target: &str) -> Vec<String> {
        if self.operation == NativeOperation::ReadBytes {
            return vec![
                self.operation.command().into(),
                target.into(),
                self.selector.clone(),
                format!("--length={}", self.length.unwrap_or(0)),
                "--provider=ghidra".into(),
                "--json".into(),
            ];
        }
        if self.operation == NativeOperation::Overview {
            return vec![
                "inspect".into(),
                target.into(),
                "--provider=ghidra".into(),
                "--json".into(),
            ];
        }
        if self.operation == NativeOperation::SearchProcedures {
            return vec![
                self.operation.command().into(),
                target.into(),
                format!("--pattern={}", self.selector),
                "--kind=procedures".into(),
                "--mode=literal".into(),
                "--provider=ghidra".into(),
                "--json".into(),
            ];
        }
        vec![
            self.operation.command().into(),
            target.into(),
            format!(
                "--{}={}",
                if self.operation == NativeOperation::Xrefs {
                    "address"
                } else {
                    "procedure"
                },
                self.selector
            ),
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
