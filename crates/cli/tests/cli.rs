//! Pruebas de integración de extremo a extremo de la CLI.

use assert_cmd::Command;
use predicates::prelude::*;
use std::path::PathBuf;

fn example() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../examples/reference.rs")
}

fn bin() -> Command {
    Command::cargo_bin("codetune").expect("binario codetune")
}

#[test]
fn analyze_json_is_deterministic_and_valid() {
    let first = bin()
        .args(["analyze"])
        .arg(example())
        .arg("--json")
        .output()
        .expect("analyze");
    assert!(first.status.success(), "{:?}", first);
    let second = bin()
        .args(["analyze"])
        .arg(example())
        .arg("--json")
        .output()
        .expect("analyze");
    assert_eq!(first.stdout, second.stdout);
    let value: serde_json::Value = serde_json::from_slice(&first.stdout).expect("json");
    assert_eq!(value["lang"], "rust");
    let events = value["events"].as_array().expect("events");
    assert!(events.len() > 100);
    assert!(events.iter().any(|e| e["text"] == "for"));
}

#[test]
fn compose_is_byte_deterministic_and_exportable_to_midi() {
    let dir = tempfile::tempdir().unwrap();
    let out1 = dir.path().join("one.wav");
    let out2 = dir.path().join("two.wav");
    let midi = dir.path().join("one.mid");
    for (out, with_midi) in [(&out1, true), (&out2, false)] {
        let mut cmd = bin();
        cmd.args([
            "compose",
            example().to_str().unwrap(),
            "--duration",
            "2s",
            "--tempo",
            "200",
            "--sample-rate",
            "8000",
            "--force",
            "-o",
            out.to_str().unwrap(),
        ]);
        if with_midi {
            cmd.args(["--midi", midi.to_str().unwrap()]);
        }
        cmd.assert().success();
    }
    let a = std::fs::read(&out1).unwrap();
    let b = std::fs::read(&out2).unwrap();
    assert_eq!(a, b);
    assert!(a.len() > 10_000);
    assert!(std::fs::metadata(&midi).unwrap().len() > 20);
}

#[test]
fn compose_reports_json_and_refuses_overwrite() {
    let dir = tempfile::tempdir().unwrap();
    let out = dir.path().join("music.wav");
    let output = bin()
        .args([
            "compose",
            example().to_str().unwrap(),
            "--duration",
            "1s",
            "--sample-rate",
            "8000",
            "--json",
            "--force",
            "-o",
            out.to_str().unwrap(),
        ])
        .output()
        .unwrap();
    assert!(output.status.success());
    let summary: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    assert!(summary["duration_secs"].as_f64().unwrap() > 0.5);
    assert_eq!(summary["audio_hash"].as_str().unwrap().len(), 16);

    bin()
        .args([
            "compose",
            example().to_str().unwrap(),
            "--sample-rate",
            "8000",
            "-o",
            out.to_str().unwrap(),
        ])
        .assert()
        .failure()
        .stderr(predicate::str::contains("ya existe"));
}

#[test]
fn duration_out_of_range_is_rejected() {
    bin()
        .args(["compose", example().to_str().unwrap(), "--duration", "0.5s"])
        .assert()
        .failure()
        .stderr(predicate::str::contains("entre 1s y 1h"));
}

#[test]
fn rules_scaffold_and_check_roundtrip() {
    let dir = tempfile::tempdir().unwrap();
    let cfg = dir.path().join("codetune.toml");
    bin()
        .args([
            "rules",
            "scaffold",
            "--profile",
            "chiptune",
            "-o",
            cfg.to_str().unwrap(),
        ])
        .assert()
        .success();
    assert!(cfg.is_file());
    bin()
        .args(["rules", "check", "--config", cfg.to_str().unwrap()])
        .assert()
        .success()
        .stdout(predicate::str::contains("reglas OK"));
}

#[test]
fn invalid_rules_fail_with_code() {
    let dir = tempfile::tempdir().unwrap();
    let cfg = dir.path().join("bad.toml");
    std::fs::write(
        &cfg,
        "[by_term]\n\"nope:thing\" = { pitch = 0.5 }\n[defaults]\n",
    )
    .unwrap();
    bin()
        .args(["rules", "check", "--config", cfg.to_str().unwrap()])
        .assert()
        .failure()
        .code(1)
        .stderr(predicate::str::contains("E_UNKNOWN_CATEGORY"));
}

#[test]
fn sample_and_base_generate_files() {
    let dir = tempfile::tempdir().unwrap();
    let src = dir.path().join("tiny.rs");
    std::fs::write(
        &src,
        "fn main() {\n    for i in 0..2 {\n        println!(\"{}\", i);\n    }\n}\n",
    )
    .unwrap();
    let samples = dir.path().join("samples");
    bin()
        .args([
            "sample",
            src.to_str().unwrap(),
            "--group-by",
            "line",
            "--sample-rate",
            "8000",
            "--force",
            "-o",
            samples.to_str().unwrap(),
        ])
        .assert()
        .success();
    let count = std::fs::read_dir(&samples).unwrap().count();
    assert!(count >= 3, "se esperaban samples por línea, hay {count}");

    let bases = dir.path().join("bases");
    bin()
        .args([
            "base",
            src.to_str().unwrap(),
            "--sample-rate",
            "8000",
            "--force",
            "-o",
            bases.to_str().unwrap(),
        ])
        .assert()
        .success();
    assert!(std::fs::read_dir(&bases).unwrap().count() >= 2);
}

#[test]
fn bench_runs_and_reports() {
    let output = bin()
        .args(["bench", example().to_str().unwrap(), "--max-ms", "60000"])
        .output()
        .unwrap();
    assert!(output.status.success(), "{:?}", output);
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("tiempo:"));
    assert!(stdout.contains("hash:"));
}
