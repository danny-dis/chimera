//! Synthetic Node transport failure guards; never qualifies a real analysis engine.
use ghost_ree::native::{inspect_native, NativeEngine, NativeOperation, NativeQuery};
use ghost_ree::{Config, Request};
use std::{fs, path::PathBuf};

struct Fixture {
    _directory: tempfile::TempDir,
    config: Config,
    request: Request,
    engine: NativeEngine,
}
impl Fixture {
    fn new(action: &str) -> Self {
        let directory = tempfile::tempdir().unwrap();
        let root = directory.path();
        let target = root.join("synthetic.dll");
        let mut bytes = vec![0_u8; 512];
        bytes[..2].copy_from_slice(b"MZ");
        bytes[60..64].copy_from_slice(&128_u32.to_le_bytes());
        bytes[128..132].copy_from_slice(b"PE\0\0");
        bytes[132..134].copy_from_slice(&0x8664_u16.to_le_bytes());
        bytes[148..150].copy_from_slice(&240_u16.to_le_bytes());
        bytes[150..152].copy_from_slice(&0x2002_u16.to_le_bytes());
        bytes[152..154].copy_from_slice(&0x20b_u16.to_le_bytes());
        bytes[260..264].copy_from_slice(&16_u32.to_le_bytes());
        fs::write(&target, bytes).unwrap();
        let dispatcher = root.join("synthetic-provider.cjs");
        fs::write(
            &dispatcher,
            format!("if(process.argv[2]==='--version'){{console.log('6.4.0')}}else{{{action}}}"),
        )
        .unwrap();
        let ghidra = root.join("ghidra");
        // The transport double never launches Java. Use a separately supplied,
        // read-only real JDK for unchanged production admission; never manufacture
        // executable-looking Java placeholders in the disposable target tree.
        let java = PathBuf::from(
            std::env::var_os("GHOST_REE_TEST_JAVA_HOME")
                .expect("explicit read-only test JDK required"),
        );
        assert!(java.is_absolute() && java.is_dir());
        for (base, name, bytes) in [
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
            let file = base.join(name);
            fs::create_dir_all(file.parent().unwrap()).unwrap();
            fs::write(file, bytes).unwrap();
        }
        let node = PathBuf::from(
            std::env::var_os("GHOST_REE_TEST_NODE").expect("explicit test Node required"),
        );
        assert!(node.is_absolute() && node.is_file());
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
            output: root.join("record"),
            trusted_local: true,
        };
        let engine = NativeEngine {
            ghidra,
            java_home: java,
            heap_mb: 512,
            allow_execution: true,
            allow_loopback: true,
        };
        Self {
            _directory: directory,
            config,
            request,
            engine,
        }
    }
    async fn fail(&self) -> anyhow::Error {
        inspect_native(
            &self.config,
            &self.request,
            &NativeQuery {
                operation: NativeOperation::Function,
                selector: "synthetic_entry".into(),
                length: None,
            },
            &self.engine,
        )
        .await
        .unwrap_err()
    }
    fn manifest(&self) -> serde_json::Value {
        serde_json::from_slice(&fs::read(self.request.output.join("manifest.json")).unwrap())
            .unwrap()
    }
}

#[tokio::test]
async fn native_nonzero_transport_retains_both_streams_without_report() {
    let f = Fixture::new(
        "console.log('provider failed');console.error('retained failure');process.exitCode=7;",
    );
    let error = f.fail().await;
    assert!(error.to_string().contains("provider failed"), "{error:#}");
    assert_eq!(f.manifest()["state"], "failed");
    assert!(!f.request.output.join("report.json").exists());
    assert!(fs::read_to_string(f.request.output.join("analysis.stderr"))
        .unwrap()
        .contains("retained failure"));
    let capture: serde_json::Value =
        serde_json::from_slice(&fs::read(f.request.output.join("analysis.json")).unwrap()).unwrap();
    assert_eq!(capture["exit_code"], 7);
}

#[tokio::test]
async fn native_overflow_preserves_failed_capture_not_complete_evidence() {
    let mut f = Fixture::new("process.stdout.write('x'.repeat(4096));");
    f.config.stdout_bytes = 512;
    f.fail().await;
    assert_eq!(f.manifest()["state"], "failed");
    assert!(f.request.output.join("analysis.stdout.partial").exists());
    assert!(!f.request.output.join("analysis.stdout").exists());
    assert!(!f.request.output.join("report.json").exists());
}

#[tokio::test]
async fn native_deadline_preserves_failed_partial_streams() {
    let f =
        Fixture::new("process.stdout.write('partial before deadline');setTimeout(()=>{},60000);");
    f.fail().await;
    assert_eq!(f.manifest()["state"], "failed");
    let bytes = fs::read(f.request.output.join("analysis.stdout.partial")).unwrap();
    assert!(!f.request.output.join("analysis.stdout").exists());
    assert!(String::from_utf8_lossy(&bytes).contains("partial before deadline"));
    assert!(!f.request.output.join("report.json").exists());
}

#[tokio::test]
async fn native_preflight_rejects_nonpe_managed_architecture_and_untrusted_inputs() {
    for case in [
        "nonpe",
        "managed",
        "architecture",
        "untrusted",
        "missing-engine",
    ] {
        let mut f = Fixture::new("throw new Error('must not dispatch')");
        let mut bytes = fs::read(&f.request.target).unwrap();
        match case {
            "nonpe" => bytes[..2].copy_from_slice(b"no"),
            "managed" => bytes[376] = 1,
            "architecture" => bytes[132..134].copy_from_slice(&0xaa64_u16.to_le_bytes()),
            "untrusted" => f.request.trusted_local = false,
            "missing-engine" => f.engine.ghidra = f.engine.ghidra.join("absent"),
            _ => unreachable!(),
        }
        fs::write(&f.request.target, bytes).unwrap();
        f.fail().await;
        assert!(!f.request.output.exists(), "created output for {case}");
    }
}

#[tokio::test]
async fn native_output_collision_preserves_existing_evidence() {
    let f = Fixture::new("throw new Error('must not dispatch')");
    fs::create_dir(&f.request.output).unwrap();
    fs::write(f.request.output.join("preserved"), b"existing evidence").unwrap();
    f.fail().await;
    assert_eq!(
        fs::read(f.request.output.join("preserved")).unwrap(),
        b"existing evidence"
    );
    assert_eq!(fs::read_dir(&f.request.output).unwrap().count(), 1);
}
