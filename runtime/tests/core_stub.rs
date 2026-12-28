#![forbid(unsafe_code)]
#![allow(unused, dead_code, non_snake_case, non_camel_case_types, unreachable_code, unreachable_patterns, unused_parens, unused_braces, redundant_semicolons, while_true, clippy::all)]

// Test stub of the core.rs items that runtime/web.rs relies on.

use std::io::Write;
use std::rc::Rc;

#[derive(Debug, Clone)]
pub struct TFailure { pub code: String, pub message: String, pub location: String }
#[derive(Debug, Clone)]
pub struct TExit { pub code: i32 }

fn t_fail(code: &str, message: String, location: &str) -> ! {
    std::panic::panic_any(TFailure { code: code.to_string(), message, location: location.to_string() })
}
fn t_limits_begin(stack_bytes: usize, time_limit_ms: u64, memory_limit_bytes: u64) {}
fn t_install_panic_hook() {
    let previous = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        if info.payload().is::<TFailure>() || info.payload().is::<TExit>() { return; }
        previous(info)
    }));
}
// The scopes the entry function gives its effects, as in `uses net("api.example.org")` (draft 0.29): the generated `main` or
// `handle` records them when it starts, and the file, network and environment functions refuse what lies outside them.
static T_SCOPES: std::sync::Mutex<Vec<(&'static str, &'static [&'static str])>> = std::sync::Mutex::new(Vec::new());
fn t_scope(kind: &'static str, values: &'static [&'static str]) {
    let mut scopes = T_SCOPES.lock().unwrap_or_else(|e| e.into_inner());
    if !scopes.iter().any(|(k, _)| *k == kind) { scopes.push((kind, values)); }
}
fn t_scope_of(kind: &str) -> Option<&'static [&'static str]> {
    T_SCOPES.lock().unwrap_or_else(|e| e.into_inner()).iter().find(|(k, _)| *k == kind).map(|(_, v)| *v)
}
thread_local! { static T_IN_REQUEST: std::cell::Cell<bool> = std::cell::Cell::new(false); }
fn t_request_begin() { T_IN_REQUEST.with(|r| r.set(true)); }
fn t_in_request() -> bool { T_IN_REQUEST.with(|r| r.get()) }
// Same semantics as core.rs: paths are relative to TESSERA_FS_ROOT; absolute paths, `..` and symlinks leading outside are refused.
fn t_check_path(path: &str, loc: &str) -> std::path::PathBuf { t_check_path_for("", path, loc) }
// `kind` is `read` or `write` for the file functions, whose scope then applies too, and empty for a database file.
fn t_check_path_for(kind: &str, path: &str, loc: &str) -> std::path::PathBuf {
    let scope = t_scope_of(kind);
    let root = match std::env::var_os("TESSERA_FS_ROOT") {
        Some(r) if r == "*" => if scope.is_some() { std::path::PathBuf::from(".") } else { return std::path::PathBuf::from(path) },
        Some(r) if !r.is_empty() => std::path::PathBuf::from(r),
        _ => if t_in_request() || scope.is_some() { std::path::PathBuf::from(".") } else { return std::path::PathBuf::from(path) },
    };
    let relative = std::path::Path::new(path);
    let plain = relative.components().all(|c| matches!(c, std::path::Component::Normal(_) | std::path::Component::CurDir));
    if !plain { t_fail("R016", format!("path `{}` is outside the allowed directory", path), loc) }
    let mut matched: Vec<String> = Vec::new();
    if let Some(directories) = &scope {
        let names = |p: &std::path::Path| -> Vec<std::ffi::OsString> { p.components().filter_map(|c| match c { std::path::Component::Normal(n) => Some(n.to_os_string()), _ => None }).collect() };
        let wanted = names(relative);
        matched = directories.iter().filter(|d| wanted.starts_with(&names(std::path::Path::new(d)))).map(|d| d.to_string()).collect();
        let inside = !matched.is_empty();
        if !inside { t_fail("R016", format!("path `{}` is outside the directories that `{}` in the program's signature allows", path, kind), loc) }
    }
    let full = root.join(relative);
    if let Ok(canonical_root) = root.canonicalize() {
        if let Some(existing) = full.ancestors().find(|a| a.exists()) {
            if let Ok(real) = existing.canonicalize() {
                if !real.starts_with(&canonical_root) { t_fail("R016", format!("path `{}` is outside the allowed directory", path), loc) }
                // A scope is a place, not a spelling: a link inside an allowed directory that leads out of
                // it is outside. A directory of the scope that does not exist yet has nothing to lead out.
                if scope.is_some() {
                    let inside = matched.iter().any(|d| match root.join(d).canonicalize() { Ok(allowed) => real.starts_with(&allowed), Err(_) => true });
                    if !inside { t_fail("R016", format!("path `{}` leads outside the directories that `{}` in the program's signature allows", path, kind), loc) }
                }
            }
        }
    }
    full
}
fn t_text(s: &str) -> Rc<String> { Rc::new(s.to_string()) }
