use super::{NativeEngine, NativeQuery};
use crate::artifact::checked_path;
use crate::scope::{inventory, output_path, validate_config, InputFile};
use crate::{Config, Request};
#[path = "native_identity.rs"]
mod identity;
#[cfg(test)]
#[path = "native_admission_tests.rs"]
mod tests;
use anyhow::{ensure, Context, Result};
use std::{
    collections::BTreeMap,
    fs,
    io::{Read, Seek, SeekFrom},
    path::{Path, PathBuf},
};

pub(super) struct Admission {
    pub target: PathBuf,
    pub output: PathBuf,
    pub ghidra: PathBuf,
    pub java: PathBuf,
    pub identities: BTreeMap<PathBuf, String>,
    pub inputs: Vec<InputFile>,
}

pub(super) fn admit(
    config: &Config,
    request: &Request,
    query: &NativeQuery,
    engine: &NativeEngine,
) -> Result<Admission> {
    engine.validate_permissions()?;
    ensure!(
        request.trusted_local,
        "explicit trusted-local native authorization required"
    );
    query.validate()?;
    validate_config(config)?;
    let root = checked_path(&request.allowed_root)?;
    let target = checked_path(&request.target)?;
    ensure!(
        root.is_dir() && target.is_file() && target.starts_with(&root),
        "native target must be a file beneath allowed root"
    );
    let inputs = inventory(&target, config)?;
    native_pe(&target)?;
    let target_identity = identity::file_identity(&target)?;
    let ghidra = checked_path(&engine.ghidra)?;
    let java = checked_path(&engine.java_home)?;
    ensure!(
        ghidra.is_dir() && java.is_dir(),
        "native engine roots must be ordinary directories"
    );
    ensure!(
        !target.starts_with(&ghidra) && !target.starts_with(&java),
        "target overlaps native engine installation"
    );
    let properties = ghidra.join("Ghidra/application.properties");
    let mut bytes = Vec::new();
    fs::File::open(checked_path(&properties)?)?
        .take(131073)
        .read_to_end(&mut bytes)?;
    ensure!(bytes.len() <= 131072, "Ghidra properties exceed budget");
    ensure!(
        std::str::from_utf8(&bytes)?
            .lines()
            .any(|line| line.trim() == "application.version=12.1.4"),
        "only explicit Ghidra 12.1.4 is admitted"
    );
    let files = vec![
        config.node.clone(),
        config.dispatcher.clone(),
        properties,
        ghidra.join("support/LaunchSupport.jar"),
        ghidra.join("Ghidra/Framework/Utility/lib/Utility.jar"),
        java.join("bin/java.exe"),
        java.join("bin/javac.exe"),
        java.join("release"),
    ];
    let mut identities = BTreeMap::new();
    for file in files {
        let file = checked_path(&file)?;
        ensure!(
            file.is_file() && file != target,
            "native tool identity must be a separate file"
        );
        ensure!(
            identity::file_identity(&file)? != target_identity,
            "native target and tool share the same file identity"
        );
        identities.insert(
            file.clone(),
            crate::workflows::file_hash(&file, 128 * 1024 * 1024)?,
        );
    }
    let parent = checked_path(
        request
            .output
            .parent()
            .context("native output parent missing")?,
    )?;
    let output = output_path(
        &parent.join(
            request
                .output
                .file_name()
                .context("native output name missing")?,
        ),
        &target,
    )?;
    ensure!(
        !output.starts_with(&ghidra) && !output.starts_with(&java),
        "output overlaps native tools"
    );
    Ok(Admission {
        target,
        output,
        ghidra,
        java,
        identities,
        inputs,
    })
}

pub(super) fn native_pe(path: &Path) -> Result<()> {
    let mut file = fs::File::open(path)?;
    let mut dos = [0_u8; 64];
    file.read_exact(&mut dos)
        .context("native input lacks DOS header")?;
    ensure!(&dos[..2] == b"MZ", "native profile requires PE image");
    let offset = u32::from_le_bytes(dos[60..64].try_into()?) as u64;
    file.seek(SeekFrom::Start(offset))?;
    let mut header = [0_u8; 24];
    file.read_exact(&mut header)?;
    ensure!(&header[..4] == b"PE\0\0", "native input lacks PE signature");
    let machine = u16::from_le_bytes(header[4..6].try_into()?);
    let size = u16::from_le_bytes(header[20..22].try_into()?) as usize;
    let flags = u16::from_le_bytes(header[22..24].try_into()?);
    ensure!(
        matches!(machine, 0x14c | 0x8664) && flags & 2 != 0,
        "native profile requires executable x86/x64 PE"
    );
    ensure!(
        (96..=4096).contains(&size),
        "unsupported PE optional header size"
    );
    let mut optional = vec![0; size];
    file.read_exact(&mut optional)?;
    let magic = u16::from_le_bytes(optional[..2].try_into()?);
    let directories = match (machine, magic) {
        (0x14c, 0x10b) => 96,
        (0x8664, 0x20b) => 112,
        _ => anyhow::bail!("PE architecture/header mismatch"),
    };
    ensure!(size >= directories, "short PE optional header");
    let count = u32::from_le_bytes(optional[directories - 4..directories].try_into()?);
    if count > 14 {
        let start = directories + 14 * 8;
        ensure!(size >= start + 8, "short PE CLR directory");
        ensure!(
            optional[start..start + 8].iter().all(|byte| *byte == 0),
            "managed PE requires the separate managed profile"
        );
    }
    Ok(())
}
