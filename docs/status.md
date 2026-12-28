# Toolchain status

Step S0.1 of the DOOM roadmap. Baseline taken on 2026-11-10 on the working tree at commit `8938862` (language draft 0.13, with the uncommitted draft 0.13 changes to `language-design.md`), rustc 1.99.1, Linux x86-64.

## Build

`./build.sh` succeeds: stage 0 (Rust), runtime embedding, the bootstrap compiler from the seed `bootstrap/tessera1.rs`, stage 1, the self-hosting check (stage 1 rebuilds itself to a byte-identical fixpoint) and `tools/xsend`.

## Test suite

`cd compiler && cargo test --release`: **18 passed, 0 failed** (about 75 seconds; `stage1_is_self_hosting` takes most of it).

| Test | Covers | Result |
|---|---|---|
| `suite::invalid_programs_report_the_expected_error` | 42 programs in `tests/compile_fail` (stage 0) | pass |
| `suite::notes_are_exported` | `notes` JSON export | pass |
| `suite::generated_rust_is_deterministic_and_forbids_unsafe` | byte-identical output, `#![forbid(unsafe_code)]` | pass |
| `suite::compiler_cli_exit_codes` | exit codes 0/1/2 | pass |
| `suite::fuzz_front_end_never_panics` | mutated sources | pass |
| `suite::multi_file_program_shares_one_namespace` | `tests/multi_file` | pass |
| `suite::programs_run_with_expected_output` | `tests/run`, `examples/valid` | pass |
| `suite::runtime_errors_stop_the_program_predictably` | 6 programs in `tests/runtime_fail` | pass |
| `stage1::stage0_and_stage1_programs_behave_identically` | shared programs, same output, messages and exit code | pass |
| `stage1::stage1_reports_the_same_error_codes` | `tests/compile_fail` through stage 1 | pass |
| `stage1::stage1_is_self_hosting` | stage 1 compiles itself | pass |
| `stage1::modules_compile_and_run` | `tests/modules/run` | pass |
| `stage1::module_errors_are_reported` | 13 cases in `tests/modules/fail` | pass |
| `stage1::embedded_runtime_is_up_to_date` | `stage1/runtime_text.tes` matches `runtime/` and `std/` | pass |
| `stage1::stage1_builds_the_graphical_tic_tac_toe` | `ui` effect | pass |
| `stage1::stage1_only_programs_run_with_expected_output` | 8 programs in `tests/stage1_run` | pass |
| `stage1::stage1_only_errors_are_reported` | 48 programs in `tests/stage1_fail` | pass |
| `stage1::web_application_runs_in_every_host` | `tests/web` (CGI, server, nginx/Apache hosts, `test` declarations) | pass |

Failing tests: none.

## Examples

Built with `bin/tessera1 build`:

| File | Builds | Runs | Notes |
|---|---|---|---|
| `examples/valid/calculator.tes` | yes | yes, exit 0 | output matches `calculator.out` |
| `examples/valid/receipt.tes` | yes | yes, exit 0 | output matches `receipt.out` |
| `examples/runtime/R001-out-of-bounds.tes` | yes | exit 70, R001 | as intended |
| `examples/invalid/E0204-shadowing.tes` | no, E0204 | — | as intended |
| `examples/invalid/E0301-undeclared-effect.tes` | no, E0301 | — | as intended |
| `examples/invalid/E0401-detached-note.tes` | no, E0401 | — | as intended |
| `examples/invalid/E0503-implicit-conversion.tes` | no, E0503 | — | as intended |
| `examples/tictactoe/tictactoe.tes` | yes | not run here (opens a window); built by the test suite | — |

## Formatting

`bin/tessera1 format --check` over `examples/`, `std/`, `stage1/` and `tools/`: no file would change.

## Notes for the roadmap

The roadmap's "Starting point" was written from draft 0.2. The repository is at draft 0.13, which already has most of Phase 1: `return`/`break`/`continue` (E0210), records with `with`, enums with exhaustive `match`, `Bytes`, `Result` with `try`, and modules. Phase 1 therefore only adds what is missing; see `language-design.md` section 3, draft 0.14.

## After Phase 1 (draft 0.14)

`./build.sh` (fixpoint reached) and `cargo test --release`: **19 passed, 0 failed**. The new test `stage1::stage1_only_runtime_errors_stop_the_program_predictably` runs the programs in `tests/stage1_runtime_fail`.

| Roadmap step | State | Tests |
|---|---|---|
| S1.1 Early exit | Existed (draft 0.3, E0210) | `tests/run/semantics.tes`, `tests/stage1_run/doom_core.tes` (early return from nested loops, `break` in nested loops, `continue` in `while`), `E0210-*`, `E0501-return-wrong-type` |
| S1.2 Records | Existed | `doom_core.tes` (nested records), `E0511-missing-field`, `E0511-duplicate-field`, `E0209-unknown-field-in-literal` |
| S1.3 Mutable record fields | **Added**: `set r.field = v` on a `var` | `set_places.tes`, `E0205-set-field-of-let`, `E0209-set-unknown-field`, `E0501-set-field-wrong-type`, `E0512-set-field-of-enum` |
| S1.4 Enums and `match` | Existed | `doom_core.tes`, `E0509-*` |
| S1.5 Mutable arrays | **Added** as `set xs[i] = v` on lists and `Bytes`, plus `repeat(list, n)`; no separate `Array[T]` (spec section 3) | `set_places.tes` (320x200 frame buffer filled and read back, checksum checked against Python), `R001-set-*`, `R018-set-byte-value`, `E0205-set-element-of-*`, `E0507-set-*` |
| S1.6 Bytes and bit operations | `Bytes` existed (`length`, `b[i]`, `slice`); **added** `bit_and`, `bit_or`, `bit_xor`, `shift_left`, `shift_right` | `doom_core.tes` (values checked against Python), `R020-shift-*`, `R002-shift-left-overflow` |
| S1.7 Recoverable errors | Existed (`Result`, `try`, draft 0.7) | `doom_core.tes`, `result_and_try.tes`, `E0508-unhandled-result`, `E0515`-`E0517` |
| S1.8 Modules | Existed (draft 0.5) | `tests/modules/` (two-file program, `E0603-cycle`) |
| S1.9 Generics | Not done (optional); still deferred in spec section 18 | — |
| S1.10 Overflow review | **Documented** in spec section 7.6 | `doom_core.tes` (products and quotients at ±2^31), `R002-fixed-mul-out-of-range` |

Performance: writing all 64,000 elements of a frame buffer 100 times takes about 11 ms (`--opt 3`).

## After Phase 2 (draft 0.15)

`cargo test --release`: **23 passed, 0 failed**. Programs and fixture in `tests/stage1_host/`.

| Roadmap step | State | Test |
|---|---|---|
| S2.1 `fs` read | **Added** `read_bytes(path) -> Result[Bytes, FileError]` (`read_file` already existed for text and stops with R006; `FileError` instead of `Text` matches `read_text`) | `binary_files_are_read_and_written_as_values`: a 268-byte fixture (`PWAD`, two little-endian `i32`, bytes 0 to 255) decodes to the values written by Python; a missing file gives `.Error(.NotFound)` |
| S2.2 `fs` write | **Added** `write_bytes(path, data) -> Result[Unit, FileError]` | same test: the written file is byte-identical to the changed buffer; writing into a missing directory gives an error value. `E0301-read-bytes-needs-fs`, `E0501-write-bytes-text`, `E0508-write-bytes-result-ignored` |
| S2.3 `env` | Existed (`args()`, `exit`, `exit_with`); `main` keeps no parameters (spec 9.3) | `arguments_come_in_and_exit_codes_go_out`: exit codes 3, 64 and 0 reach the shell |
| S2.4 `time` | Existed (`monotonic`, `sleep`, milliseconds) | `frame_pacing_keeps_35_frames_per_second`: 35 frames paced from the start time take 995 to 1,100 ms (measured: 1,001); 10 naive `sleep(35)` take 350 to 500 ms |
| S2.5 Console input | Existed (`read_line() -> Option[Text] uses io`) | `console_input_is_echoed_until_the_end`: empty lines, `\r\n`, a last line without a line break, and empty input |

The pacing test measures wall-clock time, so a heavily loaded machine could push it over its upper bounds.

## After Phase 3 (draft 0.16)

`cargo test --release`: **24 passed, 0 failed**. Module tests in `tests/std/` use `test` declarations and run through `tessera1 test`.

| Roadmap step | State | Check |
|---|---|---|
| S3.1 Clean up `std/` | Nothing to fix (see `std-audit.md`). `build.sh` and the runtime test now embed every file in `std/`, so a new module needs only a line in `stage1/main.tes` | all nine modules compile and are tested |
| S3.2 `std/bytes` | **Added**, plus `read_i16_le` (sign extension cannot use `shift_left`) | `tests/std/bytes_test.tes`: expected values from Python's `struct` for edge patterns (0, -1, ±2^15, ±2^31, unaligned) |
| S3.3 `std/fixed` | **Added**. `to_int` is called `floor_int` because `to_int` is the built-in for `Decimal` | All 168,678 entries of tables with 1, 3, 7, 360, 8192, 10240 and 65536 entries are within 0.5003 units of Python's `math.sin`/`math.cos`; `tests/std/fixed_test.tes` checks sample angles within one unit, exact quadrant values and the ±2^31 products |
| S3.4 `std/math` | **Added** | `tests/std/math_test.tes`: zero, negatives, `Int` limits, `isqrt` of 2^63 - 1 and of every value below 2000; R002/R010 cases |
| S3.5 `std/wad` | **Not a standard module** (game-specific; belongs to the DOOM port) | — |
| S3.6 `std/palette` | **Added** as a generic 768-byte RGB palette reader; `PLAYPAL` is that format | entries 0, 1 and 255 of a synthetic palette match Python |
| S3.7 `std/ppm` | **Added** as a pure `encode`; write with `write_bytes` | a 3 x 2 image is byte-identical to one built in Python; a 320 x 200 frame opened with ImageMagick (`identify`: PPM 320x200 8-bit sRGB) and showed the expected gradient and sine wave |
| S3.8 `std/text` | **No module**: `pad_left`, `pad_right`, `parse_int`, `split` are built-ins | `tests/std/text_builtins_test.tes`: empty input, negative and invalid numbers, `Int` limits |

## Draft 0.18 and Tesseradoom (Phase 4)

`./build.sh` (fixpoint reached) and `cargo test --release`: **25 passed, 0 failed**, including `stage1::stage1_builds_tesseradoom`, which also runs `examples/tesseradoom/checks/run_checks.sh` when `WAD/freedoom1.wad` is present.

Language changes made for the port (spec draft 0.18): `draw_pixels`, `poll_event` and `WindowEvent.KeyUp` (decision D1); `set x = f(x)` moves records and enums; `var copy = parameter` takes a parameter used only there. The milestone status is in `examples/tesseradoom/README.md`: M1 to M8 done and checked (M5 by eye), M9 playback only.

## Draft 0.21: Windows

`./build.sh` and `cd compiler && cargo test --release` on Windows 10 (19045), rustc 1.99.1 x86_64-pc-windows-msvc, in Git Bash. Everything below was measured on that machine; Linux is unaffected (the `ui` and `audio` backends are chosen with `#[cfg]`, and nothing outside them changed).

| | Result |
|---|---|
| `./build.sh` | stage 0, runtime embedding, the bootstrap compiler from the seed, stage 1, the self-hosting fixpoint and `tools/xsend` all succeed |
| `cargo test --release --no-fail-fast` | **8 + 18 passed, 0 failed** (`suite` and `stage1`; the new test is `audio_programs_carry_the_sound_runtime`) |
| `examples/tesseradoom/checks/run_checks.sh` | 16 of 16 checks pass against `freedoom1.wad`, including M1 and M2 against Python and saving/loading |
| `runtime/tests/run_web_tests.sh` | 26 of 27 unit tests and all 7 end-to-end checks pass. The one failure is not Windows: sqlite 3.54 writes the REAL value `3.0` as `3` in `.mode json`, where the test expects `3.0`. The same happens on Linux with that sqlite; `runtime/web.rs` only passes on what sqlite says a value is |
| `harness/harness.py dry-run --variants baseline` | 21 of 21 reference solutions compile and pass |
| Linux is unaffected | The generated Rust for a console program, a program with `audio`, the compiler itself, Tesseradoom (`ui` and `audio`) and a web application all type-check for `x86_64-unknown-linux-gnu` (`rustc --target ... --emit=metadata`), with `forbid(unsafe_code)` in force on that target |

What had to change, and why:

| Area | Change |
|---|---|
| Line endings | `.gitattributes` normalises every text file to LF. The lexer rejects a carriage return (E0101), so a checkout with `core.autocrlf=true` did not even build the compiler. |
| `ui` | New `runtime/win32.rs`: a native window drawn with GDI, with the same functions, the same off-screen buffer and the same event and key names as the X11 client. `runtime/ui.rs` is unchanged apart from `pub` on the functions the generated module re-exports. |
| `audio` | The mixer moved from `runtime/extra.rs` to `runtime/audio.rs`, which is only embedded in a program that uses `audio`, and its sink is now pluggable: a player process on unix, `runtime/winmm.rs` (waveOut) on Windows, which has no such player. |
| Unsafe rule | A program that uses `ui` or `audio` emits `#![cfg_attr(windows, deny(unsafe_code))]` with `#![cfg_attr(not(windows), forbid(unsafe_code))]`; one module per device is `#[allow(unsafe_code)]`. Every other program, and every program on unix, keeps the blanket `forbid`. |
| Executables | `build -o name` writes `name.exe` on Windows (`name.rs` either way); stage 0 does the same. The test harness asks for the name the system uses. |
| Paths | `\` separates path segments on Windows, so `import` finds its modules. The path is otherwise passed through untouched, which keeps stage 0 and stage 1 diagnostics identical. |
| rustc | Looked up through `USERPROFILE` as well as `HOME`. |
| `tools/xsend` | A Windows version (`tools/xsend/windows.rs`) that posts the same clicks and keys to a window handle, plus `list` and `size`; `tools/screenshot.ps1` replaces `import -window`. |
| Test harness | Programs run in a scratch directory (`tests/run/semantics.tes` no longer writes to `/tmp`), `run_checks.sh` finds a real Python 3, strips the CRLF Python writes, and hands the game a path Windows understands. |
| Measurement harness | `harness.py` reads and writes UTF-8 and keeps LF when it writes a `.tes` file. |
| HTTP server | A connection closed while the client is still sending is reset on Windows, which throws away the response the client has not read yet, so the 413 and 503 answers never arrived. Both now shut the sending side down and read the rest away before closing. Turning an overload away happens on a short-lived thread of its own (at most `TW_MAX_REFUSALS`), so the accept loop never waits for it. |

macOS stays untested: it takes the unix side of every `#[cfg]`, as Linux does, so everything but `ui` is expected to work, which is not the same as measured. Not available on Windows: nothing in the language. The `db` effect needs the `sqlite3` command, as it does everywhere. Tesseradoom runs at 17 frames per second at 1024 x 768 and 123 at 512 x 384 (`--classic`) on this machine; the display path costs 4 ms of that, the rest is the engine composing the frame in Tessera.

## Draft 0.22: TLS and std/crypto

Measured on Linux x86-64, rustc 1.99.1, on 2026-11-15.

| | Result |
|---|---|
| `./build.sh` | succeeds, fixpoint reached |
| `cd compiler && cargo test --release` | **18 + 8 passed, 0 failed** (new: `tests/stage1_run/crypto_builtins.tes`, `tests/stage1_runtime_fail/R004-aead-key-length.tes`, `tests/std/crypto_test.tes`) |
| `runtime/tests/run_web_tests.sh` | 38 unit tests (11 new in `tls_test.rs`: RFC/FIPS vectors for SHA-384/512, HMAC, HKDF, Poly1305, ChaCha20-Poly1305, AES, GCM, X25519; P-256/P-384 ECDSA and RSA PKCS #1/PSS against OpenSSL-made signatures; certificate and name checks; a TLS loopback with ECDSA and RSA keys) and 10 end-to-end checks (3 new: `serve --tls-cert/--tls-key` answered over TLS 1.3 by curl for an ECDSA and an RSA certificate, and a key that does not match its certificate is refused) |
| Interoperability, by hand | Our client against `openssl s_server -tls1_3` and our server against `openssl s_client` and curl: every combination of the three cipher suites, X25519 and secp256r1, and RSA and ECDSA certificates works; a TLS 1.2-only server is refused with a clear message. The client fetched example.com, google.com, github.com, cloudflare.com and letsencrypt.org through the system's trusted certificates |
| `harness.py dry-run --variants baseline` | all reference solutions pass with the updated reference |
| Windows | not measured: the trust store is read through PowerShell there, which is untested |

## Draft 0.23: std/logging and std/config

Measured on Linux x86-64, rustc 1.99.1, on 2026-11-15.

| | Result |
|---|---|
| `./build.sh` | succeeds, fixpoint reached |
| `cd compiler && cargo test --release` | **18 + 8 passed, 0 failed** |
| `bin/tessera1 test tests/std/logging_test.tes` | 6 passed: level filtering, `parse_level`, field order, quoting and escaping (a newline in a value cannot forge a line), JSON lines, writing at every level |
| `bin/tessera1 test tests/std/config_test.tes` | 9 passed: sections, comments and quoted values, typed getters, error messages with key and origin, parse errors with line numbers, defaults and `merge`, `section`, environment overrides, `encode` round-trip, a missing file |
| `harness.py dry-run --variants baseline` | all reference solutions pass with the updated reference |

## Draft 0.24: Model First Programming

Measured on Linux x86-64, rustc 1.99.1, on 2026-11-18.

| | Result |
|---|---|
| `./build.sh` | succeeds, fixpoint reached |
| `cd compiler && cargo test --release` | **25 + 8 passed, 0 failed**, including six new tests: `canonical_text_and_json_tree_round_trip`, `programs_build_from_a_json_tree`, `edit_operations_change_the_tree_and_keep_the_program_valid`, `edit_operations_report_each_problem`, `fix_applies_the_machine_applicable_fixes`, `exported_grammars_accept_the_canonical_files` |
| Round trip text, tree, text | lossless for all 314 parseable `.tes` files in the repository; the compiler's own source in canonical form generates the same Rust apart from source positions |
| `harness/tools/check_grammar.py` | 252 canonical files: every tree validates against the recursive schema and the schema unrolled to depth 24; the GBNF grammar accepts every canonical file up to 12 KB except the tests that must fail (larger files checked separately); no `$ref` cycle in the unrolled schema |
| `tessera1 fix tests/mfp/fix/broken.tes` | 12 of 13 errors fixed in two rounds; the one left needs a choice |
| `bin/tessera1 format --check` | `stage1/`, `std/`, `examples/` (except `valid/` and `invalid/`, see CLAUDE.md) and `tools/` are canonical |
| `harness.py dry-run --variants baseline` | 25/25 reference solutions pass with the updated reference |

## Draft 0.25: Tessera in the browser

Measured on Linux x86-64, rustc 1.99.1, Chrome (headless), on 2026-11-22.

| | Result |
|---|---|
| `./build.sh` | succeeds, fixpoint reached (the seed was regenerated: the interpreter uses `Float` literals the old seed did not read); builds `browser/tessera.wasm` when `wasm32-unknown-unknown` is installed |
| `cd compiler && cargo test --release` | **28 + 8 passed, 0 failed**, including three new tests: `interpreter_matches_compiled_programs`, `interpreter_refuses_other_effects`, `browser_library_runs_programs` |
| Interpreter against compiled code | identical stdout, stderr and exit code for every program in `tests/run`, `tests/stage1_run`, `examples/valid`, `tests/runtime_fail`, `tests/stage1_runtime_fail`, `tests/modules/run` and `tests/interpret` (28 boundary cases, each limit crossed by the smallest step) whose `main` the interpreter accepts; skipped: programs using `fs` or `audio` (E0707) and `record_moves.tes` (does not finish: `set xs[i] = v` copies the list, spec section 19) |
| `browser/test/run.sh` | 24 checks pass: text and tree programs, runtime and compile errors with diagnostics, E0707, input, arguments, `exit_with`, standard and own modules, time/random/log, streaming, `format`, `ast`, `render`, `grammar`, `<script type="text/tessera">`, the recursion limit and recovery after a trap |
| `tessera.wasm` | 4.5 MB (`opt-level=s`), 1.0 MB gzip; six imports, exports `memory` and `tessera_main` |
| Recursion | native `interpret` handles 99,000 nested calls (limit 100,000); V8 allows about 940 in the browser, the default limit is 700 |
| `harness.py dry-run --variants baseline` | all reference solutions pass with the updated reference |

## Draft 0.26: the `page` effect

Measured on Linux x86-64, rustc 1.99.1, Chrome (headless), on 2026-11-22.

| | Result |
|---|---|
| `./build.sh` | succeeds, fixpoint reached (seed regenerated so that the interpreter can call the `page` built-ins) |
| `browser/test/run.sh` | 32 checks pass, 8 of them new for `page`: selecting, attributes, created and inserted elements, styles, storage, a click handler whose state lives in the page, `prevent_default`, `on_timer`, a runtime error in a page program, and E0707 without a page |
| `tests/stage1_runtime_fail/R022-page-without-browser.tes`, `tests/interpret/refused/E0707-page.tes` | R022 natively, E0707 from `interpret` without a browser |
| Tessera website | `site.js` replaced by `wwwroot/assets/tes/site.tes`; in headless Chrome under the site's Content-Security-Policy the same checks pass for the old and the new version (theme, menu, copy, tilt; reveal on scroll gives the same counts for both) |
| Speed | one check and run in Chrome: about 1 ms for a small program, 3 ms for 156 lines; `fib(22)` 68 ms |
| `harness.py dry-run --variants baseline` | all reference solutions pass with the updated reference |

## Draft 0.27: `Html`, `Path` and `Sql`

Measured on Linux x86-64, rustc 1.99.1, on 2026-12-04.

| | Result |
|---|---|
| `./build.sh` | succeeds, fixpoint reached. The seed was regenerated twice: once with a checker that still took `Text` for a `Path`, so that the compiler's source could start using `trusted_path`, and once after its 19 paths were converted and the checker made strict |
| `cd compiler && cargo test --release` | passes; new: `tests/stage1_run/safe_text.tes`, `tests/stage1_fail/E0519-*.tes` (three), `E0520-*.tes` (two), `tests/stage1_runtime_fail/R023-path-segment.tes`, `tests/std/html_test.tes`, `tests/std/http_test.tes` |
| Probe of a hurried web handler (six attacks, 2026-12-04) | before: SQL injection, markup injection, path traversal, open redirect and cookie attribute injection possible. After: the first two do not compile as written or are escaped, the third stops with R023; the redirect and the cookie are unchanged |
| Programs that had to change | `stage1/main.tes` (19 `trusted_path`), `examples/tesseradoom` (5 `trusted_path`, one function now returns `Path`), `tests/stage1_host/files.tes`, `tests/web/app.tes`, `tests/stage1_run/std_modules.tes`, `std/config.tes`, `std/http.tes`, `std/html.tes` |
| `harness.py dry-run --variants baseline` | all 25 reference solutions pass with the updated reference; no real run was made, so the effect on what a model writes is not measured |


## Draft 0.28: the safe form is the short form

Measured on Linux x86-64, rustc 1.99.1, on 2026-12-04.

| | Result |
|---|---|
| Rules | an import without `uses` allows no effect (E0608 with the import line as its fix); `main` is checked for unused effects (E0302); a web request is confined to the working directory and reaches no host unless `TESSERA_FS_ROOT` / `TESSERA_NET_ALLOW` say otherwise; the HTTP client moved from `std/http` to `std/client` |
| New tests | `tests/modules/fail/E0608-effect-list`, `tests/stage1_fail/E0302-unused-effect-in-main.tes`, `tests/std/client_test.tes`, `a_request_is_confined_by_default` in `runtime/tests/web_test.rs` |
| Programs that had to change | imports of modules with effects in `examples/tesseradoom` (3) and five tests; no `main` in the repository declared an unused effect. The 26 `uses nothing` in `stage1/`, the examples, the tests and the harness tasks were removed, which the old seed also accepts, so one seed regeneration was enough |
| Harness | `policy-pricing` now checks for the line `import pricing` instead of `import pricing uses nothing`; results of that task before and after are not comparable on the policy check |

## Draft 0.29: narrower effects

Measured on Linux x86-64, rustc 1.99.1, on 2026-12-04.

| | Result |
|---|---|
| Rules | `fs` split into `read` and `write`; `env` is environment variables only, `args()` needs `args`, `exit` and `exit_with` need `io`; the entry function may give `read`, `write`, `net` and `env` a scope, enforced by the runtime (R016, an error result, R024); E0305, E0306, E0307 |
| New tests | `tests/stage1_run/effect_scopes.tes`, `env_scope.tes`; `tests/stage1_runtime_fail/R016-read-outside-scope.tes`, `R016-absolute-path-with-scope.tes`, `R024-env-outside-scope.tes`; `tests/stage1_fail/E0303-fs-was-split.tes`, `E0305-*`, `E0306-*`, `E0307-*` |
| Migration | `tessera1 fix` rewrote the compiler's own source, the examples, the tests, the harness tasks and the website. Two things it cannot do were done by hand: an import that listed `fs` becomes `read, write` and may be wider than the module needs, and a module of `std/` is not a file `fix` writes |
| `fix` | an insertion at the end of a piece that another fix replaces now waits for the next round; before, removing the only effect and adding another in one round gave broken text |
| Stage 0 | three shared programs (`tests/run/semantics.tes`, `tests/runtime_fail/R006-missing-file.tes`, `examples/valid/calculator.tes`) keep `fs` and `env`; the suite gives stage 1 a copy with the signature of `main` respelled, and compares behaviour as before |
| Harness | tasks allow `io` and `args` where they allowed `io` and `env`; the effect check reads scoped effects by name. No real run was made |

## Draft 0.30: the `page` effect cannot put script into the page

Measured on Linux x86-64, rustc 1.99.1, Chrome (headless), on 2026-12-04.

| | Result |
|---|---|
| Rules | `create_element` refuses tags that run code or load a document; `set_element_attribute` refuses `on...`, `style`, `srcdoc` and addresses with a scheme other than `http`, `https`, `mailto`, `tel`; `on_event` refuses a kind that is not a name: R025. Handlers are registered only by `on_event` and `on_timer`, no longer by an attribute |
| Where | `runtime/page.rs` (compiled programs), `stage1/interp.tes` (the error with the program's location), `browser/tessera.js` (the host, which refuses silently) |
| New tests | `tests/stage1_runtime_fail/R025-page-script-element.tes`, `R025-page-event-attribute.tes`, `R025-page-script-address.tes`; 12 checks in `browser/test/test.html` (43 in total, all pass in headless Chrome), among them that a `data-tessera-on-click` attribute set by a program registers nothing and that the host refuses a call that skips the runtime |

## Draft 0.31: review against the principles

Measured on Linux x86-64, rustc 1.99.1, on 2026-12-28.

| | Result |
|---|---|
| Library | `http.redirect` stays on the site (R010 otherwise), `http.redirect_external`; `http.with_cookie` encodes the value and `http.cookies` decodes it; `http.json` takes a `json.Json`; `json.as_list` returns an `Option` |
| Runtime | a file scope follows links (R016); `app request` leaves out headers the server would not send; `process("program")` as a scope (R026); `run_process` returns `Result[Int, Text]`, `environment_variable` returns `Option[Text]` |
| Compiler | `==` does not make a literal `Html`, `Path` or `Sql` (E0514 with help); `append` and `concat` removed (E0214 with a fix); a literal in the `then` branch of an `if` takes the type of the `else` branch; a `help:` line for each of the 69 mistakes of the review; no fix for `xs.push(item)` or a comma inside parentheses; a shorthand variant of an imported type counts as a use of the import |
| Where | `std/http.tes`, `std/json.tes`, `runtime/core.rs` (`t_check_path_for`, also in `runtime/tests/core_stub.rs`), `runtime/extra.rs` (`t_environment_value_at`, `t_start_process_at`), `runtime/web.rs` (`tw_request_command`), `stage1/checker.tes`, `stage1/parser.tes`, `stage1/lexer.tes`, `stage1/codegen.tes`, `stage1/interp.tes` |
| Migration | `tessera1 fix` rewrote 436 calls of `append` and `concat` in the compiler; `emit-rust` of the compiler's own source takes 0.43 s before and after. Three seeds in a row for the two built-ins whose type changed. The programs shared with stage 0 keep `append`; the suite respells those lines for stage 1 |
| New tests | `tests/stage1_help/` (50 programs, each names the help it must get; `foreign_forms_get_a_help_line`), `fix_does_not_turn_a_push_into_a_discarded_value`, `a_link_does_not_lead_out_of_a_scope` (unix), `tests/stage1_run/if_literal_takes_else_type.tes`, `process_scope.tes`, `tests/stage1_runtime_fail/R010-http-redirect-to-another-site.tes`, `R010-http-cookie-name.tes`, `R026-process-outside-scope.tes`, `tests/stage1_fail/E0214-append-was-replaced.tes`, `E0307-process-scope-with-arguments.tes`, five tests in `tests/std/http_test.tes`, the `/echo` route of `tests/web/app.tes` |
| Reference | split into `harness/reference/tessera.md` (32,100 characters, was 37,700) and `tessera-more.md` (6,400) |
| Harness | new suite `security` (six tasks, 33 held-out attack tests); see `harness/README.md`. Model run on 2026-12-28 (Claude Opus 5.5, effort `medium`): `security` 30 runs each on draft 0.30 and 0.31 (withstand every attack: 25 and 30), `core` 63 and `hard` 12 runs on draft 0.31 (all pass held-out); table in section 19 of the specification |
| Not done | the open findings in section 19 of the specification |

## Draft 0.32: the rest of the review's list

Measured on Linux x86-64, rustc 1.99.1, on 2026-12-28.

| | Result |
|---|---|
| Compiler | `slice` takes a `Text`; `slice_text` removed (E0215 with a fix); `sort` takes `Decimal`; `float(Decimal)` and `decimal(Float)`; `is_file_name`; the escape `\r`; every error site has a `help:` line (57 were without); a help line for `-> Never`; no second error after an arithmetic operator on the wrong type |
| Where | `stage1/checker.tes`, `stage1/codegen.tes`, `stage1/interp.tes`, `stage1/lexer.tes`, `stage1/parser.tes`, `stage1/printer.tes`, `grammar/tessera.gbnf`, `runtime/extra.rs` (`t_slice_of_text`, `t_is_file_name`), `runtime/web.rs` (`tw_dec_to_float`, `tw_dec_from_float`) |
| Migration | every call of `slice_text` renamed (17 files); two seeds |
| New tests | `every_error_has_a_help_line` (all of `tests/stage1_fail/` and `tests/stage1_help/`), `tests/stage1_run/draft_0_32.tes`, `tests/stage1_fail/E0215-slice-text-was-replaced.tes`, `tests/stage1_runtime_fail/R002-float-outside-decimal.tes`, five more programs in `tests/stage1_help/` (54) |
| Harness | the task generators `tools/make_tasks_*.py` write the committed task files again (they had fallen behind on the effect names) |
| Decided, not changed | `exit` and `lines` are not second forms; `read_file`/`write_file` stay for stage 0; `env` without a scope is rule 5 of section 9.2 |
| Not done | the canonical form's double spellings, a declared `-> Never`, a report for a missing annotation that changes meaning (all three done in draft 0.33) |

## Draft 0.33: one spelling, `-> Never`, markup held as `Text`

Measured on Linux x86-64, rustc 1.99.1, on 2026-12-28.

| | Result |
|---|---|
| Canonical form | a pattern is `.Variant`; a body of one expression is `= expression`; a final `return value` is `value`. The parser reads a one-expression block and a final `return` into the same tree (`ast.one_body`, also used by the JSON reader and the edit operations); the JSON tree and its schema have no `type` on a pattern; `grammar/tessera.gbnf` takes `.Variant` patterns only |
| Compiler | `-> Never` as a return type (body must be `Never`, generated as `-> !`); E0521 with a fix for a `let` without a type that holds a tag and is inserted into `Html` |
| Where | `stage1/ast.tes`, `stage1/parser.tes`, `stage1/printer.tes`, `stage1/astjson.tes`, `stage1/grammar.tes`, `stage1/edit.tes`, `stage1/checker.tes`, `stage1/codegen.tes` |
| Migration | 31 canonical files reformatted (338 lines added, 686 removed); two tests that show a tag as text now declare it `: Text` |
| New tests | `canonical_form_has_one_spelling`, `tests/stage1_run/draft_0_33.tes`, `tests/stage1_fail/E0521-markup-held-as-text.tes`, `E0501-never-function-returns.tes`, `E0208-never-as-a-parameter.tes` |
| Model run | 2026-12-28, Claude Opus 5.5, effort `medium`: `security` 30, `core` 63, `hard` 12 runs, all pass every held-out test and every attack test; 104 of 105 on the first attempt (table in section 19 of the specification) |
