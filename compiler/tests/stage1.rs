//! Tests for the Tessera-written compilers.
//!
//! Build chain: rustc builds the generated seed `bootstrap/tessera1.rs`, which builds
//! `stage1/`. Stage 0 (this crate) is the independent reference. Stage 1 must:
//! - produce byte-identical Rust to stage 0 for every program without modules or `ui`,
//! - report the same error code as stage 0 for every invalid program,
//! - reproduce itself (self-hosting fixpoint),
//! - implement modules (run and compile-fail tests in `tests/modules/`),
//! - compile the graphical tic-tac-toe example.

use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::OnceLock;

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap().to_path_buf()
}

fn stage0() -> Command {
    Command::new(env!("CARGO_BIN_EXE_tessera"))
}

fn work_dir() -> PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("stage1");
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

/// The file name of a program in `dir`: `name` plus `.exe` on Windows, which is
/// what the compiler writes for an output name without an extension.
fn binary(dir: &Path, name: &str) -> PathBuf {
    dir.join(format!("{}{}", name, std::env::consts::EXE_SUFFIX))
}

fn stage1_entry() -> PathBuf {
    root().join("stage1/main.tes")
}

fn rustc() -> PathBuf {
    if let Some(p) = std::env::var_os("TESSERA_RUSTC") {
        return PathBuf::from(p);
    }
    if Command::new("rustc").arg("--version").output().is_ok() {
        return PathBuf::from("rustc");
    }
    let home = std::env::var_os("HOME").or_else(|| std::env::var_os("USERPROFILE")).unwrap_or_default();
    Path::new(&home).join(".cargo/bin/rustc")
}

fn check_build(output: std::process::Output, what: &str) {
    assert!(output.status.success(), "{} failed:\n{}", what, String::from_utf8_lossy(&output.stderr));
}

/// seed (bootstrap/tessera1.rs) -> bootstrap compiler -> stage 1, once per test run.
fn stage1() -> &'static PathBuf {
    static BINARY: OnceLock<PathBuf> = OnceLock::new();
    BINARY.get_or_init(|| {
        let bootstrap = binary(&work_dir(), "tessera-bootstrap");
        check_build(
            Command::new(rustc())
                .args(["--edition", "2021", "-C", "opt-level=1", "--crate-name", "tessera_program", "-o"])
                .arg(&bootstrap)
                .arg(root().join("bootstrap/tessera1.rs"))
                .output()
                .unwrap(),
            "rustc building the bootstrap seed",
        );
        let out = binary(&work_dir(), "tessera1");
        check_build(
            Command::new(&bootstrap).arg("build").arg(stage1_entry()).arg("-o").arg(&out).arg("--opt").arg("1").output().unwrap(),
            "bootstrap building stage1/",
        );
        out
    })
}

/// Programs shared with the frozen stage 0 are written in the language stage 0 knows. Draft 0.29 split the effects
/// `fs` and `env` (`read`, `write`; `args`, `env`, and `exit` under `io`), and draft 0.31 replaced `append` and
/// `concat` by `+`, which stage 0 does not have for lists. Stage 1 gets a copy with these lines in its own
/// spelling; everything else in the program, and so its behaviour, is the same text.
const STAGE1_SPELLING: [(&str, &str, &str); 10] = [
    ("semantics.tes", "fn main() -> Unit uses io, fs {", "fn main() -> Unit uses io, read, write {"),
    ("semantics.tes", "let joined = concat(numbers, [6, 7])", "let joined = numbers + [6, 7]"),
    ("semantics.tes", "set built = append(built, \"item\" + to_text(i))", "set built = built + [\"item\" + to_text(i)]"),
    ("R006-missing-file.tes", "fn main() -> Unit uses io, fs {", "fn main() -> Unit uses io, read {"),
    ("calculator.tes", "fn main() -> Unit uses io, env {", "fn main() -> Unit uses io, args {"),
    ("calculator.tes", "set tokens = append(tokens, Token { kind: TokenKind.Number, value: value, column: start + 1 })", "set tokens = tokens + [Token { kind: TokenKind.Number, value: value, column: start + 1 }]"),
    ("calculator.tes", "set tokens = append(tokens, Token { kind: single_char_kind(code), value: 0, column: index + 1 })", "set tokens = tokens + [Token { kind: single_char_kind(code), value: 0, column: index + 1 }]"),
    ("calculator.tes", "append(tokens, Token { kind: TokenKind.End, value: 0, column: length(codes) + 1 })", "tokens + [Token { kind: TokenKind.End, value: 0, column: length(codes) + 1 }]"),
    ("main.tes", "\"a\" => { set labels = append(labels, \"first\") }", "\"a\" => { set labels = labels + [\"first\"] }"),
    ("main.tes", "_ => { set labels = append(labels, word) }", "_ => { set labels = labels + [word] }"),
];

fn stage1_spelling(path: &Path) -> PathBuf {
    let name = path.file_name().unwrap().to_string_lossy().to_string();
    let shared = ["tests/run", "tests/runtime_fail", "examples/valid", "tests/multi_file"].iter().any(|d| path.starts_with(root().join(d)));
    if !shared || !STAGE1_SPELLING.iter().any(|(file, _, _)| *file == name) {
        return path.to_path_buf();
    }
    let mut source = std::fs::read_to_string(path).unwrap().replace("\r\n", "\n");
    for (file, old, new) in STAGE1_SPELLING {
        if name == file {
            assert!(source.contains(old), "{}: the line to respell is gone: {}", path.display(), old);
            source = source.replace(old, new);
        }
    }
    let dir = work_dir().join("stage1_spelling");
    std::fs::create_dir_all(&dir).unwrap();
    let copy = dir.join(&name);
    std::fs::write(&copy, source).unwrap();
    copy
}

fn tes_files(dir: &str) -> Vec<PathBuf> {
    let mut files: Vec<PathBuf> = std::fs::read_dir(root().join(dir))
        .unwrap()
        .map(|e| e.unwrap().path())
        .filter(|p| p.extension().map_or(false, |x| x == "tes"))
        .collect();
    files.sort();
    files
}

fn subdirectories(dir: &str) -> Vec<PathBuf> {
    let mut dirs: Vec<PathBuf> = std::fs::read_dir(root().join(dir)).unwrap().map(|e| e.unwrap().path()).filter(|p| p.is_dir()).collect();
    dirs.sort();
    dirs
}

fn emit(compiler: &Path, files: &[PathBuf], out: &Path) -> std::process::Output {
    Command::new(compiler).arg("emit-rust").args(files).arg("-o").arg(out).output().unwrap()
}

#[test]
fn stage0_and_stage1_programs_behave_identically() {
    // Stage 1 inserts stack and time checks (draft 0.13), so its Rust is no longer byte-identical to
    // that of the frozen stage 0; the programs must still behave the same: output, errors and exit code.
    let dir = work_dir();
    let mut programs: Vec<Vec<PathBuf>> = Vec::new();
    for d in ["tests/run", "tests/runtime_fail", "examples/valid", "examples/runtime"] {
        for f in tes_files(d) {
            programs.push(vec![f]);
        }
    }
    // Several files on the command line form one entry module, as in stage 0.
    programs.push(vec![root().join("tests/multi_file/trees.tes"), root().join("tests/multi_file/main.tes")]);
    let stage0_binary = PathBuf::from(env!("CARGO_BIN_EXE_tessera"));
    for files in programs {
        let mut results = Vec::new();
        for (name, compiler) in [("stage0", &stage0_binary), ("stage1", stage1())] {
            let exe = binary(&dir, &format!("parity_{}", name));
            let sources: Vec<PathBuf> = if name == "stage1" { files.iter().map(|f| stage1_spelling(f)).collect() } else { files.clone() };
            let build = Command::new(compiler).arg("build").args(&sources).arg("-o").arg(&exe).arg("--opt").arg("0").output().unwrap();
            check_build(build, &format!("{} build of {:?}", name, files));
            // In the work directory: a test program may keep a file next to itself.
            let run = Command::new(&exe).current_dir(&dir).output().unwrap();
            // A runtime error names the source file, which for a respelled copy is another path.
            let mut errors = String::from_utf8_lossy(&run.stderr).to_string();
            for (copy, original) in sources.iter().zip(files.iter()) {
                errors = errors.replace(&copy.to_string_lossy().to_string(), &original.to_string_lossy());
            }
            results.push((run.status.code(), run.stdout, errors));
        }
        assert!(results[0] == results[1], "{:?}: stage 0 and stage 1 programs behave differently", files);
    }
}

#[test]
fn stage1_reports_the_same_error_codes() {
    let mut files = tes_files("tests/compile_fail");
    files.extend(tes_files("examples/invalid"));
    for path in files {
        let code = path.file_name().unwrap().to_string_lossy().split('-').next().unwrap().to_string();
        let out = Command::new(stage1()).arg("check").arg("--json").arg(&path).output().unwrap();
        let json = String::from_utf8_lossy(&out.stdout);
        assert_eq!(out.status.code(), Some(1), "{}: expected exit code 1", path.display());
        assert!(json.contains(&format!("\"code\":\"{}\"", code)), "{}: expected {} in {}", path.display(), code, json);
    }
}

#[test]
fn stage1_is_self_hosting() {
    let dir = work_dir();
    let stage2 = binary(&dir, "tessera2");
    check_build(Command::new(stage1()).arg("build").arg(stage1_entry()).arg("-o").arg(&stage2).arg("--opt").arg("1").output().unwrap(), "stage 1 building itself");
    let by_stage1 = dir.join("stage1_by_stage1.rs");
    let by_stage2 = dir.join("stage1_by_stage2.rs");
    check_build(emit(stage1(), &[stage1_entry()], &by_stage1), "stage 1 emit");
    check_build(emit(&stage2, &[stage1_entry()], &by_stage2), "stage 2 emit");
    assert!(std::fs::read(&by_stage1).unwrap() == std::fs::read(&by_stage2).unwrap(), "stage 1 does not reproduce itself");
}

#[test]
fn modules_compile_and_run() {
    let entry = root().join("tests/modules/run/main.tes");
    let exe = binary(&work_dir(), "modules_run");
    check_build(Command::new(stage1()).arg("build").arg(&entry).arg("-o").arg(&exe).arg("--opt").arg("0").output().unwrap(), "building tests/modules/run");
    let out = Command::new(&exe).output().unwrap();
    let expected = std::fs::read_to_string(root().join("tests/modules/run/expected.out")).unwrap();
    assert_eq!(String::from_utf8_lossy(&out.stdout), expected);
    // Names from other modules are prefixed in the generated code; the entry module's are not.
    let rust = std::fs::read_to_string(exe.with_extension("rs")).unwrap();
    assert!(rust.contains("fn f_geometry__shapes__area(") && rust.contains("struct T_geometry__shapes__Point") && rust.contains("fn f_main("));
}

#[test]
fn module_errors_are_reported() {
    let dirs = subdirectories("tests/modules/fail");
    assert!(dirs.len() >= 10);
    for dir in dirs {
        let code = dir.file_name().unwrap().to_string_lossy().split('-').next().unwrap().to_string();
        let out = Command::new(stage1()).arg("check").arg("--json").arg(dir.join("main.tes")).output().unwrap();
        let json = String::from_utf8_lossy(&out.stdout);
        assert_eq!(out.status.code(), Some(1), "{}: expected exit code 1", dir.display());
        assert!(json.contains(&format!("\"code\":\"{}\"", code)), "{}: expected {} in {}", dir.display(), code, json);
    }
}

#[test]
fn unknown_standard_module_help_lists_every_module() {
    let main = root().join("tests/modules/fail/E0601-unknown-std-module/main.tes");
    let out = Command::new(stage1()).arg("check").arg("--json").arg(&main).output().unwrap();
    let json = String::from_utf8_lossy(&out.stdout);
    for path in tes_files("std") {
        let name = format!("std/{}", path.file_stem().unwrap().to_string_lossy());
        assert!(json.contains(&format!("{},", name)) || json.contains(&format!("{}\"", name)), "E0601 help does not list {}: {}", name, json);
    }
}

#[test]
fn embedded_runtime_is_up_to_date() {
    let generated = work_dir().join("runtime_text.tes");
    // Every file in std/, in the order build.sh passes them (sorted by name).
    let std_modules: Vec<String> = tes_files("std")
        .iter()
        .map(|path| format!("std_{}={}", path.file_stem().unwrap().to_string_lossy(), path.display()))
        .collect();
    let out = stage0()
        .arg("run")
        .arg(root().join("tools/embed_runtime.tes"))
        .arg("--opt")
        .arg("0")
        .arg("--")
        .arg(&generated)
        .arg(format!("core_runtime={}", root().join("runtime/core.rs").display()))
        .arg(format!("ui_runtime={}", root().join("runtime/ui.rs").display()))
        .arg(format!("win32_runtime={}", root().join("runtime/win32.rs").display()))
        .arg(format!("audio_runtime={}", root().join("runtime/audio.rs").display()))
        .arg(format!("winmm_runtime={}", root().join("runtime/winmm.rs").display()))
        .arg(format!("extra_runtime={}", root().join("runtime/extra.rs").display()))
        .arg(format!("web_runtime={}", root().join("runtime/web.rs").display()))
        .arg(format!("crypto_runtime={}", root().join("runtime/crypto.rs").display()))
        .arg(format!("tls_runtime={}", root().join("runtime/tls.rs").display()))
        .arg(format!("adapter_runtime={}", root().join("runtime/adapter.rs").display()))
        .arg(format!("wasm_runtime={}", root().join("runtime/wasm.rs").display()))
        .arg(format!("page_runtime={}", root().join("runtime/page.rs").display()))
        .arg(format!("grammar_gbnf={}", root().join("grammar/tessera.gbnf").display()))
        .args(&std_modules)
        .output()
        .unwrap();
    check_build(out, "embedding the runtime");
    let fresh = std::fs::read_to_string(&generated).unwrap();
    let committed = std::fs::read_to_string(root().join("stage1/runtime_text.tes")).unwrap();
    assert!(fresh == committed, "stage1/runtime_text.tes is stale: run build.sh");
}

#[test]
fn stage1_builds_the_graphical_tic_tac_toe() {
    let game = root().join("examples/tictactoe/tictactoe.tes");
    let exe = binary(&work_dir(), "tictactoe");
    check_build(Command::new(stage1()).arg("build").arg(&game).arg("-o").arg(&exe).arg("--opt").arg("0").output().unwrap(), "building tic-tac-toe");
    let rust = std::fs::read_to_string(exe.with_extension("rs")).unwrap();
    assert!(rust.contains("pub fn t_open_window(") && rust.contains("fn f_rules__play("), "the ui runtime or the program is missing");
    // A program with a window carries both backends: X11 for unix, GDI for
    // Windows. `forbid` still holds everywhere except on Windows, where exactly
    // one module -- the one that calls the window system -- may use `unsafe`.
    assert!(rust.contains("#![cfg_attr(not(windows), forbid(unsafe_code))]") && rust.contains("#![cfg_attr(windows, deny(unsafe_code))]"), "the unsafe rule is wrong");
    assert_eq!(rust.matches("#[allow(unsafe_code)]\nmod t_ui_backend {").count(), 1, "exactly one module may allow unsafe code");
    let before_windows = rust.split("#[cfg(windows)]").next().unwrap();
    assert!(!before_windows.contains("unsafe {") && !before_windows.contains("extern \"system\""), "everything up to the Windows backend must be safe code");
}

/// A program that plays sound carries the mixer, and on Windows the one module
/// that may reach the sound card. A program that does not, carries neither and
/// keeps the blanket `forbid(unsafe_code)`.
#[test]
fn audio_programs_carry_the_sound_runtime() {
    let with_sound = root().join("tests/stage1_run/audio_effect.tes");
    let exe = binary(&work_dir(), "audio_effect_rust");
    check_build(Command::new(stage1()).arg("build").arg(&with_sound).arg("-o").arg(&exe).arg("--opt").arg("0").output().unwrap(), "building a program with sound");
    let rust = std::fs::read_to_string(exe.with_extension("rs")).unwrap();
    assert!(rust.contains("fn t_play_sound(") && rust.contains("fn waveOutOpen("), "the sound runtime is missing");
    assert!(rust.contains("#![cfg_attr(not(windows), forbid(unsafe_code))]"), "the unsafe rule is wrong");
    assert_eq!(rust.matches("#[allow(unsafe_code)]
mod t_sound_backend {").count(), 1, "exactly one module may allow unsafe code");
    let before_windows = rust.split("#[cfg(windows)]").next().unwrap();
    assert!(!before_windows.contains("unsafe {") && !before_windows.contains("extern \"system\""), "everything up to the Windows backend must be safe code");

    // A program without the effect pays for none of it.
    let without = root().join("tests/stage1_run/floats.tes");
    let plain_exe = binary(&work_dir(), "no_audio_rust");
    check_build(Command::new(stage1()).arg("build").arg(&without).arg("-o").arg(&plain_exe).arg("--opt").arg("0").output().unwrap(), "building a program without sound");
    let plain = std::fs::read_to_string(plain_exe.with_extension("rs")).unwrap();
    assert!(plain.starts_with("// Generated by the Tessera compiler. Do not edit.
#![forbid(unsafe_code)]"), "a program without ui or audio keeps forbid");
    assert!(!plain.contains("fn t_play_sound(") && !plain.contains("t_sound_backend"), "the sound runtime leaked into a program that does not use it");
}

#[test]
fn stage1_only_programs_run_with_expected_output() {
    for path in tes_files("tests/stage1_run") {
        let exe = binary(&work_dir(), &path.file_stem().unwrap().to_string_lossy());
        check_build(Command::new(stage1()).arg("build").arg(&path).arg("-o").arg(&exe).arg("--opt").arg("0").output().unwrap(), "building a stage 1 test program");
        let out = Command::new(&exe).output().unwrap();
        assert_eq!(out.status.code(), Some(0), "{}", path.display());
        let expected = std::fs::read_to_string(path.with_extension("out")).unwrap();
        assert_eq!(String::from_utf8_lossy(&out.stdout), expected, "{}", path.display());
    }
}

#[test]
fn stage1_only_runtime_errors_stop_the_program_predictably() {
    let files = tes_files("tests/stage1_runtime_fail");
    assert!(files.len() >= 5);
    for path in files {
        let code = path.file_name().unwrap().to_string_lossy().split('-').next().unwrap().to_string();
        let exe = binary(&work_dir(), &format!("runtime_fail_{}", path.file_stem().unwrap().to_string_lossy()));
        check_build(Command::new(stage1()).arg("build").arg(&path).arg("-o").arg(&exe).arg("--opt").arg("0").output().unwrap(), "building a stage 1 runtime-error program");
        let out = Command::new(&exe).output().unwrap();
        let stderr = String::from_utf8_lossy(&out.stderr);
        assert_eq!(out.status.code(), Some(70), "{}: expected exit code 70\n{}", path.display(), stderr);
        assert!(stderr.contains(&format!("runtime error {}", code)), "{}: expected {} in:\n{}", path.display(), code, stderr);
        assert!(stderr.contains(" in function `"), "{}: missing location in:\n{}", path.display(), stderr);
        assert!(out.stdout.is_empty(), "{}: printed after the error", path.display());
    }
}

fn build_host_program(name: &str) -> PathBuf {
    let exe = binary(&work_dir(), &format!("host_{}", name));
    let source = root().join(format!("tests/stage1_host/{}.tes", name));
    check_build(Command::new(stage1()).arg("build").arg(&source).arg("-o").arg(&exe).arg("--opt").arg("1").output().unwrap(), "building a host access program");
    exe
}

#[test]
fn binary_files_are_read_and_written_as_values() {
    let exe = build_host_program("files");
    let output_path = work_dir().join("host_files_output.bin");
    let _ = std::fs::remove_file(&output_path);
    let out = Command::new(&exe).arg(root().join("tests/stage1_host/fixture.bin")).arg(&output_path).output().unwrap();
    assert_eq!(out.status.code(), Some(0), "{}", String::from_utf8_lossy(&out.stderr));
    // Expected values computed independently from the fixture: b"PWAD", i32 3, i32 -2, bytes 0..=255.
    assert_eq!(String::from_utf8_lossy(&out.stdout), concat!(
        "length 268 kind PWAD a 3 b -2 sum 33962 last 255\n",
        "missing: not found\n",
        "round trip identical, original unchanged\n",
        "write error: not found\n"));
    let mut expected = std::fs::read(root().join("tests/stage1_host/fixture.bin")).unwrap();
    expected[0] = 0;
    *expected.last_mut().unwrap() = 128;
    assert_eq!(std::fs::read(&output_path).unwrap(), expected);
}

#[test]
fn arguments_come_in_and_exit_codes_go_out() {
    let exe = build_host_program("exit_code");
    let out = Command::new(&exe).args(["3", "doom", "e1m1"]).output().unwrap();
    assert_eq!(out.status.code(), Some(3));
    assert_eq!(String::from_utf8_lossy(&out.stdout), "2 words: doom|e1m1\n");
    let usage = Command::new(&exe).output().unwrap();
    assert_eq!(usage.status.code(), Some(64));
    assert!(String::from_utf8_lossy(&usage.stderr).contains("usage:"));
    assert_eq!(Command::new(&exe).arg("0").output().unwrap().status.code(), Some(0));
}

#[test]
fn frame_pacing_keeps_35_frames_per_second() {
    let exe = build_host_program("pacing");
    let out = Command::new(&exe).output().unwrap();
    assert_eq!(out.status.code(), Some(0));
    let text = String::from_utf8_lossy(&out.stdout).to_string();
    let value = |label: &str| -> i64 {
        text.lines().find_map(|l| l.strip_prefix(label)).unwrap_or_else(|| panic!("no `{}` in {}", label, text)).trim().parse().unwrap()
    };
    // 35 paced frames take one second; 10 naive sleeps of 35 ms take at least 350 ms.
    let paced = value("paced");
    let naive = value("naive");
    assert!((995..=1100).contains(&paced), "35 paced frames took {} ms", paced);
    assert!((350..=500).contains(&naive), "10 sleeps of 35 ms took {} ms", naive);
}

#[test]
fn console_input_is_echoed_until_the_end() {
    use std::io::Write;
    let exe = build_host_program("echo");
    let mut child = Command::new(&exe).stdin(std::process::Stdio::piped()).stdout(std::process::Stdio::piped()).spawn().unwrap();
    child.stdin.take().unwrap().write_all(b"first\n\nthird with spaces\r\nlast").unwrap();
    let out = child.wait_with_output().unwrap();
    assert_eq!(out.status.code(), Some(0));
    assert_eq!(String::from_utf8_lossy(&out.stdout), "1: first\n2: \n3: third with spaces\n4: last\nend after 4 lines\n");
    let empty = Command::new(&exe).stdin(std::process::Stdio::null()).output().unwrap();
    assert_eq!(String::from_utf8_lossy(&empty.stdout), "end after 0 lines\n");
}

#[test]
fn standard_module_tests_pass() {
    let files = tes_files("tests/std");
    assert!(files.len() >= 5);
    for path in files {
        let exe = binary(&work_dir(), &format!("std_{}", path.file_stem().unwrap().to_string_lossy()));
        let out = Command::new(stage1()).arg("test").arg(&path).arg("-o").arg(&exe).output().unwrap();
        let stdout = String::from_utf8_lossy(&out.stdout);
        assert_eq!(out.status.code(), Some(0), "{}:\n{}{}", path.display(), stdout, String::from_utf8_lossy(&out.stderr));
        assert!(stdout.contains(" passed, 0 failed"), "{}:\n{}", path.display(), stdout);
    }
}

#[test]
fn stage1_builds_tesseradoom() {
    // The largest example program must keep compiling. With game data in examples/tesseradoom/WAD
    // (never committed, see its README) its milestone checks run as well.
    let dir = root().join("examples/tesseradoom");
    let exe = binary(&work_dir(), "tesseradoom");
    check_build(Command::new(stage1()).arg("build").arg(dir.join("main.tes")).arg("-o").arg(&exe).arg("--opt").arg("1").output().unwrap(), "building examples/tesseradoom");
    // Without arguments it opens the game's window, so the test asks for an unknown command.
    let usage = Command::new(&exe).arg("no-such-command").output().unwrap();
    assert_eq!(usage.status.code(), Some(64), "tesseradoom with an unknown command should print its usage");
    // run_checks.sh skips itself without the WAD or without Python 3. On Windows
    // it needs a POSIX shell (Git Bash); without one the checks are skipped.
    let script = dir.join("checks/run_checks.sh");
    let checks = if cfg!(windows) {
        match Command::new("sh").arg("--version").output() {
            Ok(out) if out.status.success() => Some(Command::new("sh").arg(&script).output().unwrap()),
            _ => None,
        }
    } else {
        Some(Command::new(&script).output().unwrap())
    };
    if let Some(checks) = checks {
        assert!(checks.status.success(), "tesseradoom milestone checks failed:\n{}", String::from_utf8_lossy(&checks.stdout));
    }
}

#[test]
fn stage1_only_errors_are_reported() {
    let files = tes_files("tests/stage1_fail");
    assert!(files.len() >= 10);
    for path in files {
        let code = path.file_name().unwrap().to_string_lossy().split('-').next().unwrap().to_string();
        let out = Command::new(stage1()).arg("check").arg("--json").arg(&path).output().unwrap();
        let json = String::from_utf8_lossy(&out.stdout);
        assert_eq!(out.status.code(), Some(1), "{}", path.display());
        assert!(json.contains(&format!("\"code\":\"{}\"", code)), "{}: expected {} in {}", path.display(), code, json);
    }
}

#[test]
fn web_application_runs_in_every_host() {
    let dir = work_dir();
    let exe = binary(&dir, "web_app");
    let db = dir.join("web_app.db");
    let _ = std::fs::remove_file(&db);
    let app = root().join("tests/web/app.tes");
    check_build(Command::new(stage1()).arg("build").arg(&app).arg("-o").arg(&exe).arg("--opt").arg("0").output().unwrap(), "building the web application");
    // A request reaches files only below the working directory unless TESSERA_FS_ROOT names another one (draft 0.28).
    let run = |args: &[&str]| Command::new(&exe).args(args).env("TESSERA_FS_ROOT", &dir).env("APP_DB", "web_app.db").output().unwrap();
    let text = |out: &std::process::Output| String::from_utf8_lossy(&out.stdout).to_string();

    let home = run(&["request", "GET", "/?name=<b>"]);
    assert!(text(&home).starts_with("HTTP/1.1 200") && text(&home).contains("&lt;b&gt;") && text(&home).contains("content-security-policy"), "{}", text(&home));
    let post = run(&["request", "POST", "/items", "-H", "content-type: application/x-www-form-urlencoded", "--body", "name=Ada"]);
    assert!(text(&post).starts_with("HTTP/1.1 303"), "{}", text(&post));
    let outside = Command::new(&exe).args(["request", "GET", "/items"]).env_remove("TESSERA_FS_ROOT").env("APP_DB", &db).output().unwrap();
    assert!(text(&outside).starts_with("HTTP/1.1 500") && String::from_utf8_lossy(&outside.stderr).contains("R016"), "an absolute path in a request must be refused by default: {}", text(&outside));
    let list = run(&["request", "GET", "/items"]);
    assert!(text(&list).contains("[{\"id\":\"1\",\"name\":\"Ada\"}]"), "{}", text(&list));
    let fail = run(&["request", "GET", "/fail"]);
    assert!(text(&fail).starts_with("HTTP/1.1 500") && String::from_utf8_lossy(&fail.stderr).contains("runtime error R003"), "{}", text(&fail));

    // CGI: the same executable, started by a web server with the request in the environment.
    let cgi = Command::new(&exe).env("GATEWAY_INTERFACE", "CGI/1.1").env("REQUEST_METHOD", "GET").env("REQUEST_URI", "/nope").output().unwrap();
    assert!(text(&cgi).starts_with("Status: 404"), "{}", text(&cgi));

    // `tessera1 test` runs the test declarations and reports failures with exit code 1.
    let passing = Command::new(stage1()).arg("test").arg(&app).arg("-o").arg(binary(&dir, "web_tests")).output().unwrap();
    assert_eq!(passing.status.code(), Some(0), "{}", text(&passing));
    assert!(text(&passing).contains("2 passed, 0 failed"), "{}", text(&passing));
    // The test host shows the headers the server would send: one with a line break in it is not sent.
    let echoed = run(&["request", "GET", "/echo?v=plain"]);
    assert!(text(&echoed).contains("x-echo: plain"), "{}", text(&echoed));
    let split = run(&["request", "GET", "/echo?v=a%0d%0aSet-Cookie:%20x=1"]);
    assert!(text(&split).starts_with("HTTP/1.1 200") && !text(&split).contains("x-echo") && !text(&split).to_lowercase().contains("set-cookie"), "{}", text(&split));

    let failing = Command::new(stage1()).arg("test").arg(root().join("tests/web/failing_test.tes")).arg("-o").arg(binary(&dir, "failing_tests")).output().unwrap();
    assert_eq!(failing.status.code(), Some(1), "{}", text(&failing));
    assert!(text(&failing).contains("1 passed, 1 failed") && text(&failing).contains("R019"), "{}", text(&failing));

    // The shared library for the nginx, Apache and IIS modules.
    let library = dir.join(format!("{}web_app{}", std::env::consts::DLL_PREFIX, std::env::consts::DLL_SUFFIX));
    check_build(Command::new(stage1()).arg("build").arg(&app).arg("--library").arg("-o").arg(&library).arg("--opt").arg("0").output().unwrap(), "building the web application as a library");
    assert!(library.exists());
    let build = dir.join(format!("{}.build", library.file_name().unwrap().to_string_lossy()));
    let adapter = std::fs::read_to_string(build.join("adapter.rs")).unwrap();
    let generated = std::fs::read_to_string(build.join("app.rs")).unwrap();
    assert!(adapter.contains("tessera_handle") && generated.starts_with("// Generated") && generated.contains("#![forbid(unsafe_code)]") && !generated.contains("unsafe {"));
}

// ---------- Model First Programming tools (spec section 20) ----------

fn run_stage1(args: &[&str], dir: &Path) -> std::process::Output {
    Command::new(stage1()).args(args).current_dir(dir).output().unwrap()
}

fn text(output: &std::process::Output) -> String {
    format!("{}{}", String::from_utf8_lossy(&output.stdout), String::from_utf8_lossy(&output.stderr))
}

/// Every `.tes` file under `dir` (recursively), except generated ones.
fn tes_files_deep(dir: &Path, out: &mut Vec<PathBuf>) {
    let mut entries: Vec<PathBuf> = std::fs::read_dir(dir).unwrap().map(|e| e.unwrap().path()).collect();
    entries.sort();
    for path in entries {
        if path.is_dir() {
            tes_files_deep(&path, out);
        } else if path.extension().map_or(false, |x| x == "tes") && !path.ends_with("runtime_text.tes") {
            out.push(path);
        }
    }
}

#[test]
fn canonical_text_and_json_tree_round_trip() {
    // Section 17.1: text -> tree -> text gives the canonical text, and the canonical text gives the same tree.
    let dir = work_dir().join("roundtrip");
    std::fs::create_dir_all(&dir).unwrap();
    let mut files = Vec::new();
    for d in ["stage1", "std", "examples", "tests", "tools"] {
        tes_files_deep(&root().join(d), &mut files);
    }
    let mut checked = 0;
    for path in files {
        let copy = dir.join("file.tes");
        std::fs::copy(&path, &copy).unwrap();
        let tree = Command::new(stage1()).arg("ast").arg(&path).output().unwrap();
        if !tree.status.success() {
            continue; // syntax errors on purpose
        }
        check_build(Command::new(stage1()).arg("format").arg(&copy).output().unwrap(), "format");
        let canonical = std::fs::read_to_string(&copy).unwrap();
        let tree_path = dir.join("file.json");
        std::fs::write(&tree_path, &tree.stdout).unwrap();
        let rendered = Command::new(stage1()).arg("render").arg(&tree_path).output().unwrap();
        assert!(rendered.status.success(), "{}: render failed: {}", path.display(), text(&rendered));
        assert_eq!(String::from_utf8_lossy(&rendered.stdout).trim_end(), canonical.trim_end(), "{}: rendering the tree differs from the canonical text", path.display());
        let again = Command::new(stage1()).arg("ast").arg(&copy).output().unwrap();
        assert_eq!(again.stdout, tree.stdout, "{}: the canonical text gives another tree", path.display());
        let check = Command::new(stage1()).arg("format").arg("--check").arg(&copy).output().unwrap();
        assert!(check.status.success(), "{}: the canonical form is not stable", path.display());
        checked += 1;
    }
    assert!(checked > 250, "only {} files checked", checked);
}

/// Draft 0.33: where two spellings mean the same, the canonical form has one.
#[test]
fn canonical_form_has_one_spelling() {
    let dir = work_dir().join("one_spelling");
    std::fs::create_dir_all(&dir).unwrap();
    let written = "enum Color {\nRed\nGreen\n}\n\nfn name(c: Color) -> Text {\nmatch c {\nColor.Red => \"red\"\n.Green => \"green\"\n}\n}\n\nfn double(n: Int) -> Int {\nreturn n * 2\n}\n\nfn sum(a: Int, b: Int) -> Int {\nlet total = a + b\nreturn total\n}\n\nfn main() -> Unit uses io {\nprint(name(.Red))\n}\n";
    let canonical = "enum Color {\nRed\nGreen\n}\n\nfn name(c: Color) -> Text = match c {\n.Red => \"red\"\n.Green => \"green\"\n}\n\nfn double(n: Int) -> Int = n * 2\n\nfn sum(a: Int, b: Int) -> Int {\nlet total = a + b\ntotal\n}\n\nfn main() -> Unit uses io = print(name(.Red))\n";
    std::fs::write(dir.join("a.tes"), written).unwrap();
    check_build(run_stage1(&["format", "a.tes"], &dir), "format");
    assert_eq!(std::fs::read_to_string(dir.join("a.tes")).unwrap(), canonical);
    std::fs::write(dir.join("b.tes"), written).unwrap();
    let first = run_stage1(&["ast", "a.tes"], &dir);
    let second = run_stage1(&["ast", "b.tes"], &dir);
    assert!(first.status.success() && first.stdout == second.stdout, "both spellings give one tree");
}

#[test]
fn programs_build_from_a_json_tree() {
    let dir = work_dir().join("from_tree");
    std::fs::create_dir_all(&dir).unwrap();
    let tree = Command::new(stage1()).arg("ast").arg(stage1_spelling(&root().join("tests/run/semantics.tes"))).output().unwrap();
    check_build(tree.clone(), "ast");
    let tree_path = dir.join("semantics.json");
    std::fs::write(&tree_path, &tree.stdout).unwrap();
    let exe = binary(&dir, "semantics");
    check_build(Command::new(stage1()).arg("build").arg(&tree_path).arg("-o").arg(&dir.join("semantics")).output().unwrap(), "build from a tree");
    let run = Command::new(&exe).current_dir(&dir).output().unwrap();
    let expected = std::fs::read_to_string(root().join("tests/run/semantics.out")).unwrap();
    assert_eq!(String::from_utf8_lossy(&run.stdout).replace("\r\n", "\n"), expected.replace("\r\n", "\n"));
    let bad = Command::new(stage1()).arg("check").arg("--json").arg(root().join("tests/mfp/bad_tree.json")).output().unwrap();
    assert!(text(&bad).contains("\"code\":\"E0701\"") && text(&bad).contains("items[0].body"), "{}", text(&bad));
}

fn fresh_app(name: &str) -> PathBuf {
    let dir = work_dir().join(name);
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(dir.join("geometry")).unwrap();
    std::fs::copy(root().join("tests/mfp/app/main.tes"), dir.join("main.tes")).unwrap();
    std::fs::copy(root().join("tests/mfp/app/geometry/shapes.tes"), dir.join("geometry/shapes.tes")).unwrap();
    dir
}

#[test]
fn edit_operations_change_the_tree_and_keep_the_program_valid() {
    let dir = fresh_app("edit_ok");
    let ops = r#"[
{"op":"rename_symbol","file":"geometry/shapes.tes","from":"area","to":"surface"},
{"op":"rename_symbol","file":"geometry/shapes.tes","from":"Shape.Square","to":"Box"},
{"op":"rename_symbol","file":"geometry/shapes.tes","from":"Point.x","to":"left"},
{"op":"rename_symbol","fn":"main","from":"total","to":"sum"},
{"op":"add_item","file":"geometry/shapes.tes","after":"Shape","source":"// Perimeter in whole units.\npub fn perimeter(shape: Shape) -> Int {\nmatch shape {\n.Circle(r) => 6 * r\n.Box(side) => 4 * side\n}\n}"},
{"op":"insert_stmt_after","fn":"main","anchor":"set sum += shapes.surface(s)","source":"set sum += shapes.perimeter(s)"},
{"op":"replace_stmt","fn":"main","anchor":"print(to_text(p.left))","source":"print(\"left \\(p.left)\")"},
{"op":"set_effect","file":"geometry/shapes.tes","fn":"area_unused","uses":[]}
]"#;
    // The last operation names a missing function: the whole batch is refused and nothing is written.
    std::fs::write(dir.join("ops.json"), ops).unwrap();
    let before = std::fs::read_to_string(dir.join("main.tes")).unwrap();
    let refused = run_stage1(&["edit", "main.tes", "--ops", "ops.json", "--json"], &dir);
    assert_eq!(refused.status.code(), Some(1));
    assert!(text(&refused).contains("\"code\":\"E0704\""), "{}", text(&refused));
    assert_eq!(std::fs::read_to_string(dir.join("main.tes")).unwrap(), before);

    let ops = ops.replace(",\n{\"op\":\"set_effect\",\"file\":\"geometry/shapes.tes\",\"fn\":\"area_unused\",\"uses\":[]}", "");
    std::fs::write(dir.join("ops.json"), ops).unwrap();
    let applied = run_stage1(&["edit", "main.tes", "--ops", "ops.json"], &dir);
    assert!(applied.status.success(), "{}", text(&applied));
    let main = std::fs::read_to_string(dir.join("main.tes")).unwrap();
    let shapes = std::fs::read_to_string(dir.join("geometry/shapes.tes")).unwrap();
    for wanted in ["// Sum them.\nvar sum = 0", "set sum += shapes.surface(s)\nset sum += shapes.perimeter(s)", ".Box(3)", "shapes.Point { left: 1, y: 2 }", "print(\"left \\(p.left)\")"] {
        assert!(main.contains(wanted), "main.tes lacks {:?}:\n{}", wanted, main);
    }
    for wanted in ["left: Int", "Box(side: Int)", ".Box(side) => side * side", "// Perimeter in whole units.\npub fn perimeter", "// Area in whole units.\npub fn surface"] {
        assert!(shapes.contains(wanted), "shapes.tes lacks {:?}:\n{}", wanted, shapes);
    }
    let run = run_stage1(&["check", "main.tes"], &dir);
    assert!(run.status.success(), "{}", text(&run));
}

#[test]
fn edit_operations_report_each_problem() {
    let dir = fresh_app("edit_errors");
    let cases = [
        (r#"{"op":"frobnicate"}"#, "E0702"),
        (r#"{"op":"set_effect","fn":"main"}"#, "E0702"),
        (r#"{"op":"add_fn","file":"nowhere.tes","source":"fn f() -> Int = 1"}"#, "E0703"),
        (r#"{"op":"insert_stmt_after","fn":"main","anchor":"let q = 1","source":"print(\"x\")"}"#, "E0704"),
        (r#"{"op":"add_fn","source":"fn main() -> Unit uses io = print(\"x\")"}"#, "E0705"),
        (r#"{"op":"add_fn","source":"fn broken( -> Int = 1"}"#, "E0706"),
        (r#"{"op":"add_match_arm","file":"geometry/shapes.tes","fn":"area","match":"shape","arm":".Circle(r) => r"}"#, "E0510"),
    ];
    let before = std::fs::read_to_string(dir.join("main.tes")).unwrap();
    for (op, code) in cases {
        let out = run_stage1(&["edit", "main.tes", "--op", op, "--json"], &dir);
        assert_eq!(out.status.code(), Some(1), "{}: {}", op, text(&out));
        assert!(text(&out).contains(&format!("\"code\":\"{}\"", code)), "{}: expected {} in {}", op, code, text(&out));
    }
    assert_eq!(std::fs::read_to_string(dir.join("main.tes")).unwrap(), before, "a refused operation changed a file");
}

/// A scope names a place: a link inside an allowed directory that leads out of it is outside (R016).
#[cfg(unix)]
#[test]
fn a_link_does_not_lead_out_of_a_scope() {
    let exe = build_host_program("scope_link");
    let dir = work_dir().join("scope_link");
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(dir.join("data/sub")).unwrap();
    std::fs::write(dir.join("data/a.txt"), "inside\n").unwrap();
    std::fs::write(dir.join("secret.txt"), "outside\n").unwrap();
    std::os::unix::fs::symlink("../secret.txt", dir.join("data/link.txt")).unwrap();
    std::os::unix::fs::symlink("a.txt", dir.join("data/same.txt")).unwrap();
    let run = |path: &str| Command::new(&exe).arg(path).current_dir(&dir).output().unwrap();
    assert_eq!(String::from_utf8_lossy(&run("data/a.txt").stdout), "inside\n");
    assert_eq!(String::from_utf8_lossy(&run("data/same.txt").stdout), "inside\n");
    assert_eq!(String::from_utf8_lossy(&run("data/sub/none.txt").stdout), "no file\n");
    let out = run("data/link.txt");
    assert_eq!(out.status.code(), Some(70));
    assert!(String::from_utf8_lossy(&out.stderr).contains("runtime error R016") && out.stdout.is_empty(), "{}", String::from_utf8_lossy(&out.stderr));
}

/// Forms carried over from other languages: the first line of each program names a piece of the
/// `help:` line the compiler must give (spec section 13).
#[test]
fn foreign_forms_get_a_help_line() {
    let files = tes_files("tests/stage1_help");
    assert!(files.len() >= 50);
    for path in files {
        let source = std::fs::read_to_string(&path).unwrap();
        let wanted = source.lines().next().unwrap().strip_prefix("// help: ").expect("first line is `// help: ...`").to_string();
        let out = Command::new(stage1()).arg("check").arg(&path).output().unwrap();
        let report = String::from_utf8_lossy(&out.stderr).to_string();
        assert_eq!(out.status.code(), Some(1), "{}", path.display());
        assert!(report.lines().any(|l| l.trim_start().starts_with("help:") && l.contains(&wanted)), "{}: no help with {:?} in\n{}", path.display(), wanted, report);
    }
}

/// Every error of every program that must not compile says what to write instead (draft 0.32).
#[test]
fn every_error_has_a_help_line() {
    let mut files = tes_files("tests/stage1_fail");
    files.extend(tes_files("tests/stage1_help"));
    assert!(files.len() >= 140);
    for path in files {
        let out = Command::new(stage1()).arg("check").arg(&path).output().unwrap();
        let report = String::from_utf8_lossy(&out.stderr).to_string();
        let errors = report.lines().filter(|l| l.starts_with("error[")).count();
        let helps = report.lines().filter(|l| l.starts_with("help:")).count();
        assert!(errors > 0 && helps == errors, "{}: {} error(s), {} help line(s)\n{}", path.display(), errors, helps, report);
    }
}

/// `xs.push(2)` has no fix that is certainly right: `append(xs, 2)` as a statement would be made
/// to compile by the next fix (`let _ = ...`) and would silently add nothing.
#[test]
fn fix_does_not_turn_a_push_into_a_discarded_value() {
    let dir = work_dir().join("fix_push");
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::copy(root().join("tests/stage1_help/push-on-a-list.tes"), dir.join("push.tes")).unwrap();
    let out = run_stage1(&["fix", "push.tes"], &dir);
    assert_eq!(out.status.code(), Some(1), "{}", text(&out));
    let fixed = std::fs::read_to_string(dir.join("push.tes")).unwrap();
    assert!(!fixed.contains("append") && !fixed.contains("let _"), "{}", fixed);
}

#[test]
fn fix_applies_the_machine_applicable_fixes() {
    let dir = work_dir().join("fix");
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::copy(root().join("tests/mfp/fix/broken.tes"), dir.join("broken.tes")).unwrap();
    let report = run_stage1(&["check", "--json", "broken.tes"], &dir);
    let json = String::from_utf8_lossy(&report.stdout);
    assert!(json.contains("\"fixes\":[{\"message\":") && json.contains("\"expected\":\"Option[Int]\""), "{}", json);
    let out = run_stage1(&["fix", "broken.tes"], &dir);
    assert_eq!(out.status.code(), Some(1), "{}", text(&out));
    assert!(text(&out).contains("E0209") && text(&out).contains("1 error(s) left"), "{}", text(&out));
    let fixed = std::fs::read_to_string(dir.join("broken.tes")).unwrap();
    let expected = std::fs::read_to_string(root().join("tests/mfp/fix/broken.fixed")).unwrap();
    assert_eq!(fixed.replace("\r\n", "\n"), expected.replace("\r\n", "\n"));
}

fn python3() -> Option<String> {
    for name in ["python3", "python"] {
        if let Ok(out) = Command::new(name).arg("--version").output() {
            if out.status.success() && String::from_utf8_lossy(&out.stdout).starts_with("Python 3") {
                return Some(name.to_string());
            }
        }
    }
    None
}

#[test]
fn exported_grammars_accept_the_canonical_files() {
    let Some(python) = python3() else {
        eprintln!("skipped: no Python 3");
        return;
    };
    let out = Command::new(python).arg(root().join("harness/tools/check_grammar.py")).arg("--compiler").arg(stage1()).current_dir(root()).output().unwrap();
    assert!(out.status.success(), "{}", text(&out));
}

/// Spec section 21: `interpret` runs a program as its compiled form does — the same standard output,
/// standard error (runtime errors with their locations) and exit code — for every test program whose
/// `main` uses only the effects the interpreter offers. Programs with other effects are skipped
/// (E0707); so is `record_moves.tes`, which times 100,000 in-place updates of a list of a million
/// elements that the interpreter copies (section 19).
#[test]
fn interpreter_matches_compiled_programs() {
    let mut files = Vec::new();
    for dir in ["tests/run", "tests/stage1_run", "examples/valid", "tests/runtime_fail", "tests/stage1_runtime_fail", "tests/interpret", "tests/interpret/fail"] {
        files.extend(tes_files(dir));
    }
    files.push(root().join("tests/modules/run/main.tes"));
    let mut compared = 0;
    for path in files {
        if path.file_name().unwrap() == "record_moves.tes" || stage1_spelling(&path) != path {
            continue;
        }
        let relative = path.strip_prefix(root()).unwrap().to_path_buf();
        let interpreted = Command::new(stage1()).arg("interpret").arg(&relative).current_dir(root()).output().unwrap();
        let interpreted_err = String::from_utf8_lossy(&interpreted.stderr).to_string();
        if interpreted_err.contains("error[E0707]") {
            continue;
        }
        let name = relative.to_string_lossy().replace(['/', '\\', '.'], "_");
        let exe = binary(&work_dir(), &format!("interpret_{}", name));
        check_build(Command::new(stage1()).arg("build").arg(&relative).arg("-o").arg(&exe).arg("--opt").arg("0").current_dir(root()).output().unwrap(), "building a program to compare with the interpreter");
        let compiled = Command::new(&exe).current_dir(root()).output().unwrap();
        assert_eq!(interpreted.status.code(), compiled.status.code(), "{}: exit code\n{}", relative.display(), interpreted_err);
        assert_eq!(String::from_utf8_lossy(&interpreted.stdout), String::from_utf8_lossy(&compiled.stdout), "{}: standard output", relative.display());
        assert_eq!(interpreted_err, String::from_utf8_lossy(&compiled.stderr), "{}: standard error", relative.display());
        let expected = path.with_extension("out");
        if expected.exists() {
            assert_eq!(String::from_utf8_lossy(&interpreted.stdout), std::fs::read_to_string(&expected).unwrap(), "{}: expected output", relative.display());
        }
        compared += 1;
    }
    assert!(compared >= 60, "only {} programs compared", compared);
}

/// E0707: `interpret` refuses a program whose `main` uses an effect outside io, env, time, random and
/// log, before running any of it, and says what to do instead. A program's arguments follow `--`.
#[test]
fn interpreter_refuses_other_effects() {
    let files = tes_files("tests/interpret/refused");
    assert!(files.len() >= 2);
    for path in files {
        let out = Command::new(stage1()).arg("interpret").arg(&path).output().unwrap();
        let stderr = String::from_utf8_lossy(&out.stderr);
        assert_eq!(out.status.code(), Some(1), "{}\n{}", path.display(), stderr);
        assert!(stderr.contains("error[E0707]") && stderr.contains("help: ") && (stderr.contains("tessera1 build") || stderr.contains("tessera.js")), "{}:\n{}", path.display(), stderr);
        assert!(out.stdout.is_empty(), "{}: ran anyway", path.display());
    }
    let dir = work_dir().join("interpret_args");
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("main.tes"), "fn main() -> Unit uses io, args {\nprint(join(args(), \"+\"))\nexit(3)\n}\n").unwrap();
    let out = run_stage1(&["interpret", "main.tes", "--", "a", "-o", "c"], &dir);
    assert_eq!(out.status.code(), Some(3), "{}", text(&out));
    assert_eq!(String::from_utf8_lossy(&out.stdout), "a+-o+c\n");
}

/// Spec section 21.3: the compiler builds itself as WebAssembly and browser/tessera.js runs programs
/// with it in headless Chrome (browser/test/test.html). Skipped without the wasm32-unknown-unknown
/// target or Chrome.
#[test]
fn browser_library_runs_programs() {
    let targets = Command::new("rustup").args(["target", "list", "--installed"]).output();
    let has_target = targets.map(|o| String::from_utf8_lossy(&o.stdout).lines().any(|l| l.trim() == "wasm32-unknown-unknown")).unwrap_or(false);
    let has_chrome = ["google-chrome", "chromium", "chromium-browser"].iter().any(|c| Command::new(c).arg("--version").output().is_ok());
    if !has_target || !has_chrome || cfg!(windows) {
        eprintln!("skipped: needs the wasm32-unknown-unknown target and Chrome");
        return;
    }
    let wasm = root().join("browser/tessera.wasm");
    check_build(Command::new(stage1()).arg("build").arg(stage1_entry()).arg("--wasm").arg("-o").arg(&wasm).output().unwrap(), "building the compiler as WebAssembly");
    let _ = std::fs::remove_dir_all(root().join("browser/tessera.wasm.build"));
    let out = Command::new("sh").arg(root().join("browser/test/run.sh")).env("TESSERA_TEST_PORT", "8791").output().unwrap();
    assert!(out.status.success(), "{}", text(&out));
}
