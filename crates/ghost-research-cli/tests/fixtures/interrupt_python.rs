//! Instrumented interpreter fixture, not a qualified production Python runtime.
//! Unchanged registered scripts run through the actual Python executable except
//! at the selected stage, where owned descendants wait for interruption proof.
use std::{env, fs, process::Command, thread, time::Duration};

fn main() {
    let directory = env::current_exe().unwrap().parent().unwrap().to_path_buf();
    let python = fs::read_to_string(directory.join("real-python.txt")).unwrap();
    let phase = fs::read_to_string(directory.join("pause-phase.txt")).unwrap();
    let args: Vec<_> = env::args_os().skip(1).collect();
    let cwd = env::current_dir().unwrap();
    let is_phase = args.iter().any(|a| {
        std::path::Path::new(a)
            .file_name()
            .is_some_and(|n| n == format!("{}.py", phase.trim()).as_str())
    });
    if is_phase
        && cwd.file_name().is_some_and(|n| n == "baseline")
        && cwd
            .parent()
            .and_then(|p| p.file_name())
            .is_some_and(|n| n != "parent")
    {
        let mut descendant = Command::new(python.trim())
            .args([
                "-I",
                "-B",
                "-c",
                "import time; print('owned descendant ready', flush=True); time.sleep(120)",
            ])
            .spawn()
            .unwrap();
        let record = format!(
            "{{\"worker\":{},\"descendant\":{}}}",
            std::process::id(),
            descendant.id()
        );
        fs::write(cwd.join("fixture-ready.tmp"), record).unwrap();
        fs::rename(
            cwd.join("fixture-ready.tmp"),
            cwd.join("fixture-ready.json"),
        )
        .unwrap();
        println!("owned interpreter fixture ready");
        thread::sleep(Duration::from_secs(120));
        let _ = descendant.kill();
        let _ = descendant.wait();
        std::process::exit(99);
    }
    let status = Command::new(python.trim()).args(args).status().unwrap();
    std::process::exit(status.code().unwrap_or(98));
}
