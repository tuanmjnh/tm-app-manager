# TM App Manager — Architecture & Implementation Specification v1

> **Tài liệu triển khai dành cho AI Coding Agent**  
> Project: `tm-app-manager`  
> Loại ứng dụng: Cross-platform Local Application, Build & Release Manager  
> Kiến trúc: Rust Core + CLI + Tauri Desktop GUI  
> UI: Linear Flat Glassmorphism + Bento UI, hỗ trợ Dark/Light Mode  
> Trạng thái: Architecture baseline — triển khai theo phase, không tự ý mở rộng phạm vi

---

## 0. Mục tiêu và quyết định kiến trúc

Xây dựng `tm-app-manager` thành công cụ quản lý vòng đời ứng dụng chạy trên máy cá nhân hoặc máy chủ riêng. Ứng dụng phải hỗ trợ:

- Quản lý nhiều project Node.js, Nuxt, Next.js, React, Rust và project dùng custom command.
- Quản lý các môi trường **DEV / STAGING / PROD** độc lập.
- Build và kiểm tra bản mới trong staging mà không làm thay đổi source đang phát triển hoặc Production đang chạy.
- Quản lý đường dẫn theo từng app; mỗi app có thể dùng thư mục staging, releases, data, logs, cache và backups riêng.
- Mặc định đặt staging bên trong thư mục của chính app tại `.tm-app-manager/staging`.
- Quản lý port, process, health check, release history, deploy và rollback.
- Có CLI độc lập và GUI desktop dùng chung một Rust Core Engine.
- Thiết kế platform adapter để hỗ trợ Windows trước, sau đó Linux và macOS.
- Có kiến trúc Network/Ingress để sau này gắn domain, HTTPS, reverse proxy và tunnel; không bắt buộc bật public access trong V1.

### 0.1. Nguyên tắc không được vi phạm

1. **Một Core, hai giao diện:** CLI và GUI gọi cùng use-case/API trong Rust Core; không viết lại nghiệp vụ trong React.
2. **Per-app configuration:** đường dẫn, command, port, health check và chính sách release được cấu hình độc lập theo từng app.
3. **Staging nằm trong app theo mặc định:** `<source_root>/.tm-app-manager/staging`. Cho phép người dùng đổi sang vị trí khác trong Settings.
4. **Staging phải cô lập:** build trong workspace/snapshot riêng, không build đè trực tiếp vào source folder và không build trực tiếp vào release đang chạy.
5. **Production tách khỏi source:** release Production mặc định nằm ngoài source root; đường dẫn có thể tùy chỉnh theo từng app.
6. **Persistent data tách release:** database files, uploads, user data, runtime config và secrets không được lưu trong release folder.
7. **Không tự ý chạy script phát hiện được:** AI/Manager chỉ gợi ý command; người dùng phải xác nhận trước lần chạy đầu tiên.
8. **Không kill process không thuộc quyền quản lý:** xác minh PID, process start time và executable/command identity trước khi stop.
9. **Không public management plane mặc định:** API quản trị chỉ bind localhost hoặc private interface; không tự mở port ra Internet.
10. **Không tự xóa dữ liệu:** cleanup phải có preview, retention policy và xác nhận; không xóa current release hoặc release đang chạy.
11. **Không hardcode ổ đĩa Windows:** mọi đường dẫn dùng Path API và được lưu theo platform.
12. **Mọi thao tác deploy phải có journal/audit record:** ghi nhận trạng thái trước/sau và kết quả rollback.

### 0.2. Ngoài phạm vi V1

- Không xây dựng CI/CD server hoặc cloud build service.
- Không yêu cầu Docker/Kubernetes.
- Không xây dựng hệ thống multi-user SaaS.
- Không bắt buộc remote management hoặc public API.
- Không tự động tạo/sửa DNS record.
- Không tự động cấu hình router/firewall.
- Không chạy arbitrary shell command từ remote request.
- Không thay thế IDE, Git client, package manager hoặc system service manager.

---

## 1. Công nghệ và nền tảng

### 1.1. Stack được chốt

| Layer | Công nghệ | Vai trò |
|---|---|---|
| Core | Rust stable | Domain logic và use cases |
| Async runtime | Tokio | Async process, I/O, task orchestration |
| CLI | Clap | CLI commands, args, subcommands |
| Desktop | Tauri 2 | Desktop shell và Rust bridge |
| Frontend | React + TypeScript + Vite | GUI |
| Styling | Tailwind CSS | Design tokens và layout |
| Components | shadcn/ui hoặc component tương đương | Accessible UI primitives |
| Icons | Lucide | Icon system thống nhất |
| Serialization | Serde + serde_json | Registry, manifest, event payload |
| Config validation | JSON Schema + Rust validation | Kiểm tra manifest/config |
| Logging | tracing + tracing-subscriber | Structured logs |
| Process inventory | sysinfo kết hợp native adapter | PID, CPU, memory, process metadata |
| Database | SQLite, tùy chọn trong V1 | Lịch sử, event, deployment journal |
| Secret storage | OS credential store/keyring adapter | Lưu token/password/secret |
| Testing | cargo test, Vitest, Playwright/Tauri test phù hợp | Core và GUI testing |

Không pin phiên bản thư viện cũ theo tài liệu này. AI phải kiểm tra phiên bản stable tương thích mới nhất tại thời điểm triển khai, ghi phiên bản vào lockfiles và không tự nâng major version giữa một phase nếu chưa có lý do kỹ thuật.

### 1.2. Hỗ trợ hệ điều hành

- **V1 target:** Windows 10/11 64-bit.
- **V1 architecture:** không sử dụng Windows-only API trong domain/core logic.
- **V2 target:** Linux desktop/server.
- **V3 target:** macOS.

Mọi khác biệt OS phải nằm trong `platform-adapters` hoặc crate tương ứng. Không dùng `D:\` trong code; ví dụ đường dẫn Windows chỉ dùng trong docs/config mẫu.

### 1.3. Rust workspace

Sử dụng Cargo workspace. Mỗi crate có trách nhiệm nhỏ, có public interface rõ ràng. Tránh chia quá nhỏ gây phức tạp không cần thiết.

---

## 2. Repository structure

Đề xuất cấu trúc ban đầu:

```text
tm-app-manager/
├── Cargo.toml
├── Cargo.lock
├── package.json
├── pnpm-lock.yaml
├── README.md
├── LICENSE
├── .gitignore
│
├── crates/
│   ├── tm-domain/               # Entities, value objects, domain errors
│   ├── tm-config/               # Config loading, schema validation, migrations
│   ├── tm-registry/             # App registry and path settings
│   ├── tm-workspace/            # Discovery, source snapshot, staging workspace
│   ├── tm-build/                # Build adapters and build execution
│   ├── tm-runtime/              # Process lifecycle and environment variables
│   ├── tm-port/                 # Port allocation, reservation and conflict checks
│   ├── tm-health/               # HTTP/TCP/process health checks
│   ├── tm-release/              # Artifact manifest and immutable releases
│   ├── tm-deploy/               # Deployment transaction and rollback
│   ├── tm-storage/              # Per-app storage roots and filesystem operations
│   ├── tm-logs/                 # Structured logs, streaming and retention
│   ├── tm-network/              # Ingress abstraction; no public exposure by default
│   ├── tm-platform/             # OS abstraction interfaces
│   ├── tm-platform-windows/     # Windows process and filesystem implementation
│   ├── tm-platform-linux/       # Linux adapter placeholder / later phase
│   ├── tm-platform-macos/       # macOS adapter placeholder / later phase
│   ├── tm-app-core/             # Use cases/application services; facade for UI/CLI
│   └── tm-cli/                  # Binary: tm-app
│
├── apps/
│   └── desktop/
│       ├── src/                 # React UI
│       ├── src-tauri/
│       │   ├── src/             # Tauri commands, events, app bootstrap
│       │   ├── capabilities/    # Least-privilege Tauri permissions
│       │   └── tauri.conf.json
│       ├── index.html
│       ├── package.json
│       └── vite.config.ts
│
├── schemas/
│   ├── app-manifest.schema.json
│   ├── global-settings.schema.json
│   └── release-manifest.schema.json
│
├── docs/
│   ├── architecture/
│   ├── guides/
│   ├── adapters/
│   └── decisions/
│
├── tests/
│   ├── fixtures/
│   ├── integration/
│   └── e2e/
│
└── scripts/
```

### 2.1. Dependency direction

- `tm-domain` không phụ thuộc vào Tauri, CLI, SQLite hoặc OS-specific crates.
- `tm-app-core` phụ thuộc domain interfaces và điều phối use cases.
- Infrastructure crates implement traits/interfaces được định nghĩa trong domain hoặc app-core.
- `tm-cli` và Tauri chỉ là delivery adapters.
- React không gọi filesystem, process hoặc network API trực tiếp; mọi thao tác quản trị phải đi qua Tauri command/event.
- `tm-network` chỉ quản lý cấu hình và trạng thái ingress; không được tự bật public endpoint khi chưa có cấu hình và sự chấp thuận rõ ràng.

---

## 3. Storage & Workspace Manager — yêu cầu ưu tiên cao

Đây là module quan trọng. Người dùng phải tùy chỉnh được đường dẫn ở cấp global và cấp từng app.

### 3.1. Hai tầng cấu hình đường dẫn

**Global Settings** định nghĩa default roots và template.  
**App Settings** có thể override bất kỳ root nào cho từng ứng dụng.

Thứ tự ưu tiên:

```text
App-specific path override
          ↓ nếu chưa cấu hình
Global path template/default
          ↓ nếu chưa cấu hình
Platform default
```

Khi app đã được đăng ký, đường dẫn hiệu lực phải được resolve thành đường dẫn tuyệt đối và hiển thị trong UI. Không âm thầm đổi đường dẫn đã lưu khi người dùng di chuyển project.

### 3.2. Default path policy

**Bắt buộc:** staging mặc định nằm bên trong thư mục của app:

```text
<source_root>/
└── .tm-app-manager/
    └── staging/
        └── <environment>/
            └── <build_id>/
                ├── workspace/       # Source snapshot để build
                ├── artifact/        # Kết quả build/package
                ├── build.log
                └── build-manifest.json
```

Ví dụ:

```text
D:\Applications\tm-hub\
├── app source files...
└── .tm-app-manager\
    └── staging\
        ├── dev\
        ├── staging\
        └── builds\
            ├── 20261213-090000-a1b2\
            └── 20261213-101500-c3d4\
```

Không dùng một `D:\staging` global làm default. Người dùng vẫn có thể đặt staging của từng app sang ổ khác nếu muốn.

### 3.3. Lý do staging phải có workspace snapshot

Không chạy lệnh build trực tiếp trong source root. Build phải chạy trên một source snapshot/copy độc lập nằm trong staging workspace để:

- Không làm thay đổi file source đang được chỉnh sửa.
- Không làm hỏng build cache hoặc output đang dùng bởi DEV/PROD.
- Không để output của lần build trước tác động tới lần build tiếp theo.
- Cho phép chạy nhiều build khác app đồng thời.
- Giữ lại log, input snapshot và build artifact để kiểm tra.

Quy tắc tạo snapshot:

- Bỏ qua `.git`, `node_modules`, thư mục build output cũ và `.tm-app-manager` của source.
- Hỗ trợ include/exclude glob per app.
- File `.env*` và secret không được copy mặc định. Secret phải lấy từ secret store và inject vào process environment khi người dùng đã cho phép.
- Có lựa chọn giữ file untracked/modified từ working tree; mặc định tạo snapshot từ working tree hiện tại nhưng hiển thị cảnh báo nếu phát hiện thay đổi chưa commit.
- Ghi `source_snapshot.json` gồm timestamp, source path, Git commit (nếu có), dirty state, file manifest/hash và build config version.
- Không hardlink các file có thể bị build tool sửa. Có thể dùng copy-on-write/reflink khi platform hỗ trợ; fallback sang copy an toàn.

### 3.4. Các path settings của từng app

Mỗi app cần có những đường dẫn sau:

| Key | Ý nghĩa | Default |
|---|---|---|
| `sourceRoot` | Thư mục source gốc | Chọn khi Add App |
| `managerRoot` | Dữ liệu riêng của App Manager cho app | `${sourceRoot}/.tm-app-manager` |
| `stagingRoot` | Build workspace và artifact tạm | `${managerRoot}/staging` |
| `releasesRoot` | Các release Production bất biến | `${global.productionRoot}/${appSlug}/releases` |
| `dataRoot` | Persistent data | `${global.dataRoot}/${appSlug}` |
| `configRoot` | Runtime config không bí mật | `${global.configRoot}/${appSlug}` |
| `secretsRef` | Tham chiếu secret store | OS credential store |
| `logsRoot` | Log runtime và build | `${global.logsRoot}/${appSlug}` |
| `cacheRoot` | Cache riêng của app | `${global.cacheRoot}/${appSlug}` |
| `backupsRoot` | Backup metadata/config/data theo policy | `${global.backupsRoot}/${appSlug}` |

Các default global phải được cấu hình và có thể thay đổi trong Settings. Khi `stagingRoot` không được override, luôn resolve về `${sourceRoot}/.tm-app-manager/staging`.

### 3.5. UI path picker và path validation

Mỗi field đường dẫn phải có:

- Text field hiển thị full path.
- Browse button mở native folder picker.
- Open folder action.
- Validate action.
- Hiển thị tồn tại/chưa tồn tại, quyền ghi, dung lượng trống (nếu lấy được), filesystem và lỗi permission.
- Nút Reset to default.
- Preview cấu trúc folder trước khi tạo.

Path validation cần phát hiện:

- Path rỗng, không hợp lệ hoặc không thể canonicalize.
- Thư mục không có quyền đọc/ghi.
- Đường dẫn nằm trên volume không sẵn sàng.
- Path collision giữa staging/release/data/logs.
- `releasesRoot` trùng hoặc nằm bên trong `stagingRoot`.
- `dataRoot` nằm bên trong release folder.
- `sourceRoot` vô tình trỏ đến `.tm-app-manager` hoặc thư mục release.
- Path traversal, symlink/junction escape hoặc thư mục nguồn có nguy cơ bị xóa khi cleanup.

Không chặn staging ở trong source root vì đây là default có chủ đích. Tuy nhiên, app phải cảnh báo nếu staging chưa được loại khỏi Git/build/watch context.

### 3.6. Git ignore và build exclusions

Khi phát hiện Git repo, hiển thị action:

`Add .tm-app-manager/ to .gitignore`

Chỉ thực hiện khi người dùng xác nhận. Trước khi sửa:

- Backup `.gitignore` hiện tại.
- Không xóa hoặc rewrite các rule hiện hữu.
- Chỉ append rule nếu chưa có.
- Hiển thị diff.

Nếu người dùng không muốn thay đổi file dùng chung, có thể chọn local `.git/info/exclude` nếu repo hỗ trợ.

Build snapshot luôn loại trừ `.tm-app-manager` để tránh recursive copy và tránh đưa staging/release vào artifact.

### 3.7. Cleanup policy

- Cleanup staging chỉ xóa build workspace cũ đã không còn process sử dụng.
- Không xóa log của build thất bại trước khi retention hết hạn.
- Không xóa current release, active release hoặc release được đánh dấu pinned.
- Preview danh sách, kích thước và thời gian trước khi cleanup.
- Cho phép per-app retention: số build staging giữ lại, số release giữ lại, số ngày giữ log.
- Mặc định giữ tối thiểu 3 release Production gần nhất; cho phép tùy chỉnh.

---

## 4. App Registry và App Manifest

### 4.1. Discovery

Workspace Discovery hỗ trợ scan folder được người dùng chọn. Không scan toàn bộ ổ đĩa tự động.

Nhận diện ban đầu:

- Node.js: `package.json`, lockfile.
- Nuxt: Nuxt dependency/config.
- Next.js: Next dependency/config.
- Vite/React: Vite config và package metadata.
- Rust: `Cargo.toml`.
- Generic: user-defined build/start commands.

Discovery chỉ đưa ra gợi ý. Không tự chạy scripts trong `package.json`, Cargo build scripts hoặc custom commands trước khi người dùng duyệt.

### 4.2. App Manifest mẫu

Schema thực tế phải được kiểm tra bằng JSON Schema và Rust validation. Đây là mẫu định hướng:

```json
{
  "schemaVersion": 1,
  "app": {
    "id": "tm-hub",
    "name": "TM Hub",
    "description": "TM Hub Control Plane",
    "sourceRoot": "D:/Applications/tm-hub",
    "tags": ["node", "nuxt", "service"]
  },
  "paths": {
    "managerRoot": null,
    "stagingRoot": null,
    "releasesRoot": "D:/TM-App-Manager/Apps/tm-hub/releases",
    "dataRoot": "D:/TM-App-Manager/Data/tm-hub",
    "configRoot": "D:/TM-App-Manager/Config/tm-hub",
    "logsRoot": "D:/TM-App-Manager/Logs/tm-hub",
    "cacheRoot": "D:/TM-App-Manager/Cache/tm-hub",
    "backupsRoot": "D:/TM-App-Manager/Backups/tm-hub"
  },
  "runtime": {
    "type": "node",
    "workingDirectory": "${RELEASE_DIR}",
    "command": "node",
    "args": [".output/server/index.mjs"],
    "bindHost": "127.0.0.1",
    "portEnv": "PORT"
  },
  "build": {
    "adapter": "node-package-script",
    "packageManager": "pnpm",
    "command": "pnpm",
    "args": ["run", "build"],
    "workingDirectory": "${STAGING_WORKSPACE}",
    "artifactIncludes": [".output/**"],
    "artifactExcludes": [".env*", "node_modules/**", ".git/**"]
  },
  "environments": {
    "dev": { "enabled": true, "port": 3000 },
    "staging": { "enabled": true, "port": 3100 },
    "prod": { "enabled": true, "port": 3200 }
  },
  "healthCheck": {
    "type": "http",
    "path": "/health",
    "timeoutSeconds": 10,
    "intervalSeconds": 3,
    "failureThreshold": 5
  },
  "releasePolicy": {
    "retainCount": 5,
    "requireHealthCheck": true,
    "allowRollback": true
  }
}
```

Implementation notes:

- `null` path means resolve default; persist effective paths separately in runtime state, not by silently rewriting user config.
- Do not interpolate arbitrary environment variables in paths without allowlist and explicit resolution rules.
- `command` and `args` must be an argument array, not a shell string, wherever possible.
- If a script requires shell features, use an explicit shell adapter and show the full command to the user.
- Secret values never appear in this manifest; only secret references.
- `runtime.workingDirectory` and placeholders must be parsed from a fixed allowlist such as `${RELEASE_DIR}`, `${APP_ROOT}`, `${DATA_DIR}`, `${CONFIG_DIR}`.

### 4.3. Registry persistence

V1 may store registry as versioned JSON files or SQLite. Recommended:

- SQLite for app registry metadata, build/release records, deployment transactions and audit events.
- JSON export/import for portability and backup.
- If a JSON registry file is used, write atomically to temp file, fsync where supported, replace original and keep a backup.
- Failed parse must never be treated as empty registry and must never overwrite the damaged file automatically.
- Use migrations and schema version.

---

## 5. Runtime and Process Manager

### 5.1. Environments

| Environment | Source of executable | Purpose |
|---|---|---|
| DEV | Source root | Development and hot reload |
| STAGING | Staging artifact/release candidate | Validate new build |
| PROD | Immutable release directory | Stable production runtime |

Each environment has independent:

- Process instance and PID metadata.
- Port allocation.
- Environment variables and secret references.
- Working directory.
- stdout/stderr logs.
- Health check.
- Start/stop/restart state.

### 5.2. Process identity and safe stop

Persist:

- PID.
- Process start time (monotonic/system value as available).
- Executable canonical path.
- Command line fingerprint (redact secret values).
- App ID + environment ID.
- Process group/job identifier if available.
- Launch timestamp.

Before stop/restart:

1. Confirm PID still exists.
2. Confirm process start time matches recorded identity.
3. Confirm executable/command identity matches expected app.
4. Stop gracefully (signal/CTRL event where supported).
5. Wait for configured timeout.
6. Force terminate only the process tree/group owned by App Manager.

Windows implementation should use Job Objects or equivalent owned process-tree tracking. Linux/macOS use process groups/signals and platform-specific safe semantics. Never call broad `taskkill` or kill by process name without identity validation.

### 5.3. Runtime environment variables

Merge order:

1. Platform defaults.
2. App defaults.
3. Environment-specific values.
4. Secret references resolved at launch time.
5. System-reserved values (`TM_APP_ID`, `TM_ENVIRONMENT`, `PORT`, `HOST`) applied last.

Show names but mask values in GUI/logs. Never log tokens, passwords, private keys or secret environment values.

---

## 6. Build Manager và Build Adapters

### 6.1. Build execution

- Build command runs in a dedicated `STAGING_WORKSPACE` snapshot.
- Build must record command, args, cwd, environment names (not secret values), start/end time, exit code, stdout/stderr paths and source snapshot ID.
- A build failure must not affect current Production.
- Build jobs need per-app locks to prevent two builds from writing to the same staging build ID; independent apps may build in parallel.
- Support concurrency limit globally and per app.
- Cancellation must stop only the build's owned process tree.

### 6.2. Initial build adapters

**Node package adapter**

- Detect npm/pnpm/yarn/bun lockfiles.
- Show detected package manager and install/build commands.
- Never silently change package manager or lockfile.
- Allow custom install and build steps.
- Build from snapshot; do not reuse `node_modules` copied from source.
- Package artifact based on user-confirmed include/exclude patterns.

**Nuxt/Next/Vite adapter**

- Provide presets but allow custom output paths.
- Do not assume every app uses the same output directory or standalone mode.
- Require a launch configuration for production; do not assume `pnpm start` works without checking package scripts.
- Validate required static/public files and runtime dependencies are included.

**Rust adapter**

- Detect Cargo workspace and package/binary selection.
- Support `cargo build --release` and configurable feature/target flags.
- Use per-build `CARGO_TARGET_DIR` under staging/cache to prevent source workspace output conflicts where practical.
- Record toolchain and target triple.
- Package only selected executable and required runtime files.

**Generic command adapter**

- Allow explicitly approved executable + args + cwd + env.
- No implicit shell interpolation.
- Display commands in a review dialog before first run.

### 6.3. Artifact manifest

Every successful build produces:

- `artifact-manifest.json`.
- File inventory and sizes.
- Hash (SHA-256) for packaged files or package archive.
- Build ID and source snapshot ID.
- Toolchain/runtime metadata.
- Build logs and exit code.
- Artifact include/exclude rules used.

---

## 7. Port Manager

### 7.1. Requirements

- Per-app, per-environment port.
- Fixed port or automatic allocation.
- Configurable port ranges per environment and per platform.
- Persisted reservation registry with lock/transaction.
- OS-level availability check before start.
- Post-start verification that the intended process is listening on the selected port.
- Detect collision with unrelated process and show PID/process metadata; do not kill it automatically.
- Support TCP web services in V1; UDP and complex multi-port profiles can be later.

Suggested initial ranges (editable defaults, not reserved OS ranges):

| Environment | Range |
|---|---:|
| DEV | 30000–30999 |
| STAGING | 31000–31999 |
| PROD | 32000–32999 |

### 7.2. Bind security defaults

- Default bind host for managed web apps: `127.0.0.1`.
- Do not bind `0.0.0.0` unless user explicitly enables LAN/public binding and sees a security warning.
- Do not expose per-app backend ports directly to Internet when reverse proxy/tunnel is configured.
- Reverse proxy public ports should be owned by the ingress service, not individual app processes.

### 7.3. Port allocation workflow

1. Read existing reservation for app/environment.
2. If fixed port exists, validate it.
3. Otherwise scan configured range.
4. Check registry reservation and OS socket occupancy.
5. Acquire reservation lock and persist candidate.
6. Launch runtime with configured port variable or explicit args.
7. Verify listening process ownership and health check.
8. Mark reservation active; on failure release or mark conflict.

Port availability check before launch is advisory; actual bind result is authoritative. Protect against race conditions between two simultaneous starts.

---

## 8. Health Check, Release, Deployment và Rollback

### 8.1. Health check types

V1:

- HTTP GET with expected status range and optional body matcher.
- TCP connect check.
- Process-running check.

Configurable timeout, interval, initial delay, failure threshold and success threshold. Do not mark healthy just because PID exists.

### 8.2. Release layout

```text
<releasesRoot>/
├── 20261213-090000-a1b2/
│   ├── artifact/
│   ├── release-manifest.json
│   └── checksums.txt
├── 20261213-101500-c3d4/
│   ├── artifact/
│   ├── release-manifest.json
│   └── checksums.txt
└── current.json
```

- Release directory becomes immutable after activation.
- `current.json` points to active release ID and stores deployment metadata.
- Write pointer atomically.
- Do not require symlink/junction for V1 cross-platform compatibility.
- Store persistent data and mutable uploads outside release directory.

### 8.3. Deploy transaction

1. Validate artifact manifest and checksums.
2. Validate required runtime/config/secrets references.
3. Validate assigned production port and ingress plan.
4. Copy/install artifact to a new versioned release directory.
5. Save current release pointer and process metadata as rollback snapshot.
6. Stop old process gracefully if same port is required.
7. Start new release with production config.
8. Run health checks until success threshold or timeout.
9. On success, atomically set current release pointer and mark deployment successful.
10. On failure, stop candidate, restore previous pointer, restart previous release and verify it.
11. Record deployment and rollback outcome.

V1 may use stop-then-start with brief downtime. Blue/green deployment with temporary alternate port is an optional later enhancement. Never claim zero downtime unless the app and proxy configuration actually support it.

### 8.4. Rollback

- Choose previous eligible release.
- Confirm its artifact and runtime config exist.
- Snapshot current pointer.
- Stop current process.
- Point to target release and start.
- Run health check.
- If rollback fails, restore last known pointer and report manual recovery steps.
- Keep full audit record.

### 8.5. Retention

- Default keep 5 Production releases; minimum 3 unless disk constraints are explicitly confirmed.
- Never cleanup current or active release.
- Support pin/unpin release.
- Show disk usage and projected cleanup before action.

---

## 9. Network & Ingress Manager — interface in V1, implementation by phase

### 9.1. Purpose

Allow selected Production apps to be exposed through a managed ingress without making every app port public.

### 9.2. Provider abstraction

```rust
trait IngressProvider {
    async fn validate(&self, config: &IngressConfig) -> Result<ValidationReport>;
    async fn apply_route(&self, route: &IngressRoute) -> Result<ApplyResult>;
    async fn remove_route(&self, route_id: &str) -> Result<()>;
    async fn status(&self) -> Result<IngressStatus>;
}
```

Initial provider roadmap:

- Caddy: reverse proxy and automatic HTTPS for configured domains.
- Cloudflare Tunnel: optional outbound tunnel provider for suitable deployments.
- Tailscale: private connectivity integration, not a public hosting replacement.

Do not bundle provider credentials in app manifests. Store credentials in OS credential store and reference them by ID.

### 9.3. Ingress settings per app

- Exposure: `disabled`, `private`, `public`.
- Domain/hostname.
- Provider.
- Upstream target from selected environment/port.
- TLS mode.
- Access policy reference.
- WebSocket support toggle if required.
- Apply/remove route action with config preview.

### 9.4. Safety defaults

- Ingress disabled by default.
- Management UI/API never public by default.
- No public exposure without confirmation and a visible summary of route/domain/upstream.
- Never expose database/cache/admin ports as a web app route by default.
- Require authentication/access policy for private admin surfaces.
- Validate generated proxy config before reload.
- Keep last-known-good proxy config and rollback if reload/health validation fails.

---

## 10. CLI Specification

Binary name: `tm-app` (allow config override for executable name if needed).

Initial commands:

```bash
# Apps
 tm-app app list
 tm-app app add --path "D:/Applications/tm-hub"
 tm-app app inspect tm-hub
 tm-app app settings tm-hub
 tm-app app remove tm-hub --keep-data

# Workspace and build
 tm-app workspace scan "D:/Applications"
 tm-app build tm-hub --target staging
 tm-app build status tm-hub
 tm-app build cancel <build-id>

# Runtime
 tm-app dev start tm-hub
 tm-app dev stop tm-hub
 tm-app staging start tm-hub
 tm-app staging stop tm-hub
 tm-app prod status tm-hub
 tm-app logs tm-hub --env prod --follow

# Health / ports
 tm-app health tm-hub --env staging
 tm-app ports list
 tm-app ports check tm-hub --env prod

# Releases / deployments
 tm-app release list tm-hub
 tm-app deploy tm-hub --from <build-id>
 tm-app rollback tm-hub

# Settings / diagnostics
 tm-app settings show
 tm-app settings validate tm-hub
 tm-app doctor
 tm-app version
```

Rules:

- Commands support `--json` for machine-readable output.
- Use stable exit codes documented in `docs/cli-exit-codes.md`.
- Interactive confirmation for destructive operations; `--yes` only for automation and must be explicit.
- `--dry-run` for deploy, cleanup and ingress operations.
- `--verbose` and `--quiet` flags.
- CLI must work without GUI installed or running.

---

## 11. GUI/UX Specification — Linear Flat Glassmorphism + Bento UI

### 11.1. Visual direction

Design language: clean, precise, minimal, technical, inspired by Linear-style productivity interfaces, combined with restrained flat glass surfaces and Bento information grouping.

Must support:

- Dark Mode.
- Light Mode.
- System theme.
- Consistent typography and spacing.
- High contrast and clear status semantics.
- Compact information density without clutter.
- Subtle borders, restrained blur/transparency, limited shadows.
- Responsive desktop layout and resizable sidebar.

Avoid:

- Excessive neon gradients.
- Large decorative hero cards.
- Heavy blur behind all components.
- Oversized headings consuming dashboard space.
- Too many colors for ordinary statuses.
- Important actions hidden only in hover state.

### 11.2. Main application shell

**Sidebar**

- Overview
- Applications
- Environments
- Build Center
- Releases
- Deployments
- Network / Ingress
- Logs
- Settings

**Top bar**

- Current workspace selector.
- Global search/command palette.
- Quick Add App.
- Running task indicator.
- Theme switch.
- Notifications/activity.

### 11.3. Overview dashboard

Bento cards:

- Total registered apps.
- Apps running / stopped / unhealthy.
- DEV/STAGING/PROD environment counts.
- Active build jobs.
- Recent deployments.
- Port conflicts.
- Disk usage for staging/releases/logs.
- Recent warnings and actionable errors.

Dashboard numbers must be sourced from Core state, not hardcoded demo data. Empty state should guide Add App or Scan Workspace.

### 11.4. Applications page

Table/list fields:

- App name and ID.
- Detected stack.
- Source root (truncated with full-path tooltip/copy action).
- DEV/STAGING/PROD status.
- Active release.
- Ports.
- Last build/deploy time.
- Health status.

Actions:

- Open app details.
- Start/stop/restart environment.
- Build staging.
- Deploy latest eligible build.
- View logs.
- Edit app settings.

Provide filters by stack, state, environment and tags. Support grouping and sorting.

### 11.5. App Detail page

Tabs:

1. Overview.
2. Environments.
3. Build & Artifacts.
4. Releases.
5. Logs.
6. Ports & Network.
7. Settings.

Environment section must show separate cards/rows for DEV, STAGING and PROD with process status, port, bind host, working directory, release/build ID, health and recent logs.

### 11.6. App Settings page

Sections:

- General: name, ID, tags, notes.
- Workspace: source root, discovery settings.
- Paths: manager root, staging root, releases root, data root, config root, logs root, cache root, backups root.
- Build: adapter, package manager, install/build commands, include/exclude patterns.
- Runtime: executable, args, working directory, host, port variable.
- Environments: enable/disable, commands, env overrides.
- Health checks: HTTP/TCP/process.
- Release: retention, pinned releases, rollback.
- Network: exposure, domain, ingress provider, access policy reference.
- Advanced: concurrency, timeouts, cleanup policy.

Every path field must provide Browse, Validate, Open, Reset to default and effective path preview.

### 11.7. Interactions and feedback

- Start/stop/build/deploy buttons show progress and disable duplicate submissions.
- Use confirmation dialog for deploy, rollback, delete, cleanup and public exposure.
- Long-running tasks stream progress/log events.
- Error messages include cause, affected app/environment, suggested safe next action and log link.
- Toast only for short outcomes; persistent errors appear in Activity/Tasks panel.
- Keyboard shortcuts and command palette for frequent actions.
- Never show a fake success before Core returns confirmed state.

### 11.8. Dark/Light tokens

Use semantic design tokens rather than hardcoded colors in components:

- `background`, `surface`, `surface-elevated`, `surface-glass`.
- `foreground`, `muted-foreground`.
- `border`, `border-subtle`.
- `primary`, `secondary`, `accent`.
- `success`, `warning`, `danger`, `info`.
- Focus ring and selected state.

Keep status colors consistent across dashboard, tables, charts and logs. Provide a manual theme override plus system preference.

---

## 12. Tauri and Core communication

- Tauri commands are thin wrappers around `tm-app-core` use cases.
- Use typed request/response DTOs; do not expose internal database models directly.
- Use event channels for build progress, process status, logs and deployment progress.
- Add request IDs/correlation IDs for long-running operations.
- Support cancellation tokens for build/deploy tasks where safe.
- Apply least-privilege Tauri capabilities; do not grant broad filesystem or shell access to frontend unless a specific feature requires it.
- Keep command allowlist small and typed.
- Validate all input again in Rust Core even if React has form validation.
- Never execute a command assembled from untrusted UI text without explicit approved command/args and user confirmation.

---

## 13. Security, reliability and data protection

### 13.1. Secrets

- Store secrets in OS credential storage where available.
- Store only secret references in app manifests and SQLite.
- Redact values from logs, process error output where feasible, UI and export files.
- Do not place secrets in command-line args where they may appear in process listings.
- Do not include `.env` files in release artifacts unless the app explicitly requires a non-secret template; inject real values at runtime.

### 13.2. File operations

- Validate canonical paths before copy/delete.
- Refuse cleanup when a path resolves to source root, filesystem root, user home root or an active release root.
- Use temp directory + atomic rename for config, pointer and manifest writes where supported.
- Maintain backups before changing registry or `.gitignore`.
- Never follow symlinks/junctions during recursive destructive cleanup without explicit policy.

### 13.3. Process safety

- Track process ownership and identity.
- Use per-app/environment locks for lifecycle operations.
- Do not kill by image name alone.
- Do not claim process stopped until confirmed.
- Detect orphan process and offer guided recovery instead of force cleanup by default.

### 13.4. Network safety

- Management API binds localhost/private interface by default.
- Public ingress is opt-in per app and environment.
- Require HTTPS for public domains.
- Require authentication/access policy for private admin routes.
- Do not expose raw process-control endpoints.
- Store tunnel/provider credentials in secret storage.
- Validate proxy config before applying; retain last-known-good config.

---

## 14. Logging, events and observability

Structured event fields:

- timestamp.
- level.
- app_id.
- environment.
- operation_id.
- build_id/release_id/deployment_id where applicable.
- component.
- message and error code.
- duration_ms.

Separate logs:

- App Manager internal logs.
- Per-app build logs.
- Per-environment runtime stdout/stderr.
- Deployment audit events.
- Ingress operation logs.

Support live follow in GUI and CLI. Provide log rotation and per-app retention. Redact secret-like values before persist/display.

---

## 15. Testing strategy and acceptance criteria

### 15.1. Core unit tests

- Path template resolution and path override precedence.
- Default staging resolves to `<sourceRoot>/.tm-app-manager/staging`.
- Canonical path validation and collision detection.
- Registry load/save, schema migration and corrupt-file recovery.
- Port allocation under concurrent requests.
- Process identity mismatch protection.
- Artifact manifest and checksum validation.
- Release pointer atomic update.
- Deploy rollback state machine.
- Secret redaction.

### 15.2. Integration tests

Use fixture projects with harmless sample commands:

- Node app with build and HTTP health endpoint.
- Rust binary/service sample.
- Generic command app.
- Build failure.
- Port collision.
- Health check failure.
- Production deploy failure followed by rollback.
- Missing/renamed source directory.
- Permission denied path.
- Disk-full simulation where feasible.
- Two independent apps building simultaneously.
- Same app duplicate build prevented by lock.

### 15.3. GUI E2E tests

- Add app through folder picker.
- Review detected stack and approve commands.
- Edit staging path and reset to default.
- Validate directory path.
- Run build and view streamed logs.
- Start staging and see health status.
- Deploy and rollback with confirmation.
- Switch Dark/Light/System theme.
- Confirm no demo data in initial state.

### 15.4. V1 acceptance criteria

V1 is not complete until:

1. CLI works without GUI.
2. GUI uses same Core use cases as CLI.
3. Add/scan app and edit per-app settings work.
4. Default staging path is inside app at `.tm-app-manager/staging`.
5. Build uses isolated snapshot, never source root directly.
6. Build failure leaves Production unchanged.
7. At least two different apps can build concurrently.
8. A duplicate build for the same app/environment is safely serialized or rejected.
9. DEV/STAGING/PROD have independent process/port/log states.
10. Port conflict is detected without killing unrelated processes.
11. Production releases are versioned and immutable after activation.
12. Failed deploy triggers tested rollback.
13. Persistent data is outside release directories.
14. Dark, Light and System themes work.
15. All destructive actions have preview/confirmation.
16. No public ingress is enabled by default.
17. No demo or fabricated runtime state is shown.
18. `cargo fmt`, `cargo clippy`, `cargo test`, frontend lint/typecheck/build and relevant E2E tests pass.

---

## 16. Implementation phases

### Phase 0 — Repository foundation

- Create Rust workspace and desktop frontend skeleton.
- Add CI checks for formatting, lint, tests and frontend typecheck/build.
- Define crate boundaries, error conventions, DTO conventions and schema versioning.
- Implement config directory discovery using platform APIs.

**Exit:** clean build on Windows; CLI `version`, `doctor`; GUI opens with empty state.

### Phase 1 — Registry + Workspace + Path Settings

- Add App Registry.
- Add Workspace Discovery.
- Implement per-app path settings and global defaults.
- Implement default staging under `<sourceRoot>/.tm-app-manager/staging`.
- Add folder picker, path validation, open folder and reset-to-default.
- Add Git ignore helper with diff/backup/confirmation.
- Implement source snapshot and exclusion rules.

**Exit:** register at least two projects, customize paths independently, validate snapshot does not copy `.git`, `node_modules` or manager staging into itself.

### Phase 2 — Runtime + Port + Build

- Process manager with platform adapter.
- DEV/STAGING/PROD lifecycle.
- Port allocator and conflict UI.
- Node, Rust and generic build adapters.
- Build logs and cancellation.
- Parallel build scheduler.

**Exit:** build two apps concurrently, run staging on separate ports, failed build does not affect Production.

### Phase 3 — Release + Deploy + Rollback

- Artifact manifest/checksum.
- Immutable release directories.
- Release history.
- Health checks.
- Deployment transaction and rollback.
- Retention and cleanup preview.

**Exit:** deploy candidate, verify health, intentionally simulate failure and confirm rollback restores the prior healthy release.

### Phase 4 — GUI completion

- Dashboard and app list.
- App detail tabs.
- Build Center, Releases, Deployments and Logs.
- Linear Flat Glassmorphism + Bento UI.
- Dark/Light/System modes.
- Command palette, keyboard actions and toasts.

**Exit:** all core operations available in GUI and CLI with consistent behavior.

### Phase 5 — Network/Ingress

- Implement `IngressProvider` interface.
- Caddy provider with config preview/validation/reload/status.
- Optional Cloudflare Tunnel integration.
- Private access policy integration.
- Domain mapping per app/environment.
- Keep management plane private by default.

**Exit:** publish a selected test app through configured ingress with HTTPS/access policy; verify removing route does not stop the app or expose its backend port.

### Phase 6 — Linux/macOS adapters and remote management

- Linux process adapter and service integration where appropriate.
- macOS process adapter and packaging.
- Optional local agent API with authentication and restricted commands.
- Remote management only over explicitly configured private/secure network.

**Exit:** platform-specific tests pass and remote management remains disabled unless explicitly configured.

---

## 17. AI Coding Agent working rules

AI phải thực hiện theo các quy tắc:

1. Đọc toàn bộ README, docs và code hiện có trước khi thay đổi.
2. Không xóa tính năng hiện có nếu chưa xác định nơi thay thế và lý do.
3. Không tạo demo data để làm dashboard trông có vẻ hoạt động.
4. Không giả lập trạng thái Running/Healthy nếu chưa có process/health result thật.
5. Không viết toàn bộ logic vào một file hoặc một crate.
6. Không tạo abstraction phức tạp chưa có use case.
7. Mỗi phase phải có test, docs, changelog và báo cáo kết quả.
8. Khi build/test lỗi, phải tìm nguyên nhân và sửa; không bỏ qua bằng cách tắt test hoặc nới lỏng type checking.
9. Không đổi stack Rust + Tauri + React nếu chưa có bằng chứng kỹ thuật mạnh và owner approval.
10. Không đổi default staging khỏi `<sourceRoot>/.tm-app-manager/staging`.
11. Không build trực tiếp vào source root hoặc active Production release.
12. Không public management API hoặc ingress nếu chưa có yêu cầu và cấu hình được duyệt.
13. Mọi đường dẫn phải hoạt động cross-platform; test Windows trước.
14. Mỗi crate cần README ngắn mô tả trách nhiệm, public API, dependency và test command.
15. Không commit secrets, local paths nhạy cảm hoặc dữ liệu cá nhân vào repository.

### Báo cáo cuối mỗi phase

AI phải báo cáo:

- Những module đã triển khai.
- File quan trọng đã tạo/sửa.
- Những quyết định kỹ thuật và lý do.
- Lệnh build/test đã chạy và kết quả thực tế.
- Những lỗi chưa giải quyết.
- Rủi ro còn lại.
- Phase tiếp theo và tiêu chí hoàn thành.

Không được báo “hoàn thành” nếu chỉ tạo UI hoặc mock API mà Core chưa thực hiện nghiệp vụ thật.

---

## 18. Official references

AI cần kiểm tra tài liệu chính thức trước khi implement, không dựa vào tutorial cũ:

- Rust Cargo Workspaces: https://doc.rust-lang.org/cargo/reference/workspaces.html
- Tauri 2 Architecture: https://v2.tauri.app/concept/architecture/
- Tauri 2 Capabilities and Permissions: https://v2.tauri.app/security/capabilities/
- Caddy Reverse Proxy: https://caddyserver.com/docs/quick-starts/reverse-proxy
- Caddy Automatic HTTPS: https://caddyserver.com/docs/automatic-https
- Cloudflare Tunnel: https://developers.cloudflare.com/cloudflare-one/connections/connect-networks/
- Tokio Process: https://docs.rs/tokio/latest/tokio/process/index.html

---

## 19. Final architectural decisions

| Topic | Decision |
|---|---|
| Project | `tm-app-manager` repository độc lập |
| Core | Rust Workspace |
| CLI | Clap, binary `tm-app` |
| GUI | Tauri 2 + React + TypeScript |
| UI style | Linear Flat Glassmorphism + Bento UI |
| Themes | Dark / Light / System |
| Config | Global defaults + per-app overrides |
| Staging default | `<sourceRoot>/.tm-app-manager/staging` |
| Staging build | Isolated source snapshot, không build trực tiếp source root |
| Production | Per-app versioned release root, mặc định ngoài source root |
| Persistent data | Tách riêng khỏi release |
| Port | Per-app + per-environment allocator |
| Bind default | `127.0.0.1` |
| Deploy | Transaction + health check + rollback |
| Ingress | Interface từ V1; Caddy/Tunnel triển khai ở phase sau |
| Public access | Disabled by default; management plane private |
| Platform | Windows trước; Linux/macOS theo adapter |

**Thứ tự ưu tiên triển khai:** Phase 0 → Phase 1 → Phase 2 → Phase 3 → Phase 4. Chỉ triển khai ingress sau khi lifecycle local ổn định. Không bắt đầu bằng việc làm dashboard đẹp trước khi Registry, Workspace, Runtime và Build pipeline hoạt động thật.
