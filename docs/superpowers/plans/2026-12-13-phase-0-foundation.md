# TM App Manager — Phase 0 (Repository Foundation) Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Dựng nền móng `tm-app-manager` chạy được trên Windows: Rust workspace 4 crate, CLI `tm-app` có `version` + `doctor` trả dữ liệu thật, GUI Tauri 2 mở được với empty state, CI xanh.

**Architecture:** Một Rust Core (`tm-domain` + `tm-core` + `tm-platform`) dùng chung cho hai delivery adapter (`tm-cli`, `apps/desktop/src-tauri`). Phase 0 chỉ hiện thực đường đi mỏng nhất chứng minh kiến trúc: platform path discovery → global settings JSON có version → doctor report → CLI/JSON/human → Tauri command trả cùng dữ liệu.

**Tech Stack:** Rust edition 2024 (workspace resolver 3), clap 4.6, tokio 1.54, serde 1.0, thiserror 2.0, tracing 0.1, directories 6.0; Tauri 2.13 + React 19.3 + TypeScript + Vite 8.4 + Tailwind 4.3 + lucide-react.

**Spec:** `docs/TM-App-Manager-Architecture-v1.md` (§1, §2, §12, §16 Phase 0, §17)

## Global Constraints

- V1 target: Windows 10/11 64-bit. Không dùng Windows-only API trong `tm-domain`/`tm-core`.
- Không hardcode ổ đĩa (`D:\`) trong bất kỳ file code nào; mọi path qua `PathBuf`/platform API.
- `tm-domain` không phụ thuộc Tauri, CLI, SQLite hay OS crate.
- React không đọc filesystem/process/network; mọi thứ qua Tauri command.
- Không demo data, không trạng thái giả (spec §17.3, §17.4). Empty state phải nói thật là registry rỗng.
- Mỗi crate có `README.md` ngắn: trách nhiệm, public API, test command (spec §17.14).
- Không commit secrets hay absolute path cá nhân.
- Version đã kiểm tra ngày 2026-12-13: tauri 2.13.1, @tauri-apps/api 2.13.0, @tauri-apps/cli 2.13.1, react 19.3.1, vite 8.4.2, tailwindcss 4.3.5, clap 4.6.10, tokio 1.54.2, serde 1.0.230, serde_json 1.0.157, thiserror 2.0.21, tracing 0.1.44, tracing-subscriber 0.3.23, directories 6.0.0, uuid 1.29.3, tauri-plugin-dialog 2.9.0, tauri-plugin-opener 2.7.3, vitest 5.1.2. Không nâng major version trong phase này.
- Package manager JS: pnpm. Nếu `pnpm` chưa có trên máy, cài qua `corepack enable pnpm`.
- Exit code của CLI cố định theo `docs/cli-exit-codes.md` (Task 5).

## Decisions locked for this phase

Ba quyết định sửa so với spec, ghi vào ADR ở Task 8:

1. **4 crate thay vì 19.** Phase 0–1 chỉ có 4: `tm-domain`, `tm-core` (gom config/registry/workspace/storage), `tm-platform`, `tm-cli`. Tách `tm-build`/`tm-runtime`/`tm-deploy` ở Phase 2–3 khi có code thật. Spec §1.3 yêu cầu "tránh chia quá nhỏ".
2. **Một `tm-platform` dùng `directories` crate, chưa có `tm-platform-windows`.** `directories::ProjectDirs` đã xử lý đúng cả 3 OS và không phải Windows-only API. `tm-platform-windows` chỉ ra đời ở Phase 2 khi cần Job Objects.
3. **Registry/settings là JSON atomic, chưa SQLite.** Spec §4.3 cho phép; Phase 0 chỉ có global settings nên JSON là đủ.

## Review Focus (input spec không nói rõ, dễ làm người dùng mất dữ liệu)

1. **Settings JSON có `schemaVersion` cao hơn bản hiện tại** → phải từ chối rõ ràng và giữ nguyên file, không được coi là file hỏng rồi ghi đè.
2. **Settings JSON có field lạ** (người dùng tay sửa, hoặc bản khác ghi) → phải giữ nguyên khi đọc/ghi lại, không âm thầm xoá.
3. **`tm-app --json` khi pipe ra file**: stdout chỉ chứa JSON hợp lệ, log/tracing đi stderr.
4. **Hai instance `tm-app` chạy song song** cùng ghi settings → không được để file cụt; một trong hai thắng sạch.
5. **Ghi settings thất bại giữa chừng** (đường dẫn không tồn tại, hết chỗ) → file cũ còn nguyên, không bị truncate.
6. **Đường dẫn có dấu tiếng Việt / khoảng trắng / >260 ký tự** trên Windows → hiển thị và round-trip được, không panic.

---

### Task 1: Rust workspace skeleton + git + CI

**Files:**
- Create: `Cargo.toml`, `rust-toolchain.toml`, `.gitignore`, `.editorconfig`, `README.md`
- Create: `crates/tm-domain/{Cargo.toml,src/lib.rs,README.md}`
- Create: `crates/tm-core/{Cargo.toml,src/lib.rs,README.md}`
- Create: `crates/tm-platform/{Cargo.toml,src/lib.rs,README.md}`
- Create: `crates/tm-cli/{Cargo.toml,src/main.rs,README.md}`
- Create: `.github/workflows/ci.yml`

**Interfaces:**
- Produces: workspace với 4 member; `tm_cli` bin name `tm-app`.

- [ ] **Step 1: `git init` và tạo `.gitignore`**

```gitignore
/target
node_modules/
dist/
.DS_Store
*.log
.env
.env.*
!.env.example
```

- [ ] **Step 2: Viết root `Cargo.toml`**

```toml
[workspace]
resolver = "3"
members = ["crates/tm-domain", "crates/tm-core", "crates/tm-platform", "crates/tm-cli"]

[workspace.package]
version = "0.1.0"
edition = "2024"
license = "UNLICENSED"
repository = "https://github.com/OWNER/tm-app-manager"

[workspace.dependencies]
serde = { version = "1.0.230", features = ["derive"] }
serde_json = "1.0.157"
thiserror = "2.0.21"
tracing = "0.1.44"
tracing-subscriber = { version = "0.3.23", features = ["env-filter"] }
directories = "6.0.0"
uuid = { version = "1.29.3", features = ["v4"] }
clap = { version = "4.6.10", features = ["derive"] }

tm-domain = { path = "crates/tm-domain" }
tm-core = { path = "crates/tm-core" }
tm-platform = { path = "crates/tm-platform" }
```

- [ ] **Step 3: `rust-toolchain.toml`**

```toml
[toolchain]
channel = "stable"
components = ["rustfmt", "clippy"]
```

- [ ] **Step 4: Tạo 4 crate rỗng**

Mỗi `Cargo.toml` dùng `version.workspace = true`, `edition.workspace = true`. `tm-cli` thêm:

```toml
[[bin]]
name = "tm-app"
path = "src/main.rs"
```

`src/lib.rs` của domain/core/platform tạm là file rỗng có doc comment một dòng. `src/main.rs` của cli tạm là `fn main() {}`. Mỗi crate có `README.md` 3 dòng: trách nhiệm, public API (rỗng), `cargo test -p <crate>`.

- [ ] **Step 5: Build và lint**

Run: `cargo build && cargo fmt --all --check && cargo clippy --all-targets --all-features -- -D warnings`
Expected: PASS, 4 crate build xong.

- [ ] **Step 6: `.github/workflows/ci.yml`**

```yaml
name: ci
on: [push, pull_request]
jobs:
  rust:
    runs-on: windows-latest
    steps:
      - uses: actions/checkout@v4
      - run: rustup show
      - run: cargo fmt --all --check
      - run: cargo clippy --all-targets --all-features -- -D warnings
      - run: cargo test --workspace
```

Phase 0 chưa có frontend nên job Node thêm ở Task 7.

- [ ] **Step 7: Commit**

```bash
git add -A
git commit -m "chore: rust workspace skeleton, crate boundaries, CI"
```

---

### Task 2: `tm-domain` — error taxonomy + value objects

**Files:**
- Create: `crates/tm-domain/src/error.rs`, `crates/tm-domain/src/lib.rs`
- Test: `crates/tm-domain/src/error.rs` (mod tests trong file, theo style Rust)

**Interfaces:**
- Produces:
  - `pub enum TmError { Config(String), Io { path: PathBuf, source: std::io::Error }, SchemaVersion { found: u32, supported: u32 }, Platform(String), NotImplemented(String) }` — `#[derive(Debug, thiserror::Error)]`, `impl std::error::Error`.
  - `pub enum ErrorCode { Ok = 0, Internal = 1, ConfigInvalid = 3, SchemaUnsupported = 4, PlatformUnsupported = 5, DoctorUnhealthy = 6 }` với `pub fn as_i32(self) -> i32`.
  - `impl TmError { pub fn code(&self) -> ErrorCode }` → `Config`→`ConfigInvalid`, `SchemaVersion`→`SchemaUnsupported`, `Platform`→`PlatformUnsupported`, `Io`/`NotImplemented`→`Internal`.
  - `pub const GLOBAL_SETTINGS_SCHEMA_VERSION: u32 = 1;`

- [ ] **Step 1: Viết test thất bại**

```rust
#[test]
fn error_codes_map_per_variant() {
    assert_eq!(TmError::Config("x".into()).code(), ErrorCode::ConfigInvalid);
    assert_eq!(TmError::SchemaVersion { found: 2, supported: 1 }.code(), ErrorCode::SchemaUnsupported);
    assert_eq!(TmError::Platform("x".into()).code(), ErrorCode::PlatformUnsupported);
    assert_eq!(ErrorCode::DoctorUnhealthy.as_i32(), 6);
}

#[test]
fn schema_version_error_names_both_versions() {
    let msg = TmError::SchemaVersion { found: 3, supported: 1 }.to_string();
    assert!(msg.contains('3') && msg.contains('1'), "{msg}");
}
```

- [ ] **Step 2: Chạy test để thấy fail**

Run: `cargo test -p tm-domain`
Expected: FAIL — `TmError` not found.

- [ ] **Step 3: Implement `error.rs` như Interfaces, export ở `lib.rs`**

`lib.rs`: `pub mod error; pub use error::{ErrorCode, TmError};` và `pub const GLOBAL_SETTINGS_SCHEMA_VERSION: u32 = 1;`

- [ ] **Step 4: Test pass**

Run: `cargo test -p tm-domain`
Expected: PASS (2 test).

- [ ] **Step 5: Commit**

```bash
git add crates/tm-domain
git commit -m "feat(domain): error taxonomy with stable codes"
```

---

### Task 3: `tm-platform` — path discovery qua `directories`

**Files:**
- Create: `crates/tm-platform/src/lib.rs`, `crates/tm-platform/src/native.rs`
- Test: `crates/tm-platform/src/native.rs`

**Interfaces:**
- Produces:

```rust
pub trait Platform: Send + Sync {
    fn name(&self) -> &'static str;                       // "windows" | "linux" | "macos"
    fn config_dir(&self) -> Result<PathBuf, TmError>;      // .../tm-app-manager/config
    fn data_dir(&self) -> Result<PathBuf, TmError>;        // .../tm-app-manager/data
    fn temp_dir(&self) -> Result<PathBuf, TmError>;        // base temp dir
    fn home_dir(&self) -> Result<PathBuf, TmError>;
}
pub struct NativePlatform;                                  // impl Platform bằng directories::BaseDirs
```

- [ ] **Step 1: Viết test thất bại**

```rust
#[test]
fn dirs_are_absolute_and_app_scoped() {
    let p = NativePlatform;
    let cfg = p.config_dir().unwrap();
    assert!(cfg.is_absolute(), "{cfg:?}");
    assert!(cfg.to_string_lossy().contains("tm-app-manager"), "{cfg:?}");
    assert!(p.data_dir().unwrap().is_absolute());
    assert!(p.temp_dir().unwrap().is_absolute());
}

#[test]
fn name_is_not_windows_hardcoded_on_other_os() {
    let expected = if cfg!(windows) { "windows" } else if cfg!(target_os = "macos") { "macos" } else { "linux" };
    assert_eq!(NativePlatform.name(), expected);
}
```

- [ ] **Step 2: Chạy thấy fail**

Run: `cargo test -p tm-platform`
Expected: FAIL — no `NativePlatform`.

- [ ] **Step 3: Implement**

`directories::BaseDirs::new().ok_or_else(|| TmError::Platform("cannot determine user directories".into()))`; `config_dir` = `BaseDirs::config_dir().join("tm-app-manager").join("config")`, `data_dir` tương tự với `data_dir()`.

- [ ] **Step 4: Test pass**

Run: `cargo test -p tm-platform`
Expected: PASS (2 test).

- [ ] **Step 5: Commit**

```bash
git add crates/tm-platform
git commit -m "feat(platform): cross-platform directory discovery"
```

---

### Task 4: `tm-core` — global settings: versioned JSON, atomic write, forward-compat

**Files:**
- Create: `crates/tm-core/src/lib.rs`, `crates/tm-core/src/settings.rs`, `crates/tm-core/src/atomic.rs`
- Test: `crates/tm-core/src/settings.rs`

**Interfaces:**
- Consumes: `tm_domain::{TmError, GLOBAL_SETTINGS_SCHEMA_VERSION}`, `tm_platform::Platform`.
- Produces:

```rust
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct GlobalSettings { pub schema_version: u32, pub paths: PathDefaults }

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct PathDefaults {
    pub production_root: PathBuf, pub data_root: PathBuf, pub config_root: PathBuf,
    pub logs_root: PathBuf, pub cache_root: PathBuf, pub backups_root: PathBuf,
}

pub fn default_settings(platform: &dyn Platform) -> Result<GlobalSettings, TmError>;
pub fn load_settings(path: &Path) -> Result<GlobalSettings, TmError>;   // file không tồn tại => TmError::Io{ path, source }; caller (doctor) tự quyết định Warn
pub fn save_settings(path: &Path, settings: &GlobalSettings) -> Result<(), TmError>;
pub fn write_atomic(path: &Path, bytes: &[u8]) -> Result<(), TmError>;  // atomic.rs
```

Quy tắc bắt buộc:
- Deserialize **không** dùng `deny_unknown_fields` (Review Focus #2). Field lạ bị bỏ khi ghi lại — chấp nhận, ghi chú bằng comment `// shortcut: unknown fields dropped on rewrite; upgrade when settings gain plugin-owned keys`.
- `schema_version > GLOBAL_SETTINGS_SCHEMA_VERSION` → `TmError::SchemaVersion`, file không bị chạm.
- `write_atomic`: ghi `path.tmp-<uuid>`, `File::sync_all`, `fs::rename` đè (Windows `MoveFileEx` semantics của `std`), xoá tmp nếu lỗi.

- [ ] **Step 1: Viết các test thất bại**

```rust
fn tmpdir() -> tempfile::TempDir { tempfile::tempdir().unwrap() }

#[test]
fn round_trip_preserves_values() { /* save rồi load, assert_eq */ }

#[test]
fn newer_schema_version_is_rejected_and_file_untouched() {
    // ghi {"schemaVersion":99,...}, load -> Err(SchemaVersion{found:99,supported:1})
    // đọc lại raw bytes, assert_eq với bytes ban đầu
}

#[test]
fn unknown_fields_do_not_break_load() { /* thêm "futureKey": 1 -> load OK */ }

#[test]
fn failed_write_leaves_original_intact() {
    // save_settings vào <tmp>/missing/sub/settings.json (parent không tồn tại)
    // -> Err; file gốc ở path khác vẫn nguyên
}

#[test]
fn unicode_and_space_segments_round_trip() {
    // path = <tmp>/Ứng dụng của tôi/thư mục mới/settings.json, tạo dirs, save + load
    // assert_eq!(loaded, settings)  <- Review Focus #6
}

#[test]
fn concurrent_saves_never_leave_invalid_json() {
    // 4 thread cùng save_settings vào cùng path, mỗi thread 25 lần, mỗi lần schema_version khác nhau
    // join hết -> load_settings phải Ok, không có tmp file sót lại  <- Review Focus #4
}
```

Thêm `tempfile = "3"` vào `[dev-dependencies]` của `tm-core`.

- [ ] **Step 2: Chạy thấy fail**

Run: `cargo test -p tm-core`
Expected: FAIL — module `settings` không tồn tại.

- [ ] **Step 3: Implement `atomic.rs`, `settings.rs`, export ở `lib.rs`**

`default_settings` dựa trên `platform.config_dir()` cha của nó (tức `.../tm-app-manager`), nhánh ra `Apps/<name>/releases`, `Data`, `Config`, `Logs`, `Cache`, `Backups` theo spec §3.4.

- [ ] **Step 4: Test pass**

Run: `cargo test -p tm-core`
Expected: PASS (6 test: round-trip, newer-version, unknown-field, failed-write, unicode, concurrent).

- [ ] **Step 5: Commit**

```bash
git add crates/tm-core
git commit -m "feat(core): versioned global settings with atomic writes"
```

---

### Task 5: `tm-core` — doctor report + exit codes doc

**Files:**
- Create: `crates/tm-core/src/doctor.rs`
- Create: `docs/cli-exit-codes.md`
- Test: `crates/tm-core/src/doctor.rs`

**Interfaces:**
- Consumes: `settings::{default_settings, load_settings}`, `Platform`.
- Produces:

```rust
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum CheckStatus { Ok, Warn, Fail }

#[derive(Debug, Clone, Serialize)]
pub struct Check { pub name: String, pub status: CheckStatus, pub detail: String }

#[derive(Debug, Clone, Serialize)]
pub struct DoctorReport { pub platform: String, pub core_version: String, pub schema_version: u32, pub checks: Vec<Check> }

impl DoctorReport { pub fn is_healthy(&self) -> bool; }   // không có CheckStatus::Fail
pub fn run_doctor(platform: &dyn Platform, settings_path: &Path) -> DoctorReport;
```

Checks (đúng 5, không thêm): `platform.detect`, `config.dir.writable`, `data.dir.writable`, `temp.dir.writable`, `settings.parse` (Warn nếu file chưa tồn tại, Fail nếu hỏng/sai version). Mỗi check ghi `detail` là đường dẫn thật.

- [ ] **Step 1: Viết test thất bại**

```rust
#[test]
fn doctor_reports_five_checks_and_healthy_on_empty_temp_config() {
    // dùng struct FakePlatform trả về 3 tempdir, settings path = <temp>/settings.json chưa tồn tại
    let report = run_doctor(&fake, &settings_path);
    assert_eq!(report.checks.len(), 5);
    assert!(report.is_healthy(), "{:?}", report.checks);
    assert_eq!(report.checks.iter().find(|c| c.name == "settings.parse").unwrap().status, CheckStatus::Warn);
}

#[test]
fn corrupt_settings_makes_doctor_unhealthy() {
    // ghi "not json" vào settings path -> settings.parse = Fail, is_healthy() == false
}
```

- [ ] **Step 2: Chạy thấy fail**

Run: `cargo test -p tm-core doctor`
Expected: FAIL.

- [ ] **Step 3: Implement `doctor.rs` + `docs/cli-exit-codes.md`**

`docs/cli-exit-codes.md` ghi đúng bảng `ErrorCode` ở Task 2, kèm 2 = clap usage error (mặc định của clap).

- [ ] **Step 4: Test pass**

Run: `cargo test -p tm-core`
Expected: PASS (6 test tổng).

- [ ] **Step 5: Commit**

```bash
git add crates/tm-core docs/cli-exit-codes.md
git commit -m "feat(core): doctor report and documented exit codes"
```

---

### Task 6: `tm-cli` — `tm-app version`, `tm-app doctor`

**Files:**
- Create: `crates/tm-cli/src/main.rs`, `crates/tm-cli/src/commands/mod.rs`, `crates/tm-cli/src/commands/version.rs`, `crates/tm-cli/src/commands/doctor.rs`, `crates/tm-cli/src/output.rs`
- Test: `crates/tm-cli/tests/cli.rs`

**Interfaces:**
- Consumes: `tm_core::doctor::{run_doctor, DoctorReport}`, `tm_platform::NativePlatform`, `tm_domain::ErrorCode`.
- DTO convention (chuẩn cho toàn dự án): struct JSON gửi ra ngoài dùng `#[serde(rename_all = "camelCase")]`; field Rust vẫn `snake_case`.
- Produces:
  - `tm-app version [--json]` → human `tm-app 0.1.0 (schema 1, windows)`; JSON `{"name":"tm-app","version":"0.1.0","coreVersion":"0.1.0","schemaVersion":1,"platform":"windows"}`
  - `tm-app doctor [--json]` → human qua `tabled`? **Không** — in dạng dòng `[ok] name  detail` để khỏi thêm dependency. Exit `0` nếu healthy, `6` nếu không; `--json` in `DoctorReport` đã serialize.
  - Global `--verbose` (mức `debug` cho tracing), log qua `tracing_subscriber` ghi **stderr**.

- [ ] **Step 1: Viết test thất bại**

```rust
use std::process::Command;
fn bin() -> Command { Command::new(env!("CARGO_BIN_EXE_tm-app")) }

#[test]
fn version_json_is_pure_json_on_stdout() {
    let out = bin().args(["version", "--json"]).output().unwrap();
    assert!(out.status.success());
    let v: serde_json::Value = serde_json::from_slice(&out.stdout).expect("stdout must be only JSON");
    assert_eq!(v["name"], "tm-app");
    assert_eq!(v["schemaVersion"], 1);
}

#[test]
fn doctor_exits_zero_and_reports_five_checks() {
    let out = bin().args(["doctor", "--json"]).output().unwrap();
    assert_eq!(out.status.code(), Some(0));
    let v: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(v["checks"].as_array().unwrap().len(), 5);
}

#[test]
fn unknown_command_exits_two() {
    assert_eq!(bin().arg("nope").output().unwrap().status.code(), Some(2));
}
```

Thêm `assert_cmd`? Không cần — dùng `env!("CARGO_BIN_EXE_tm-app")` với `std::process::Command`; thêm `serde_json` vào dev-deps.

- [ ] **Step 2: Chạy thấy fail**

Run: `cargo test -p tm-cli`
Expected: FAIL — binary không có subcommand.

- [ ] **Step 3: Implement clap derive + handlers**

`main` map `Result<(), TmError>` → `std::process::exit(err.code().as_i32())`. Settings path = `platform.config_dir()?.join("settings.json")`; nếu chưa có thì `doctor` vẫn chạy (Warn).

- [ ] **Step 4: Test pass**

Run: `cargo test -p tm-cli`
Expected: PASS (3 test).

- [ ] **Step 5: Chạy tay**

Run: `cargo run -p tm-cli -- doctor`
Expected: 5 dòng check, tất cả `ok` trừ `settings.parse` là `warn` nếu chưa có file.

- [ ] **Step 6: Commit**

```bash
git add crates/tm-cli
git commit -m "feat(cli): version and doctor commands with json output"
```

---

### Task 7: `apps/desktop` — Tauri 2 shell + empty state thật

**Files:**
- Create: `apps/desktop/package.json`, `vite.config.ts`, `tsconfig.json`, `index.html`, `src/main.tsx`, `src/App.tsx`, `src/index.css`, `src/components/shell/{Sidebar,TopBar}.tsx`, `src/components/EmptyState.tsx`
- Create: `apps/desktop/src-tauri/{Cargo.toml,build.rs,tauri.conf.json,capabilities/default.json,src/main.rs,src/lib.rs}`
- Test: `apps/desktop/src/App.test.tsx`

**Interfaces:**
- Consumes: `tm_core`, `tm_platform`, `tm_domain`.
- Produces:
  - Tauri command `#[tauri::command] fn core_info() -> Result<CoreInfo, String>` với `CoreInfo { version, schemaVersion, platform, healthy: bool }` — **làm thật**: gọi `native_platform()` + `run_doctor` để lấy `healthy`, không hardcode.
  - React `App` render shell: sidebar 9 mục từ spec §11.2, chỉ `Overview` active, các mục còn lại `disabled` + `aria-disabled`, **không** dùng `<a href="#">`.
  - `EmptyState` chỉ hiện text thật: "Chưa có ứng dụng nào được đăng ký." + dòng "Core 0.1.0 · windows · schema 1" lấy từ `core_info`. Không có nút giả.
  - Tokens CSS (spec §11.8) khai báo dạng biến trong `index.css`, `dark` class + `prefers-color-scheme` default.

- [ ] **Step 1: Scaffold Vite + React + TS**

Run: `pnpm create vite apps/desktop --template react-ts` rồi `pnpm i` trong `apps/desktop`.
Ghi chú: nếu template kéo TypeScript 7.0 và `vitest`/`tsc` lỗi, hạ `typescript` xuống dòng 5.x ổn định mới nhất và ghi lại lý do trong commit message.

- [ ] **Step 2: Thêm Tailwind 4 + Vitest**

Run: `pnpm add -D tailwindcss @tailwindcss/vite vitest @testing-library/react @testing-library/jest-dom jsdom`
`vite.config.ts` thêm `tailwindcss()` plugin và block `test: { environment: 'jsdom', setupFiles: './src/test-setup.ts' }`.

- [ ] **Step 3: Viết test thất bại**

```tsx
it('shows honest empty state and core info from the backend', async () => {
  mockIPC(() => ({ version: '0.1.0', schemaVersion: 1, platform: 'windows', healthy: true }));
  render(<App />);
  expect(await screen.findByText(/Chưa có ứng dụng nào/)).toBeInTheDocument();
  expect(screen.getByText(/schema 1/)).toBeInTheDocument();
  expect(screen.queryByRole('button', { name: /Add App/i })).toBeNull();
});
```

`mockIPC` từ `@tauri-apps/api/mocks`.

- [ ] **Step 4: Chạy thấy fail**

Run: `pnpm -C apps/desktop test --run`
Expected: FAIL — `App` chưa có empty state.

- [ ] **Step 5: Init Tauri 2 + viết command `core_info`**

Run: `pnpm add -D @tauri-apps/cli@2.13.1 && pnpm -C apps/desktop tauri init`
`src-tauri/Cargo.toml`: `[workspace]` rỗng để tách khỏi workspace cha (bắt buộc, nếu không cargo sẽ đòi member), `name = "tm-app-manager-desktop"`. Thêm deps `tauri = "2.13"`, `tm-core`, `tm-platform`, `tm-domain` (path `../../..`).
`capabilities/default.json` chỉ bật `core:default` + `opener:default`? **Không** — Phase 0 chỉ `core:default`.
`lib.rs`: `run_doctor` trên `NativePlatform`, map sang `CoreInfo`, register trong `invoke_handler`.

- [ ] **Step 6: Test pass + build thật**

Run: `pnpm -C apps/desktop test --run && pnpm -C apps/desktop build && cargo build -p tm-app-manager-desktop`
Expected: PASS, `dist/` và binary Tauri build xong.

- [ ] **Step 7: Chạy GUI**

Run: `pnpm -C apps/desktop tauri dev`
Expected: cửa sổ mở, sidebar 9 mục, empty state hiện `Core 0.1.0 · windows · schema 1`.

- [ ] **Step 8: Commit**

```bash
git add apps/desktop
git commit -m "feat(desktop): tauri shell with live core_info and empty state"
```

---

### Task 8: CI frontend job, ADR, README, phase report

**Files:**
- Modify: `.github/workflows/ci.yml`
- Create: `docs/decisions/0001-phase-0-scope.md`, `README.md` (root, thay bản tạm)
- Create: `docs/reports/phase-0.md`

**Interfaces:** không có code mới.

- [ ] **Step 1: Thêm job `desktop` vào CI**

```yaml
  desktop:
    runs-on: windows-latest
    steps:
      - uses: actions/checkout@v4
      - uses: pnpm/action-setup@v4
        with: { version: 10 }
      - uses: actions/setup-node@v4
        with: { node-version: 22, cache: pnpm, cache-dependency-path: apps/desktop/pnpm-lock.yaml }
      - run: pnpm -C apps/desktop install --frozen-lockfile
      - run: pnpm -C apps/desktop test --run
      - run: pnpm -C apps/desktop build
```

- [ ] **Step 2: Viết ADR `0001-phase-0-scope.md`**

Ghi 3 quyết định ở mục "Decisions locked", mỗi cái: bối cảnh, quyết định, hệ quả, điều kiện xem lại (khi nào tách crate, khi nào lên SQLite).

- [ ] **Step 3: Viết root README**

Mục tiêu, stack, 4 crate + trách nhiệm, quick start (`cargo run -p tm-cli -- doctor`, `pnpm -C apps/desktop tauri dev`), link spec + ADR + plan.

- [ ] **Step 4: Chạy full exit checklist**

Run:
```
cargo fmt --all --check
cargo clippy --all-targets --all-features -- -D warnings
cargo test --workspace
pnpm -C apps/desktop test --run
pnpm -C apps/desktop build
```
Expected: tất cả PASS, đúng spec §15.4 mục 18.

- [ ] **Step 5: Viết `docs/reports/phase-0.md` theo spec §17**

7 mục bắt buộc: module đã triển khai, file quan trọng, quyết định + lý do, lệnh đã chạy + kết quả thật, lỗi chưa giải quyết, rủi ro còn lại, phase tiếp theo + tiêu chí.

- [ ] **Step 6: Commit**

```bash
git add -A
git commit -m "docs: phase 0 ADR, readme and report; ci desktop job"
```

---

## Exit criteria (spec §16 Phase 0)

- [ ] `cargo build` sạch trên Windows, không warning clippy.
- [ ] `tm-app version` và `tm-app doctor` chạy khi không có GUI, exit code đúng tài liệu.
- [ ] `tm-app doctor --json` là JSON hợp lệ duy nhất trên stdout.
- [ ] GUI mở với empty state, thông tin Core lấy từ command thật.
- [ ] 4 crate, mỗi crate có README.
- [ ] ADR + phase report tồn tại.

## Roadmap sau Phase 0 (mỗi phase một plan riêng)

| Phase | Nội dung | Plan kế tiếp |
|---|---|---|
| 1 | App Registry + Workspace Discovery + per-app path settings + snapshot | `2026-xx-xx-phase-1-registry.md` |
| 2 | Process manager (Job Objects), port allocator, build adapters | `phase-2-runtime-build.md` |
| 3 | Release + deploy transaction + rollback + retention | `phase-3-release-deploy.md` |
| 4 | GUI hoàn chỉnh (Bento dashboard, app detail tabs, command palette) | `phase-4-gui.md` |
| 5 | Ingress (Caddy provider) | `phase-5-ingress.md` |
| 6 | Linux/macOS adapters | `phase-6-platforms.md` |

Phase 1 sẽ là plan lớn nhất; ghi plan đó sau khi Phase 0 xanh để tránh plan dựa trên interface chưa tồn tại.
