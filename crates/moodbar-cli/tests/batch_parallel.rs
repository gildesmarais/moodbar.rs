use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

fn write_test_wav(path: &Path) {
    let sample_rate = 44_100u32;
    let seconds = 0.2f32;
    let n = (sample_rate as f32 * seconds) as usize;

    let mut samples = Vec::with_capacity(n);
    for i in 0..n {
        let t = i as f32 / sample_rate as f32;
        let x = 0.55 * (2.0 * std::f32::consts::PI * 220.0 * t).sin()
            + 0.35 * (2.0 * std::f32::consts::PI * 1100.0 * t).sin();
        samples.push(x.clamp(-1.0, 1.0));
    }

    let mut bytes = Vec::new();
    let data_bytes = (samples.len() * 2) as u32;

    bytes.extend_from_slice(b"RIFF");
    bytes.extend_from_slice(&(36 + data_bytes).to_le_bytes());
    bytes.extend_from_slice(b"WAVE");
    bytes.extend_from_slice(b"fmt ");
    bytes.extend_from_slice(&16u32.to_le_bytes());
    bytes.extend_from_slice(&1u16.to_le_bytes());
    bytes.extend_from_slice(&1u16.to_le_bytes());
    bytes.extend_from_slice(&sample_rate.to_le_bytes());
    bytes.extend_from_slice(&(sample_rate * 2).to_le_bytes());
    bytes.extend_from_slice(&2u16.to_le_bytes());
    bytes.extend_from_slice(&16u16.to_le_bytes());
    bytes.extend_from_slice(b"data");
    bytes.extend_from_slice(&data_bytes.to_le_bytes());
    for s in samples {
        let v = (s * i16::MAX as f32).round() as i16;
        bytes.extend_from_slice(&v.to_le_bytes());
    }

    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).expect("create input dir");
    }
    fs::write(path, bytes).expect("write test wav");
}

fn unique_temp_dir(suffix: &str) -> PathBuf {
    let ts = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("clock")
        .as_nanos();
    let dir = std::env::temp_dir().join(format!(
        "moodbar-cli-batch-test-{}-{}-{ts}",
        std::process::id(),
        suffix
    ));
    fs::create_dir_all(&dir).expect("create temp dir");
    dir
}

fn moodbar_bin_path() -> PathBuf {
    if let Ok(p) = std::env::var("CARGO_BIN_EXE_moodbar") {
        return PathBuf::from(p);
    }

    let mut p = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../target/debug/moodbar")
        .canonicalize()
        .unwrap_or_else(|_| {
            Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/debug/moodbar")
        });
    if cfg!(windows) {
        p.set_extension("exe");
    }
    p
}

#[test]
fn batch_supports_parallel_jobs_flag() {
    let temp = unique_temp_dir("parallel");
    let input_dir = temp.join("in");
    let output_dir = temp.join("out");

    write_test_wav(&input_dir.join("a.wav"));
    write_test_wav(&input_dir.join("nested/b.wav"));
    write_test_wav(&input_dir.join("nested/c.wav"));
    write_test_wav(&input_dir.join("d.wav"));

    let bin = moodbar_bin_path();
    let out = Command::new(&bin)
        .arg("--json")
        .arg("batch")
        .arg("-i")
        .arg(&input_dir)
        .arg("-o")
        .arg(&output_dir)
        .arg("--jobs")
        .arg("2")
        .arg("--format")
        .arg("svg")
        .arg("--output-ext")
        .arg("svg")
        .output()
        .unwrap_or_else(|err| panic!("run batch using {}: {err}", bin.display()));

    assert!(out.status.success());
    let stdout = String::from_utf8(out.stdout).expect("utf8 stdout");
    assert!(stdout.contains("\"processed\": 4"));
    assert!(stdout.contains("\"succeeded\": 4"));
    assert!(stdout.contains("\"failed\": 0"));

    assert!(output_dir.join("a.svg").exists());
    assert!(output_dir.join("nested/b.svg").exists());
    assert!(output_dir.join("nested/c.svg").exists());
    assert!(output_dir.join("d.svg").exists());
}

#[test]
fn batch_skips_when_output_is_newer_or_equal() {
    let temp = unique_temp_dir("skip");
    let input_dir = temp.join("in");
    let output_dir = temp.join("out");

    write_test_wav(&input_dir.join("a.wav"));
    write_test_wav(&input_dir.join("nested/b.wav"));

    let bin = moodbar_bin_path();
    let first = Command::new(&bin)
        .arg("--json")
        .arg("batch")
        .arg("-i")
        .arg(&input_dir)
        .arg("-o")
        .arg(&output_dir)
        .arg("--jobs")
        .arg("2")
        .arg("--format")
        .arg("svg")
        .arg("--output-ext")
        .arg("svg")
        .output()
        .unwrap_or_else(|err| panic!("first batch run using {}: {err}", bin.display()));
    assert!(first.status.success());

    let second = Command::new(&bin)
        .arg("--json")
        .arg("batch")
        .arg("-i")
        .arg(&input_dir)
        .arg("-o")
        .arg(&output_dir)
        .arg("--jobs")
        .arg("2")
        .arg("--format")
        .arg("svg")
        .arg("--output-ext")
        .arg("svg")
        .output()
        .unwrap_or_else(|err| panic!("second batch run using {}: {err}", bin.display()));
    assert!(second.status.success());

    let stdout = String::from_utf8(second.stdout).expect("utf8 second stdout");
    assert!(stdout.contains("\"processed\": 2"));
    assert!(stdout.contains("\"succeeded\": 0"));
    assert!(stdout.contains("\"skipped\": 2"));
    assert!(stdout.contains("\"failed\": 0"));
}

#[test]
fn batch_progress_writes_status_lines() {
    let temp = unique_temp_dir("progress");
    let input_dir = temp.join("in");
    let output_dir = temp.join("out");

    write_test_wav(&input_dir.join("a.wav"));
    write_test_wav(&input_dir.join("b.wav"));

    let bin = moodbar_bin_path();
    let out = Command::new(&bin)
        .arg("--json")
        .arg("batch")
        .arg("-i")
        .arg(&input_dir)
        .arg("-o")
        .arg(&output_dir)
        .arg("--jobs")
        .arg("2")
        .arg("--progress")
        .arg("--format")
        .arg("svg")
        .arg("--output-ext")
        .arg("svg")
        .output()
        .unwrap_or_else(|err| panic!("run progress batch using {}: {err}", bin.display()));

    assert!(out.status.success());
    let stderr = String::from_utf8(out.stderr).expect("utf8 stderr");
    assert!(stderr.contains("[1/2]") || stderr.contains("[2/2]"));
    assert!(stderr.contains("generated"));
}

#[test]
fn batch_json_error_line_escapes_path() {
    let temp = unique_temp_dir("json-escape");
    let input_dir = temp.join("in");
    let output_dir = temp.join("out");
    fs::create_dir_all(&input_dir).expect("create input dir");
    let bad = input_dir.join("quo\"te\\back.wav");
    fs::write(&bad, b"not audio").expect("write bad wav");

    let bin = moodbar_bin_path();
    let out = Command::new(&bin)
        .args(["--json", "batch", "-i"])
        .arg(&input_dir)
        .arg("-o")
        .arg(&output_dir)
        .output()
        .unwrap_or_else(|err| panic!("run batch using {}: {err}", bin.display()));

    assert_eq!(out.status.code(), Some(1));
    let stderr = String::from_utf8(out.stderr).expect("utf8 stderr");
    let line: serde_json::Value = serde_json::from_str(stderr.lines().next().expect("error line"))
        .unwrap_or_else(|err| panic!("stderr is not JSON ({err}): {stderr}"));
    assert_eq!(line["input"], bad.display().to_string());
    assert!(line["error"].as_str().is_some_and(|e| !e.is_empty()));
}

fn run_batch(input_dir: &Path, output_dir: &Path, extra: &[&str]) -> std::process::Output {
    Command::new(moodbar_bin_path())
        .args(["batch", "-i"])
        .arg(input_dir)
        .arg("-o")
        .arg(output_dir)
        .args(["--jobs", "2"])
        .args(extra)
        .output()
        .expect("run batch")
}

/// Mirrors the CLI probe: a fresh lowercase file is visible under its uppercase name.
fn dir_is_case_insensitive(dir: &Path) -> bool {
    let probe = dir.join("case-probe");
    fs::write(&probe, b"").expect("write probe");
    let insensitive = dir.join("CASE-PROBE").exists();
    fs::remove_file(&probe).expect("remove probe");
    insensitive
}

#[test]
fn batch_rejects_colliding_output_paths_before_writing() {
    let temp = unique_temp_dir("collision");
    let input_dir = temp.join("in");
    let output_dir = temp.join("out");
    write_test_wav(&input_dir.join("track.wav"));
    fs::write(input_dir.join("track.flac"), b"not decoded").unwrap();
    write_test_wav(&input_dir.join("sub").join("a.wav"));
    fs::write(input_dir.join("sub").join("a.flac"), b"not decoded").unwrap();
    write_test_wav(&input_dir.join("other.wav"));

    for force in [false, true] {
        let extra: &[&str] = if force { &["--force"] } else { &[] };
        let out = run_batch(&input_dir, &output_dir, extra);
        assert_eq!(out.status.code(), Some(2));
        let stderr = String::from_utf8(out.stderr).unwrap();
        assert!(stderr.contains("same output"), "{stderr}");
        assert!(stderr.contains("track.wav") && stderr.contains("track.flac"));
        let sub = stderr
            .find(&output_dir.join("sub").join("a.mood").display().to_string())
            .expect("sub/a collision reported");
        let top = stderr
            .find(&output_dir.join("track.mood").display().to_string())
            .expect("track collision reported");
        assert!(
            sub < top,
            "collisions are reported in sorted order: {stderr}"
        );
        assert!(!output_dir.exists(), "nothing written before rejection");
    }
}

#[test]
fn batch_rejects_output_that_would_overwrite_an_input() {
    let temp = unique_temp_dir("overwrite-input");
    let same_dir = temp.join("same");
    write_test_wav(&same_dir.join("t.wav"));
    let side_by_side = temp.join("side");
    write_test_wav(&side_by_side.join("track.wav"));
    write_test_wav(&side_by_side.join("track.flac"));
    // A second spelling of the same directory must not bypass the check.
    let alias = side_by_side.join("..").join("side");
    // A single-file input maps to `<output>.<ext>`, which can name the input itself.
    let single = temp.join("single").join("song.wav");
    write_test_wav(&single);

    for force in [false, true] {
        let force: &[&str] = if force { &["--force"] } else { &[] };
        for (input, output, ext, victim) in [
            (&same_dir, &same_dir, "wav", same_dir.join("t.wav")),
            (
                &side_by_side,
                &alias,
                "flac",
                side_by_side.join("track.flac"),
            ),
            (&single, &single.with_extension(""), "wav", single.clone()),
        ] {
            let before = fs::read(&victim).unwrap();
            let args = [&["--output-ext", ext], force].concat();
            let out = run_batch(input, output, &args);
            let stderr = String::from_utf8(out.stderr).unwrap();
            assert_eq!(out.status.code(), Some(2), "{stderr}");
            assert!(stderr.contains("would overwrite an input"), "{stderr}");
            let name = victim.file_name().unwrap().to_str().unwrap();
            assert!(stderr.contains(name), "{stderr}");
            assert_eq!(fs::read(&victim).unwrap(), before);
        }
    }
}

#[test]
fn batch_folds_case_only_on_case_insensitive_output_filesystems() {
    let temp = unique_temp_dir("case-fold");
    let input_dir = temp.join("in");
    let output_dir = temp.join("out");
    write_test_wav(&input_dir.join("Tone.WAV"));
    fs::write(input_dir.join("tone.flac"), b"not decoded").unwrap();

    let out = run_batch(&input_dir, &output_dir, &[]);
    let stderr = String::from_utf8(out.stderr).unwrap();
    if dir_is_case_insensitive(&temp) {
        assert_eq!(out.status.code(), Some(2), "{stderr}");
        assert!(stderr.contains("same output"), "{stderr}");
        assert!(!output_dir.exists(), "nothing written before rejection");
    } else {
        assert_ne!(out.status.code(), Some(2), "{stderr}");
        assert!(output_dir.join("Tone.mood").exists());
    }
}

#[test]
fn batch_fails_when_input_dir_is_missing() {
    let temp = unique_temp_dir("missing-input");
    let out = run_batch(&temp.join("absent"), &temp.join("out"), &[]);
    let stderr = String::from_utf8(out.stderr).expect("utf8 stderr");
    assert_eq!(out.status.code(), Some(2), "{stderr}");
    assert!(stderr.contains("absent"), "{stderr}");
}

#[cfg(unix)]
#[test]
fn batch_warns_on_unreadable_subdirectory_without_failing() {
    use std::os::unix::fs::PermissionsExt;
    let temp = unique_temp_dir("unreadable-subdir");
    let input_dir = temp.join("in");
    let locked = input_dir.join("locked");
    fs::create_dir_all(&locked).expect("create locked dir");
    write_test_wav(&input_dir.join("ok.wav"));
    fs::set_permissions(&locked, fs::Permissions::from_mode(0o000)).expect("lock dir");
    if fs::read_dir(&locked).is_ok() {
        // Running as root: permissions are not enforced, nothing to observe.
        return;
    }

    let run = |json: bool| {
        let mut cmd = Command::new(moodbar_bin_path());
        if json {
            cmd.arg("--json");
        }
        cmd.args(["batch", "--force", "-i"])
            .arg(&input_dir)
            .arg("-o")
            .arg(temp.join("out"))
            .output()
            .expect("run batch")
    };
    let (plain, json) = (run(false), run(true));
    fs::set_permissions(&locked, fs::Permissions::from_mode(0o755)).expect("unlock dir");

    for out in [&plain, &json] {
        let stdout = String::from_utf8_lossy(&out.stdout);
        assert_eq!(out.status.code(), Some(0), "{stdout}");
        assert!(
            stdout.contains("failed\": 0") || stdout.contains("failed: 0"),
            "{stdout}"
        );
        assert!(
            stdout.contains("processed\": 1") || stdout.contains("processed: 1"),
            "{stdout}"
        );
    }
    let stderr = String::from_utf8(plain.stderr).expect("utf8 stderr");
    let expected = format!("warning: skipped {}: ", locked.display());
    assert!(stderr.contains(&expected), "{stderr}");
    assert_eq!(stderr.matches("os error").count(), 1, "{stderr}");

    let stderr = String::from_utf8(json.stderr).expect("utf8 stderr");
    let line: serde_json::Value =
        serde_json::from_str(stderr.lines().next().expect("warning line"))
            .unwrap_or_else(|err| panic!("stderr is not JSON ({err}): {stderr}"));
    assert_eq!(line["input"], locked.display().to_string());
    assert!(line.get("error").is_none(), "{line}");
    let warning = line["warning"].as_str().expect("warning string");
    assert_eq!(warning.matches("os error").count(), 1, "{warning}");
}

#[test]
fn batch_accepts_single_file_input() {
    let temp = unique_temp_dir("single-file");
    let input = temp.join("tone.wav");
    write_test_wav(&input);
    let output = temp.join("out");
    let out = run_batch(&input, &output, &[]);
    let stdout = String::from_utf8(out.stdout).expect("utf8 stdout");
    assert_eq!(out.status.code(), Some(0), "{stdout}");
    assert!(stdout.contains("succeeded: 1"), "{stdout}");
    assert!(temp.join("out.mood").is_file(), "{stdout}");
}

#[test]
fn batch_accepts_output_dir_through_missing_parent_dot_dot() {
    let temp = unique_temp_dir("dot-dot-output");
    let input_dir = temp.join("in");
    write_test_wav(&input_dir.join("tone.wav"));
    let output_dir = temp.join("new").join("..").join("out");
    let out = run_batch(&input_dir, &output_dir, &[]);
    let stderr = String::from_utf8(out.stderr).expect("utf8 stderr");
    assert_eq!(out.status.code(), Some(0), "{stderr}");
    assert!(temp.join("out").join("tone.mood").is_file(), "{stderr}");
}
