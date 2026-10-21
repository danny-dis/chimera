//! Synthetic scope checks: call admission only, never spawn an executable.
use super::*;

#[test]
fn native_hardlink_target_cannot_alias_a_configured_tool() {
    let directory = tempfile::tempdir().unwrap();
    let root = directory.path();
    let node = root.join("synthetic-node.exe");
    let target = root.join("linked-target.dll");
    let mut bytes = vec![0_u8; 512];
    bytes[..2].copy_from_slice(b"MZ");
    bytes[60..64].copy_from_slice(&128_u32.to_le_bytes());
    bytes[128..132].copy_from_slice(b"PE\0\0");
    bytes[132..134].copy_from_slice(&0x8664_u16.to_le_bytes());
    bytes[148..150].copy_from_slice(&240_u16.to_le_bytes());
    bytes[150..152].copy_from_slice(&0x2002_u16.to_le_bytes());
    bytes[152..154].copy_from_slice(&0x20b_u16.to_le_bytes());
    bytes[260..264].copy_from_slice(&16_u32.to_le_bytes());
    fs::write(&node, bytes).unwrap();
    fs::hard_link(&node, &target).unwrap();
    let dispatcher = root.join("rea.cjs");
    fs::write(&dispatcher, b"not executed").unwrap();
    let ghidra = root.join("ghidra");
    // Admission reads these real prerequisites; this test never launches Java or
    // writes placeholder executables into a synthetic JDK installation.
    let java = PathBuf::from(
        std::env::var_os("GHOST_REE_TEST_JAVA_HOME").expect("explicit read-only test JDK required"),
    );
    assert!(java.is_absolute() && java.is_dir());
    for (base, name, data) in [
        (
            &ghidra,
            "Ghidra/application.properties",
            b"application.version=12.1.4\n".as_slice(),
        ),
        (
            &ghidra,
            "support/LaunchSupport.jar",
            b"synthetic".as_slice(),
        ),
        (
            &ghidra,
            "Ghidra/Framework/Utility/lib/Utility.jar",
            b"synthetic".as_slice(),
        ),
    ] {
        let path = base.join(name);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, data).unwrap();
    }
    let config = Config {
        node,
        dispatcher,
        expected_version: "6.4.0".into(),
        deadline_ms: 10000,
        stdout_bytes: 8388608,
        stderr_bytes: 1048576,
        heap_mb: 256,
        max_files: 4096,
        max_input_bytes: 67108864,
    };
    let request = Request {
        allowed_root: root.into(),
        target,
        output: root.join("must-not-exist"),
        trusted_local: true,
    };
    let query = NativeQuery {
        operation: crate::native::NativeOperation::Function,
        selector: "f".into(),
        length: None,
    };
    let engine = NativeEngine {
        ghidra,
        java_home: java,
        heap_mb: 512,
        allow_execution: true,
        allow_loopback: true,
    };
    let error = admit(&config, &request, &query, &engine)
        .err()
        .expect("admitted target/tool hardlink alias");
    assert!(error.to_string().contains("file identity"), "{error:#}");
    assert!(!request.output.exists());
}
