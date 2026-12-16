# TM App Manager — Phase 1 (Registry + Workspace + Path Settings) Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Register real projects, resolve and validate their per-app paths independently, and create a build snapshot that never copies `.git`, `node_modules` or the manager's own staging.

**Architecture:** Registry and all path logic live in `tm-core` behind pure functions; `tm-domain` holds the entities. CLI is a thin adapter over those functions, and the desktop shell reads the app list through one new Tauri command. No new crate: `tm-build` waits until there is a build to run.

**Tech Stack:** Rust 2024, `serde`/`serde_json`, `walkdir`, `globset`, `sha2`, `time`, clap 4, Tauri 2, React 19.

**Spec:** `docs/TM-App-Manager-Architecture-v1.md` — §3.1–3.7, §4.1–4.3, §10, §16 Phase 1.

## Global Constraints

- One Core for CLI and GUI. No registry, path or snapshot logic in React or in `src-tauri`.
- Staging default is `<sourceRoot>/.tm-app-manager/staging`, always. App override may move it; the default may not change.
- Production releases resolve under `global.productionRoot/<appSlug>/releases`, never inside the source root.
- `null` in app config means "use default"; effective paths are computed, never written back into the manifest.
- A damaged registry file is an error, never an empty registry, and must never be overwritten automatically.
- Discovery reads files only. It never runs `package.json` scripts, Cargo build scripts or user commands.
- Snapshot copies from the working tree, never follows symlinks, and always excludes `.git`, `node_modules`, `.tm-app-manager` and previous build output.
- Secrets (`.env*`) are not copied by default.
- Every path must work cross-platform; no hardcoded drive letters, no `\` separators in persisted JSON.
- Exit codes stay the documented contract (`docs/cli-exit-codes.md`).
- No demo data, no fake Running/Healthy state.
- Each crate keeps its README current; each task ends green (`fmt`, `clippy -D warnings`, `cargo test --workspace`).

## Review Focus

1. **Discovery on a folder with no manifest** — must return `Generic` with empty evidence, not a guess and not an error.
2. **Snapshot destination inside the source root** — must be refused; copying the snapshot into itself would recurse and could destroy source.
3. **Damaged `registry.json`** — must fail loudly and leave the file byte-identical; a later `app add` must not "repair" it into an empty registry.
4. **Paths containing `..` or a symlink escape** — must be rejected or reported, never silently accepted by `app add`.
5. **Nested dangerous roots** — `releasesRoot` inside `stagingRoot`, `dataRoot` inside `releasesRoot`, `managerRoot` equal to `sourceRoot` must be `Fail`; cleanup would delete user data.

Each line is pinned by a test in the task that owns the code (Tasks 2, 4, 6).

---

### Task 1: Domain entities and the `NotFound` error

**Files:**
- Create: `crates/tm-domain/src/app.rs`
- Modify: `crates/tm-domain/src/lib.rs`, `crates/tm-domain/src/error.rs`
- Modify: `docs/cli-exit-codes.md`
- Test: inline `#[cfg(test)]` in `app.rs` and `error.rs`

**Interfaces:**
- Consumes: `TmError`, `ErrorCode` from Phase 0.
- Produces:
  - `AppId::parse(&str) -> Result<AppId, TmError>`, `AppId::slugify(&str) -> AppId`, `AppId::as_str(&self) -> &str`; `Display`, `Serialize`/`Deserialize` as a plain string.
  - `PathKey` (`Manager, Staging, Releases, Data, Config, Logs, Cache, Backups`) with `PathKey::parse(&str)` and `PathKey::as_str()`.
  - `StackKind` (`Node, Nuxt, Next, Vite, Rust, Generic`), `PackageManager` (`Pnpm, Npm, Yarn, Bun`), all lowercase serde.
  - `StackInfo { kind: StackKind, package_manager: Option<PackageManager>, evidence: Vec<String> }`.
  - `AppPathOverrides` — eight `Option<PathBuf>` fields; `EffectivePaths` — the same eight as `PathBuf`.
  - `PathTemplate { production_root, data_root, config_root, logs_root, cache_root, backups_root: PathBuf }`.
  - `AppRecord { id, name, source_root, tags, stack, paths, created_at_unix }`, camelCase serde.
  - `EffectivePaths::resolve(&AppRecord, &PathTemplate) -> EffectivePaths`.
  - `TmError::NotFound(String)` mapping to `ErrorCode::NotFound = 7`, documented in `docs/cli-exit-codes.md`.

- [ ] **Step 1: Write the failing tests**

```rust
#[test]
fn slug_rejects_traversal_and_empty() {
    assert!(AppId::parse("tm-hub").is_ok());
    assert!(AppId::parse("../etc").is_err());
    assert!(AppId::parse("").is_err());
    assert!(AppId::parse("TM Hub").is_err());
    assert_eq!(AppId::slugify("TM Hub 2!").as_str(), "tm-hub-2");
}

#[test]
fn effective_paths_use_defaults_then_overrides() {
    let app = record("tm-hub", "D:/src/tm-hub");
    let template = template("D:/data-root");
    let p = EffectivePaths::resolve(&app, &template);
    assert_eq!(p.manager_root, PathBuf::from("D:/src/tm-hub/.tm-app-manager"));
    assert_eq!(p.staging_root, PathBuf::from("D:/src/tm-hub/.tm-app-manager/staging"));
    assert_eq!(p.releases_root, PathBuf::from("D:/data-root/Apps/tm-hub/releases"));
    assert_eq!(p.data_root, PathBuf::from("D:/data-root/Data/tm-hub"));

    let mut over = record("tm-hub", "D:/src/tm-hub");
    over.paths.staging_root = Some(PathBuf::from("E:/fast/tm-hub"));
    over.paths.data_root = Some(PathBuf::from("E:/persist/tm-hub"));
    let p = EffectivePaths::resolve(&over, &template);
    assert_eq!(p.staging_root, PathBuf::from("E:/fast/tm-hub"));
    assert_eq!(p.data_root, PathBuf::from("E:/persist/tm-hub"));
    // staging default must not leak into releases, and overrides must not move other roots
    assert_eq!(p.releases_root, PathBuf::from("D:/data-root/Apps/tm-hub/releases"));
}

#[test]
fn path_key_round_trips_and_rejects_unknown() {
    for key in ["manager", "staging", "releases", "data", "config", "logs", "cache", "backups"] {
        assert_eq!(PathKey::parse(key).unwrap().as_str(), key);
    }
    assert!(PathKey::parse("source").is_err());
}
```

Add to `error.rs` tests: `TmError::NotFound("x".into()).code()` is `ErrorCode::NotFound` and `ErrorCode::NotFound.as_i32() == 7`.

- [ ] **Step 2: Run the tests to verify they fail**

Run: `cargo test -p tm-domain`
Expected: FAIL — `AppId`, `EffectivePaths`, `PathKey` not found.

- [ ] **Step 3: Implement the entities**

`AppId` validation: 1–64 chars, `[a-z0-9-]`, no leading/trailing `-`. `slugify` lowercases, replaces any run of non-alphanumerics with `-`, trims `-`, truncates to 64 at a `-` boundary. `EffectivePaths::resolve` follows §3.4 exactly: `manager_root` default `<source_root>/.tm-app-manager`; `staging_root` default `<manager_root>/staging` (so a `manager_root` override moves staging with it); the other six default to `<template root>/<appSlug>`, with releases at `<production_root>/<slug>/releases`.

`AppRecord` field order and JSON keys must match `docs/TM-App-Manager-Architecture-v1.md` §4.2 where they overlap (`sourceRoot`, `paths.*`). Paths serialize as strings; never add a `\\`-only form.

- [ ] **Step 4: Run the tests to verify they pass**

Run: `cargo test -p tm-domain && cargo clippy -p tm-domain --all-targets -- -D warnings`
Expected: all pass.

- [ ] **Step 5: Commit**

```bash
git add crates/tm-domain docs/cli-exit-codes.md
git commit -m "feat(domain): app identity, path keys, stack kinds and NotFound code"
```

---

### Task 2: Registry persistence that refuses to destroy a damaged file

**Files:**
- Create: `crates/tm-core/src/registry.rs`
- Modify: `crates/tm-core/src/lib.rs`, `crates/tm-core/src/settings.rs` (add `template()`)
- Test: inline `#[cfg(test)]` in `registry.rs`

**Interfaces:**
- Consumes: `write_atomic`, `AppRecord`, `AppId`, `PathTemplate`, `TmError`.
- Produces:
  - `AppRegistry { schema_version: u32, apps: Vec<AppRecord> }`, camelCase serde.
  - `pub const APP_REGISTRY_SCHEMA_VERSION: u32 = 1;` in `tm-domain`.
  - `registry_path(&dyn Platform) -> Result<PathBuf, TmError>` → `data_dir()/registry.json`.
  - `load_registry(&Path) -> Result<AppRegistry, TmError>` — missing file → `AppRegistry::default()` (version 1, no apps); unparseable file → `TmError::Config`, file untouched; newer `schema_version` → `TmError::SchemaVersion`.
  - `save_registry(&Path, &AppRegistry) -> Result<(), TmError>` — copies the existing file to `<path>.bak` first, then `write_atomic`.
  - `find_app(&AppRegistry, &AppId) -> Result<&AppRecord, TmError>` (`NotFound`).
  - `add_app(&mut AppRegistry, AppRecord) -> Result<(), TmError>` (`Config` on duplicate id).
  - `remove_app(&mut AppRegistry, &AppId) -> Result<AppRecord, TmError>`.
  - `GlobalSettings::template(&self) -> PathTemplate`.

- [ ] **Step 1: Write the failing tests**

```rust
#[test]
fn missing_file_is_an_empty_registry() { /* load from dir.join("registry.json") → apps.is_empty(), schema 1 */ }

#[test]
fn damaged_file_errors_and_is_never_rewritten() {
    let dir = tempdir();
    let path = dir.path().join("registry.json");
    fs::write(&path, b"{not json").unwrap();
    let before = fs::read(&path).unwrap();

    assert!(matches!(load_registry(&path), Err(TmError::Config(_))));
    assert_eq!(fs::read(&path).unwrap(), before);
    // no .bak is created by a failed load
    assert!(!path.with_extension("json.bak").exists());
}

#[test]
fn save_keeps_previous_file_as_backup() {
    let dir = tempdir();
    let path = dir.path().join("registry.json");
    let mut reg = AppRegistry::default();
    save_registry(&path, &reg).unwrap();
    reg.apps.push(record("a", dir.path().join("src/a")));
    save_registry(&path, &reg).unwrap();

    let backup = fs::read_to_string(path.with_extension("json.bak")).unwrap();
    assert!(backup.contains("\"apps\": []"), "{backup}");
    assert_eq!(load_registry(&path).unwrap().apps.len(), 1);
}

#[test]
fn duplicate_ids_are_rejected_without_mutating() {
    let mut reg = AppRegistry::default();
    add_app(&mut reg, record("a", PathBuf::from("D:/a"))).unwrap();
    assert!(add_app(&mut reg, record("a", PathBuf::from("D:/b"))).is_err());
    assert_eq!(reg.apps.len(), 1);
}

#[test]
fn newer_schema_is_rejected() { /* write schemaVersion 99 → TmError::SchemaVersion */ }
```

- [ ] **Step 2: Run to verify failure**

Run: `cargo test -p tm-core registry`
Expected: FAIL — module does not exist.

- [ ] **Step 3: Implement the registry**

Load uses `std::fs::read` then `serde_json::from_slice`; only `ErrorKind::NotFound` becomes an empty registry. Backup is a plain `fs::copy` before the atomic write; a failed backup aborts the save. `add_app` checks the id before pushing.

- [ ] **Step 4: Verify**

Run: `cargo test -p tm-core registry && cargo clippy -p tm-core --all-targets -- -D warnings`
Expected: pass.

- [ ] **Step 5: Commit**

```bash
git add crates/tm-core crates/tm-domain
git commit -m "feat(core): atomic app registry with backup and damaged-file guard"
```

---

### Task 3: Workspace discovery that only reads files

**Files:**
- Create: `crates/tm-core/src/discovery.rs`
- Modify: `crates/tm-core/src/lib.rs`
- Test: inline tests with fixtures under `crate::test_support::tempdir()`

**Interfaces:**
- Consumes: `StackKind`, `PackageManager`, `StackInfo`, `TmError`.
- Produces:
  - `DiscoveryReport { source_root: PathBuf, stacks: Vec<StackSuggestion> }`, camelCase serde.
  - `StackSuggestion { kind: StackKind, package_manager: Option<PackageManager>, evidence: Vec<String>, build_hint: Option<String> }`.
  - `discover(&Path) -> Result<DiscoveryReport, TmError>` — `source_root` must exist and be a directory, else `TmError::Config`.

Rules (first match wins per stack, multiple stacks may be reported):
- `nuxt.config.*` **or** `nuxt` in `package.json` dependencies/devDependencies → `Nuxt`
- `next.config.*` **or** `next` dependency → `Next`
- `vite.config.*` **or** `vite` dependency → `Vite`
- `package.json` without the above → `Node`
- `Cargo.toml` → `Rust`
- nothing → exactly one `Generic` with empty `evidence` and `build_hint: None`
- package manager from the first existing lockfile: `pnpm-lock.yaml` → `Pnpm`, `package-lock.json` → `Npm`, `yarn.lock` → `Yarn`, `bun.lockb`/`bun.lock` → `Bun`, else `None`
- `build_hint`: `"<pm> run build"` when `package.json` has a `build` script and a package manager is known; `"cargo build --release"` for Rust; `None` otherwise.

- [ ] **Step 1: Write the failing tests**

```rust
fn write(root: &Path, rel: &str, body: &str) { /* create parents + file */ }

#[test]
fn empty_folder_is_generic_without_evidence() {
    let dir = tempdir();
    let report = discover(dir.path()).unwrap();
    assert_eq!(report.stacks.len(), 1);
    assert_eq!(report.stacks[0].kind, StackKind::Generic);
    assert!(report.stacks[0].evidence.is_empty());
    assert_eq!(report.stacks[0].build_hint, None);
}

#[test]
fn nuxt_wins_over_vite_and_reads_scripts_without_running_them() {
    let dir = tempdir();
    write(dir.path(), "package.json", r#"{"dependencies":{"nuxt":"^3"},"devDependencies":{"vite":"^5"},"scripts":{"build":"rm -rf / && nuxt build"}}"#);
    write(dir.path(), "pnpm-lock.yaml", "");
    let report = discover(dir.path()).unwrap();
    let kinds: Vec<_> = report.stacks.iter().map(|s| s.kind).collect();
    assert_eq!(kinds, vec![StackKind::Nuxt]);
    assert_eq!(report.stacks[0].package_manager, Some(PackageManager::Pnpm));
    assert_eq!(report.stacks[0].build_hint.as_deref(), Some("pnpm run build"));
    assert!(report.stacks[0].evidence.contains(&"nuxt".to_string()));
}

#[test]
fn rust_and_node_can_coexist() {
    let dir = tempdir();
    write(dir.path(), "Cargo.toml", "[package]\nname=\"x\"\n");
    write(dir.path(), "package.json", r#"{"devDependencies":{"vite":"^5"}}"#);
    let kinds: Vec<_> = discover(dir.path()).unwrap().stacks.into_iter().map(|s| s.kind).collect();
    assert_eq!(kinds, vec![StackKind::Vite, StackKind::Rust]);
}

#[test]
fn missing_directory_is_a_config_error() {
    let dir = tempdir();
    assert!(matches!(discover(&dir.path().join("nope")), Err(TmError::Config(_))));
}
```

- [ ] **Step 2: Run to verify failure** — `cargo test -p tm-core discovery` → FAIL.

- [ ] **Step 3: Implement discovery**

Parse `package.json` with `serde_json::Value`; collect dependency names from `dependencies`, `devDependencies`, `peerDependencies`. Evidence holds the file name that proved the stack, plus the dependency name for package.json-only signals. Never execute anything; no process spawn, no shell.

- [ ] **Step 4: Verify** — `cargo test -p tm-core discovery && cargo clippy -p tm-core --all-targets -- -D warnings`.

- [ ] **Step 5: Commit**

```bash
git add crates/tm-core
git commit -m "feat(core): file-only workspace discovery with stack suggestions"
```

---

### Task 4: Effective path resolution and validation

**Files:**
- Create: `crates/tm-core/src/paths.rs`
- Modify: `crates/tm-core/src/lib.rs`
- Test: inline tests

**Interfaces:**
- Consumes: `EffectivePaths`, `PathTemplate`, `PathKey`, `TmError`.
- Produces:
  - `PathIssue { severity: Severity, code: IssueCode, key: PathKey, detail: String }`, camelCase serde.
  - `Severity { Warn, Fail }`.
  - `IssueCode { NotAbsolute, ParentTraversal, NotWritable, Collision, ReleasesInsideStaging, DataInsideRelease, ManagerIsSourceRoot }`, snake_case serde.
  - `validate_paths(&EffectivePaths, &Path) -> Vec<PathIssue>` (`&Path` = `source_root`).
  - `impl Display for PathIssue`.

Checks, in this order, over `manager, staging, releases, data, config, logs, cache, backups`:
1. `!is_absolute()` → `Fail/NotAbsolute`.
2. any `Component::ParentDir` → `Fail/ParentTraversal`.
3. `manager_root == source_root` (after `canonicalize` when both exist, else raw compare) → `Fail/ManagerIsSourceRoot`.
4. `releases_root` equal to or inside `staging_root` → `Fail/ReleasesInsideStaging`.
5. `data_root`, `config_root`, `logs_root`, `cache_root` or `backups_root` equal to or inside `releases_root` → `Fail/DataInsideRelease`.
6. any two roots equal → `Fail/Collision` (compare the full set pairwise; `manager_root` contains `staging_root` by default and is not a collision).
7. write probe: `create_dir_all(root)` then write and remove `.tm-write-probe`; `PermissionDenied` → `Warn/NotWritable` (`Warn` because a not-yet-mounted volume is not fatal for `show`).

- [ ] **Step 1: Write the failing tests**

```rust
#[test]
fn default_layout_has_no_fail_issues() {
    let dir = tempdir();
    let app = record("tm-hub", dir.path().join("src/tm-hub"));
    let paths = EffectivePaths::resolve(&app, &template(&dir.path().join("data-root")));
    assert!(validate_paths(&paths, &app.source_root).iter().all(|i| i.severity != Severity::Fail));
}

#[test]
fn releases_inside_staging_is_a_failure() {
    let dir = tempdir();
    let mut paths = /* resolved defaults */;
    paths.releases_root = paths.staging_root.join("releases");
    let issues = validate_paths(&paths, dir.path());
    assert!(issues.iter().any(|i| i.code == IssueCode::ReleasesInsideStaging && i.severity == Severity::Fail));
}

#[test]
fn data_inside_release_is_a_failure() {
    let mut paths = /* resolved defaults */;
    paths.data_root = paths.releases_root.join("persist");
    assert!(validate_paths(&paths, root).iter().any(|i| i.code == IssueCode::DataInsideRelease));
}

#[test]
fn parent_traversal_is_rejected_before_touching_the_disk() {
    let mut paths = /* resolved defaults */;
    paths.staging_root = PathBuf::from("D:/src/../etc/staging");
    let issues = validate_paths(&paths, root);
    assert!(issues.iter().any(|i| i.code == IssueCode::ParentTraversal));
    assert!(!PathBuf::from("D:/src/../etc/staging").exists());
}

#[test]
fn manager_root_equal_to_source_root_is_refused() {
    let dir = tempdir();
    let src = dir.path().join("app");
    fs::create_dir_all(&src).unwrap();
    let mut paths = /* resolved defaults for src */;
    paths.manager_root = src.clone();
    assert!(validate_paths(&paths, &src).iter().any(|i| i.code == IssueCode::ManagerIsSourceRoot));
}
```

- [ ] **Step 2: Run to verify failure** — `cargo test -p tm-core paths` → FAIL.

- [ ] **Step 3: Implement `validate_paths`**

Use a `contains_other(a, b)` helper comparing path prefixes after trimming trailing separators; use `a.starts_with(b)` which is component-wise on `Path` and therefore case-sensitive on Windows as well — document that as `shortcut:` in one line. Run the write probe only when `js::exists()` checks pass; skip the probe for a `ParentTraversal` or `NotAbsolute` root so validation never creates a directory from a bad path.

- [ ] **Step 4: Verify** — `cargo test -p tm-core paths && cargo clippy -p tm-core --all-targets -- -D warnings`.

- [ ] **Step 5: Commit**

```bash
git add crates/tm-core
git commit -m "feat(core): effective path resolution and structural path validation"
```

---

### Task 5: Git ignore helper with backup and diff preview

**Files:**
- Create: `crates/tm-core/src/gitignore.rs`
- Modify: `crates/tm-core/src/lib.rs`
- Test: inline tests

**Interfaces:**
- Consumes: `write_atomic`, `TmError`.
- Produces:
  - `pub const MANAGER_DIR_RULE: &str = ".tm-app-manager/";`
  - `GitIgnorePlan { file: PathBuf, rule: &'static str, already_present: bool, diff: String }`.
  - `plan_gitignore(&Path) -> Result<GitIgnorePlan, TmError>` — `TmError::Config` when `<source_root>/.git` is missing.
  - `apply_gitignore(&GitIgnorePlan) -> Result<Option<PathBuf>, TmError>` — returns the backup path, `None` when the rule was already present. Creates `.gitignore` when absent; backup is `<source_root>/.gitignore.tm-app-manager.bak` and is only written when the file already exists.

Behaviour: detect the file's line ending (CRLF if any `\r\n` present, else LF), append one blank line if the file does not end with a newline, then the rule. Existing rules are never removed or reordered. `diff` is a single `+ .tm-app-manager/` line (or `already present`).

- [ ] **Step 1: Write the failing tests**

```rust
#[test]
fn non_git_folder_is_rejected() {
    let dir = tempdir();
    assert!(matches!(plan_gitignore(dir.path()), Err(TmError::Config(_))));
}

#[test]
fn appends_rule_preserving_crlf_and_existing_rules() {
    let dir = tempdir();
    fs::create_dir_all(dir.path().join(".git")).unwrap();
    let file = dir.path().join(".gitignore");
    fs::write(&file, "node_modules/\r\n.env\r\n").unwrap();

    let plan = plan_gitignore(dir.path()).unwrap();
    assert!(!plan.already_present);
    assert_eq!(plan.diff, "+ .tm-app-manager/");
    let backup = apply_gitignore(&plan).unwrap().expect("backup");
    assert_eq!(fs::read_to_string(&backup).unwrap(), "node_modules/\r\n.env\r\n");
    assert_eq!(
        fs::read_to_string(&file).unwrap(),
        "node_modules/\r\n.env\r\n\r\n.tm-app-manager/\r\n"
    );
}

#[test]
fn existing_rule_is_idempotent() {
    let dir = tempdir();
    fs::create_dir_all(dir.path().join(".git")).unwrap();
    fs::write(dir.path().join(".gitignore"), ".tm-app-manager/\n").unwrap();
    let plan = plan_gitignore(dir.path()).unwrap();
    assert!(plan.already_present);
    assert!(apply_gitignore(&plan).unwrap().is_none());
    assert_eq!(fs::read_to_string(dir.path().join(".gitignore")).unwrap(), ".tm-app-manager/\n");
}

#[test]
fn missing_gitignore_is_created() { /* no .gitignore → apply creates it containing exactly the rule + newline */ }
```

- [ ] **Step 2: Run to verify failure** — `cargo test -p tm-core gitignore` → FAIL.

- [ ] **Step 3: Implement** — plain `read_to_string`; treat `NotFound` as empty content.

- [ ] **Step 4: Verify** — `cargo test -p tm-core gitignore && cargo clippy -p tm-core --all-targets -- -D warnings`.

- [ ] **Step 5: Commit**

```bash
git add crates/tm-core
git commit -m "feat(core): gitignore helper with backup and diff preview"
```

---

### Task 6: Source snapshot with exclusions and manifest

**Files:**
- Create: `crates/tm-core/src/snapshot.rs`
- Modify: `crates/tm-core/Cargo.toml`, `Cargo.toml` (workspace deps), `crates/tm-core/src/lib.rs`
- Test: inline tests

**Interfaces:**
- Consumes: `TmError`.
- Produces:
  - `SnapshotOptions { include: Vec<String>, exclude: Vec<String>, environment: String }` with `Default` (`environment: "dev"`, empty globs) and camelCase serde.
  - `SnapshotReport { build_id, workspace, file_count, total_bytes, skipped_symlinks, excluded_top_level: Vec<String>, git_commit: Option<String>, git_dirty: bool, manifest_path }`, camelCase serde.
  - `create_snapshot(source_root: &Path, staging_root: &Path, options: &SnapshotOptions) -> Result<SnapshotReport, TmError>`.
  - `pub const DEFAULT_EXCLUDES: &[&str]` = `[".git", "node_modules", "target", ".tm-app-manager", "dist", "build", ".next", ".nuxt", ".output", ".env", ".env.*"]`.

Layout written: `<staging_root>/<environment>/<build_id>/workspace/...` and `<...>/source_snapshot.json`.

Rules:
- Refuse (`TmError::Config`) when `canonicalize(source_root)` starts with `canonicalize(staging_root)` or when the staging root starts with the source root **unless** the staging root is `<source_root>/.tm-app-manager/staging` (the sanctioned default). Message must name both paths.
- Walk with `walkdir` and `follow_links(false)`; count and skip symlinks instead of copying.
- `exclude` globs are added on top of `DEFAULT_EXCLUDES`; `include`, when non-empty, restricts copies to matching relative paths (directories pruned only when no include glob could match inside).
- `build_id` = `YYYYMMDD-HHMMSS-<4 lowercase hex>` from `time::OffsetDateTime::now_utc()` + `uuid` prefix.
- Manifest: `schemaVersion: 1`, `buildId`, `sourcePath`, `createdAt` (RFC 3339), `gitCommit`, `gitDirty`, `options`, `files: [{ path, bytes, sha256 }]`, `excludedTopLevel`.
- Git facts: run `git -C <source_root> rev-parse HEAD` and `git -C <source_root> status --porcelain` only when `<source_root>/.git` exists; any spawn failure yields `None`/`false`, never an error.

- [ ] **Step 1: Write the failing tests**

```rust
#[test]
fn snapshot_excludes_git_node_modules_and_manager_dir() {
    let dir = tempdir();
    let src = dir.path().join("src");
    for rel in ["src/index.ts", ".git/config", "node_modules/x/index.js", ".tm-app-manager/staging/old/a.txt", ".env", ".env.local", "dist/app.js"] {
        write(&src, rel, "x");
    }
    let staging = src.join(".tm-app-manager/staging");
    let report = create_snapshot(&src, &staging, &SnapshotOptions::default()).unwrap();

    let files = copied_files(&report.workspace);
    assert_eq!(files, vec!["src/index.ts"]);
    assert_eq!(report.file_count, 1);
    assert!(report.excluded_top_level.contains(&".git".to_string()));
    assert!(!report.workspace.display().to_string().contains("staging/staging"));
}

#[test]
fn snapshot_inside_source_but_outside_default_staging_is_refused() {
    let dir = tempdir();
    let src = dir.path().join("src");
    write(&src, "a.txt", "x");
    let err = create_snapshot(&src, &src.join("build-out"), &SnapshotOptions::default()).unwrap_err();
    let msg = err.to_string();
    assert!(msg.contains("src") && msg.contains("build-out"), "{msg}");
}

#[test]
fn snapshot_outside_source_root_is_allowed() {
    let dir = tempdir();
    let src = dir.path().join("src");
    write(&src, "a.txt", "x");
    let report = create_snapshot(&src, &dir.path().join("staging"), &SnapshotOptions::default()).unwrap();
    assert_eq!(report.file_count, 1);
}

#[test]
fn symlinks_are_not_followed() {
    // creating a symlink may require privileges; skip with an explicit message when it fails
    // assert report.skipped_symlinks == 1 and the target file is absent from the workspace
}

#[test]
fn manifest_records_hashes_and_git_state() {
    let report = /* snapshot of a git repo fixture created with `git init` + one commit, then one modified file */;
    let manifest: serde_json::Value = serde_json::from_slice(&fs::read(&report.manifest_path).unwrap()).unwrap();
    assert_eq!(manifest["schemaVersion"], 1);
    assert_eq!(manifest["files"].as_array().unwrap().len(), report.file_count);
    assert!(manifest["files"][0]["sha256"].as_str().unwrap().len() == 64);
    assert_eq!(manifest["gitDirty"], true);
}

#[test]
fn include_restricts_the_copy() { /* include ["src/**"] → only src files copied */ }
```

- [ ] **Step 2: Run to verify failure** — `cargo test -p tm-core snapshot` → FAIL.

- [ ] **Step 3: Add dependencies, then implement**

Workspace `Cargo.toml`: `walkdir = "2"`, `globset = "0.4"`, `sha2 = "0.10"`, `time = { version = "0.3", features = ["formatting"] }`. `tm-core` consumes them via `workspace = true`. Hash with `sha2::Sha256` over the file bytes read once (also use that byte count for `total_bytes`).

- [ ] **Step 4: Verify** — `cargo test -p tm-core snapshot && cargo clippy -p tm-core --all-targets -- -D warnings`.

- [ ] **Step 5: Commit**

```bash
git add Cargo.toml Cargo.lock crates/tm-core
git commit -m "feat(core): source snapshot with exclusions, hashes and git state"
```

---

### Task 7: CLI `discover` and `app add|list|show|remove`

**Files:**
- Create: `crates/tm-cli/src/app_cmd.rs`
- Modify: `crates/tm-cli/src/main.rs`, `crates/tm-cli/src/output.rs`
- Test: `crates/tm-cli/tests/cli.rs`

**Interfaces:**
- Consumes: `registry_path`, `load_registry`, `save_registry`, `add_app`, `remove_app`, `find_app`, `discover`, `validate_paths`, `EffectivePaths::resolve`, `default_settings`/`load_settings`.
- Produces: subcommands and exit codes; `AppSummary` JSON on stdout (`id`, `name`, `sourceRoot`, `stack`, `effectivePaths`) for `--json`.

CLI shape:
```
tm-app discover <path> [--json]
tm-app app add --source <path> [--id <slug>] [--name <name>] [--tag <tag>]... [--json]
tm-app app list [--json]
tm-app app show <id> [--json]
tm-app app remove <id> [--json]
```

Rules: `--source` is canonicalized and must be an existing directory; `--id` defaults to `AppId::slugify(name)` where `name` defaults to the folder name; `--tag` defaults to the sorted detected stack kinds; `stack` is the first discovery suggestion. `add` fails with `Config` (3) when any `validate_paths` issue has `Severity::Fail`. `show` prints the effective paths, the stack evidence and the validation issues. `remove` prints the removed record and saves. Human output goes to stdout; logs and errors to stderr.

- [ ] **Step 1: Write the failing integration tests**

Use a helper that creates a unique root under `target/test-tmp/cli-<test-name>-<pid>`, sets `TM_APP_MANAGER_ROOT`, and runs `env!("CARGO_BIN_EXE_tm-app")`:

```rust
#[test]
fn add_list_show_remove_round_trip() {
    let fx = Fixture::new("app-round-trip");
    let src = fx.write_project("tm-hub", &[("package.json", r#"{"dependencies":{"nuxt":"^3"}}"#)]);

    let out = fx.run(&["app", "add", "--source", src.to_str().unwrap(), "--json"]);
    assert_eq!(out.status.code(), Some(0));
    let added: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(added["id"], "tm-hub");
    assert_eq!(added["stack"]["kind"], "nuxt");
    assert_eq!(added["effectivePaths"]["stagingRoot"], src.join(".tm-app-manager/staging").to_str().unwrap().replace('\\', "/"));

    let out = fx.run(&["app", "list", "--json"]);
    let list: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(list.as_array().unwrap().len(), 1);

    assert_eq!(fx.run(&["app", "show", "tm-hub"]).status.code(), Some(0));
    let out = fx.run(&["app", "remove", "tm-hub", "--json"]);
    assert_eq!(out.status.code(), Some(0));
    assert!(fx.run(&["app", "list", "--json"]).stdout.is_empty() || fx.run(&["app", "list", "--json"]).stdout == b"[]\n");
}

#[test]
fn unknown_app_exits_7() {
    let fx = Fixture::new("app-missing");
    assert_eq!(fx.run(&["app", "show", "nope"]).status.code(), Some(7));
}

#[test]
fn duplicate_id_exits_3_and_registry_is_unchanged() { /* add twice → 3, then list still has 1 */ }

#[test]
fn damaged_registry_is_reported_not_overwritten() {
    let fx = Fixture::new("app-damaged");
    let registry = fx.root.join("data/registry.json");
    fs::create_dir_all(registry.parent().unwrap()).unwrap();
    fs::write(&registry, b"{oops").unwrap();
    let before = fs::read(&registry).unwrap();

    let out = fx.run(&["app", "list"]);
    assert_eq!(out.status.code(), Some(3));
    assert_eq!(fs::read(&registry).unwrap(), before);
}
```

- [ ] **Step 2: Run to verify failure** — `cargo test -p tm-cli` → FAIL (unknown subcommand).

- [ ] **Step 3: Implement** — add the subcommands to `Command`, dispatch to `app_cmd`; reuse `print_checks`-style plain output helpers. Paths printed in human mode use `display()`; JSON serializes through `PathBuf`'s string form (forward slashes only on Windows via `serde` of `PathBuf` — do not hand-format).

- [ ] **Step 4: Verify** — `cargo test -p tm-cli && cargo clippy -p tm-cli --all-targets -- -D warnings`.

- [ ] **Step 5: Commit**

```bash
git add crates/tm-cli
git commit -m "feat(cli): discover and app add/list/show/remove"
```

---

### Task 8: CLI path overrides, validate, gitignore and snapshot

**Files:**
- Modify: `crates/tm-cli/src/app_cmd.rs`, `crates/tm-cli/src/main.rs`, `crates/tm-cli/src/output.rs`
- Test: `crates/tm-cli/tests/cli.rs`

**Interfaces:**
- Consumes: everything from Tasks 4–7.
- Produces:
```
tm-app app path set <id> <key> <path> [--json]
tm-app app path reset <id> [<key>] [--json]
tm-app app validate <id> [--json]
tm-app app gitignore <id> [--apply] [--json]
tm-app app snapshot <id> [--env dev|staging|prod] [--json]
```

- `path set`: value must be absolute (`Config` otherwise); writes only that override; other overrides untouched; `--json` prints the recomputed effective paths.
- `path reset` with no key clears all overrides; with a key clears one.
- `validate` prints issues ordered `Fail` first; exit `3` when any `Fail`, `0` otherwise (warnings do not fail).
- `gitignore` without `--apply` prints the diff and exits `0`; with `--apply` prints the backup path (or `already present`).
- `snapshot` resolves staging from the registry, calls `create_snapshot`, prints `buildId`, `workspace` and `fileCount`.

- [ ] **Step 1: Write the failing integration tests**

```rust
#[test]
fn paths_can_be_customized_independently_per_app() {
    let fx = Fixture::new("paths-two-apps");
    let a = fx.write_project("a", &[("package.json", "{}")]);
    let b = fx.write_project("b", &[("package.json", "{}")]);
    fx.run(&["app", "add", "--source", a.to_str().unwrap()]);
    fx.run(&["app", "add", "--source", b.to_str().unwrap()]);

    let custom = fx.root.join("staging-a");
    assert_eq!(fx.run(&["app", "path", "set", "a", "staging", custom.to_str().unwrap()]).status.code(), Some(0));
    let a_paths = fx.json(&["app", "show", "a"]);
    let b_paths = fx.json(&["app", "show", "b"]);
    assert_eq!(a_paths["effectivePaths"]["stagingRoot"], custom.to_str().unwrap().replace('\\', "/"));
    assert_eq!(b_paths["effectivePaths"]["stagingRoot"], b.join(".tm-app-manager/staging").to_str().unwrap().replace('\\', "/"));

    fx.run(&["app", "path", "reset", "a", "staging"]);
    assert_eq!(fx.json(&["app", "show", "a"])["effectivePaths"]["stagingRoot"], a.join(".tm-app-manager/staging").to_str().unwrap().replace('\\', "/"));
}

#[test]
fn relative_path_override_is_rejected() {
    let fx = Fixture::new("paths-relative");
    /* add app, then `path set a data ./relative` → exit 3, override unchanged */
}

#[test]
fn validate_fails_on_nested_roots() {
    let fx = Fixture::new("paths-validate");
    /* add app, set data to <releasesRoot>/persist → `app validate` exit 3 and mentions dataInsideRelease */
}

#[test]
fn snapshot_exit_criteria() {
    let fx = Fixture::new("snapshot-cli");
    let src = fx.write_project("app", &[("src/main.ts", "x"), (".git/config", "x"), ("node_modules/a.js", "x")]);
    fx.run(&["app", "add", "--source", src.to_str().unwrap()]);

    let out = fx.run(&["app", "snapshot", "app", "--json"]);
    assert_eq!(out.status.code(), Some(0));
    let report: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
    let workspace = PathBuf::from(report["workspace"].as_str().unwrap());
    assert!(workspace.starts_with(src.join(".tm-app-manager/staging")));
    assert!(!workspace.join(".git").exists());
    assert!(!workspace.join("node_modules").exists());
    assert!(workspace.join("src/main.ts").exists());
}

#[test]
fn gitignore_apply_is_explicit_and_backed_up() {
    let fx = Fixture::new("gitignore-cli");
    let src = fx.write_project("repo", &[(".git/HEAD", "ref: refs/heads/main\n"), (".gitignore", "node_modules/\n")]);
    fx.run(&["app", "add", "--source", src.to_str().unwrap()]);

    let dry = fx.run(&["app", "gitignore", "repo"]);
    assert_eq!(dry.status.code(), Some(0));
    assert_eq!(fs::read_to_string(src.join(".gitignore")).unwrap(), "node_modules/\n");

    assert_eq!(fx.run(&["app", "gitignore", "repo", "--apply"]).status.code(), Some(0));
    assert_eq!(fs::read_to_string(src.join(".gitignore")).unwrap(), "node_modules/\n\n.tm-app-manager/\n");
    assert_eq!(fs::read_to_string(src.join(".gitignore.tm-app-manager.bak")).unwrap(), "node_modules/\n");
}
```

- [ ] **Step 2: Run to verify failure** — `cargo test -p tm-cli` → FAIL.

- [ ] **Step 3: Implement** — `PathKey::parse` drives `path set/reset`; unknown key is a clap value-parser error (exit 2, not 3) via `#[arg(value_parser = PathKey::parse)]`.

- [ ] **Step 4: Verify** — `cargo test -p tm-cli && cargo clippy -p tm-cli --all-targets -- -D warnings`.

- [ ] **Step 5: Commit**

```bash
git add crates/tm-cli
git commit -m "feat(cli): per-app path overrides, validation, gitignore and snapshot"
```

---

### Task 9: Desktop app list from the real registry

**Files:**
- Modify: `apps/desktop/src-tauri/src/lib.rs`, `apps/desktop/src/lib/ipc.ts`, `apps/desktop/src/App.tsx`, `apps/desktop/src/components/EmptyState.tsx`
- Create: `apps/desktop/src/components/AppList.tsx`, `apps/desktop/src/components/AppList.test.tsx`
- Test: `apps/desktop/src/components/AppList.test.tsx`, existing `App.test.tsx`

**Interfaces:**
- Consumes: `load_registry`, `registry_path`, `EffectivePaths::resolve`, `load_settings`/`default_settings`.
- Produces:
  - Tauri command `list_apps() -> Result<Vec<AppSummary>, String>`, `AppSummary { id, name, sourceRoot, stackKind, stagingRoot, releasesRoot }` camelCase.
  - `fetchApps(): Promise<AppSummary[]>` in `ipc.ts`.
  - `AppList` renders a table: name, stack, source root, staging root. No status column, no Run/Stop buttons.

Rules: a registry read error is shown as an error message, never as an empty list. An empty registry keeps the Phase 0 empty state. `App.test.tsx` must mock both commands; the existing assertion that no "Add App" button exists stays.

- [ ] **Step 1: Write the failing tests**

```tsx
it('renders rows from the registry, without inventing status', async () => {
  invokeMock.mockImplementation((cmd: string) =>
    cmd === 'list_apps'
      ? Promise.resolve([{ id: 'tm-hub', name: 'TM Hub', sourceRoot: 'D:/src/tm-hub', stackKind: 'nuxt', stagingRoot: 'D:/src/tm-hub/.tm-app-manager/staging', releasesRoot: 'D:/TM/Apps/tm-hub/releases' }])
      : Promise.resolve({ version: '0.1.0', schemaVersion: 1, platform: 'windows', healthy: true }),
  )
  render(<AppList />)
  expect(await screen.findByText('TM Hub')).toBeInTheDocument()
  expect(screen.getByText('nuxt')).toBeInTheDocument()
  expect(screen.queryByText(/running|healthy/i)).not.toBeInTheDocument()
})

it('shows the registry error instead of an empty list', async () => {
  invokeMock.mockImplementation((cmd: string) => cmd === 'list_apps' ? Promise.reject('damaged registry') : Promise.resolve({ /* core info */ }))
  render(<AppList />)
  expect(await screen.findByRole('alert')).toHaveTextContent('damaged registry')
})
```

- [ ] **Step 2: Run to verify failure** — `pnpm -C apps/desktop test` → FAIL (component missing).

- [ ] **Step 3: Implement** — the command mirrors `core_info`'s shape; `App.tsx` fetches apps after core info and renders `<AppList apps={apps} />` when `apps.length > 0`, otherwise `<EmptyState core={core} />`. Stack kind is displayed as returned by Core; no mapping table in React.

- [ ] **Step 4: Verify**

Run:
```
pnpm -C apps/desktop test
pnpm -C apps/desktop lint
pnpm -C apps/desktop build
cargo build --manifest-path apps/desktop/src-tauri/Cargo.toml
```
Expected: all pass; the build compiles the new command.

- [ ] **Step 5: Commit**

```bash
git add apps/desktop
git commit -m "feat(desktop): app list backed by the real registry"
```

---

### Task 10: ADR, changelog, report and full exit check

**Files:**
- Create: `docs/decisions/0002-phase-1-path-and-gui-split.md`, `docs/reports/phase-1.md`
- Modify: `CHANGELOG.md`, `README.md`, `crates/tm-core/README.md`, `crates/tm-domain/README.md` (add new modules to the responsibility line)
- Test: none new; the check runs the whole suite

**Interfaces:** none.

- [ ] **Step 1: Write ADR 0002**

Record: (a) registry as versioned JSON at `<data>/registry.json` with `.bak`, SQLite deferred until release/deploy records exist; (b) GUI path picker, per-path editing, open-folder and reset-to-default stay in Phase 4 — Core already exposes `path set/reset` and `validate`, so the GUI is a thin adapter and Phase 1 stays verifiable from the CLI; (c) `NotFound = 7` added to the exit-code contract; (d) staging-inside-source is allowed only at the sanctioned `.tm-app-manager/staging` path.

- [ ] **Step 2: Update CHANGELOG and README**

`[Unreleased]` gains: registry, discovery, per-app paths + validation, gitignore helper, snapshot, four new CLI command groups, `list_apps` in the shell. README crate table adds the new modules and the Phase 1 commands.

- [ ] **Step 3: Write `docs/reports/phase-1.md`**

Same structure as `phase-0.md`: modules, key files, decisions + reasons, real command output, unresolved problems, risks, next phase. The "real command output" table may only contain output actually produced.

- [ ] **Step 4: Run the full check**

```
cargo fmt --all --check
cargo clippy --all-targets --all-features -- -D warnings
cargo test --workspace
pnpm -C apps/desktop lint
pnpm -C apps/desktop test
pnpm -C apps/desktop build
```
Expected: exit 0 each; record the test counts in the report.

- [ ] **Step 5: Verify the spec's Phase 1 exit criterion by hand**

```
# two projects, independent paths, snapshot exclusions
cargo run -p tm-cli -- app add --source <project-a>
cargo run -p tm-cli -- app add --source <project-b>
cargo run -p tm-cli -- app path set <b> staging <other-dir>
cargo run -p tm-cli -- app snapshot <a>
```
Confirm in the printed workspace: no `.git`, no `node_modules`, no `.tm-app-manager`. Paste the real output into the report.

- [ ] **Step 6: Commit**

```bash
git add docs CHANGELOG.md README.md crates/*/README.md
git commit -m "docs: phase 1 report, ADR 0002, changelog and readme updates"
```

---

## Exit criteria (spec §16 Phase 1)

- [ ] Two projects registered; each keeps its own path overrides and its own defaults for the rest.
- [ ] `app snapshot` copies neither `.git`, `node_modules` nor `.tm-app-manager/staging` into the snapshot.
- [ ] A damaged registry blocks writes and leaves the file unchanged.
- [ ] `app validate` fails on `releases` inside `staging`, `data` inside `releases`, and `managerRoot == sourceRoot`.
- [ ] GUI lists the registered apps from Core; empty registry still shows the Phase 0 empty state.
- [ ] CLI and GUI agree because both call the same `tm-core` functions.

## Deliberately not in this phase

- Native folder picker, per-path editing UI, open-folder, reset-to-default button (Phase 4; ADR 0002).
- SQLite registry, release/deployment records, audit events (Phase 3).
- Any build, process, port or deploy command (Phase 2–3).
