# TM App Manager — Master Architecture v2

> Rust Core + Native Rust GUI (egui/eframe) + CLI. Tài liệu tổng hợp các yêu cầu kiến trúc nền tảng; xem bộ ZIP để đọc đầy đủ contracts, UI, storage, deployment và test plan.


---

# 00 — Architecture Decisions

## 1. Các quyết định đã chốt

| ID | Quyết định | Trạng thái |
|---|---|---|
| D-001 | Dùng Rust làm ngôn ngữ cho Core, CLI và toàn bộ Desktop UI | Accepted |
| D-002 | Dùng `egui` + `eframe` cho Native Desktop GUI | Accepted |
| D-003 | Không dùng Tauri, Electron, WebView, React, TypeScript, HTML/CSS cho Desktop UI | Accepted |
| D-004 | CLI dùng `clap`, gọi chung `tm-app-core` với GUI | Accepted |
| D-005 | Core không phụ thuộc UI hoặc CLI | Accepted |
| D-006 | Staging mặc định nằm trong từng app: `<source>/.tm-app-manager/staging` | Accepted |
| D-007 | Release/production, data, logs, backup có path riêng theo app và nằm tách khỏi source theo mặc định | Accepted |
| D-008 | Build trên source snapshot trong staging; không build trực tiếp source hoặc current production release | Accepted |
| D-009 | V1 ưu tiên Windows; thiết kế platform adapter để hỗ trợ Linux/macOS | Accepted |
| D-010 | Ingress interface có từ kiến trúc đầu; public ingress implementation triển khai sau và mặc định Disabled | Accepted |
| D-011 | Không yêu cầu Docker hoặc Kubernetes | Accepted |
| D-012 | Local-first; chưa yêu cầu daemon/remote agent ở V1 | Accepted |

## 2. GUI toolkit và renderer

### 2.1. GUI toolkit

- `egui` là immediate-mode GUI library.
- `eframe` cung cấp desktop integration/window/event loop cho egui.
- Giao diện, state presentation, widgets và layout đều viết bằng Rust.
- Không nhúng web app hoặc browser runtime.

### 2.2. Renderer

**Cấu hình mặc định đề xuất: `glow`**, nhằm tối ưu gói native và tránh kéo theo toàn bộ stack `wgpu` khi không cần. `eframe` hiện mặc định dùng `wgpu`; tài liệu eframe nêu có thể chuyển sang `glow`, và việc chỉ dùng glow có thể giảm đáng kể kích thước binary.

Yêu cầu:

1. Thiết lập eframe với `default-features = false` và chỉ bật các feature cần thiết.
2. Bật `glow` cho profile desktop mặc định; giữ cấu hình `wgpu` tùy chọn để benchmark hoặc hỗ trợ máy có vấn đề tương thích OpenGL.
3. Không bật đồng thời cả hai renderer ở build mặc định nếu không có lý do.
4. Trước khi chốt production build, đo binary size, startup time, idle CPU/RAM và độ ổn định trên Windows 10/11.
5. Kiểm tra các feature native cần thiết theo từng OS khi tắt default features của eframe.

Không quảng cáo “nhẹ hơn” bằng con số ước lượng. Phải benchmark artifact release thật.

## 3. Quyết định về staging và storage

Mặc định của mỗi project:

```text
<source_root>/.tm-app-manager/
├── staging/
│   ├── workspaces/
│   ├── artifacts/
│   ├── logs/
│   └── manifests/
└── local-state/          # Chỉ cache/state không nhạy cảm, có thể xóa
```

Mặc định Production:

```text
<app_manager_data_root>/apps/<app_id>/
├── releases/<release_id>/
├── current.json
├── data/
├── config/
├── logs/
└── backups/
```

Người dùng có thể override mọi path trong App Settings. Nếu đường dẫn override nằm bên trong source root thì UI phải cảnh báo về dung lượng và nguy cơ commit nhầm dữ liệu.

## 4. Quyết định về ứng dụng được quản lý

Một app có thể có các environment độc lập:

- `dev`: chạy lệnh dev server từ source root, không build production.
- `staging`: build snapshot và chạy artifact thử nghiệm.
- `prod`: chạy artifact release bất biến.

Mỗi environment có process, PID identity, port, host, env vars, log path và health check riêng.

## 5. Quyết định về process lifetime

V1 không bắt buộc resident daemon. Process do Manager khởi chạy phải được cấu hình stdout/stderr redirect tới log file và có process identity đủ để re-attach sau khi GUI đóng/mở lại.

- GUI đóng không được tự động stop production app.
- CLI có thể kiểm tra và quản lý process đã khởi chạy bởi GUI và ngược lại.
- Dùng lock/atomic state update để ngăn CLI và GUI sửa registry đồng thời.
- Khi phát triển tính năng remote/multi-machine, đánh giá `tm-app-agent` riêng; không nhồi remote server vào Core V1.

## 6. Không được tự ý thay đổi

AI không được tự ý:

- Đổi sang Tauri/React/Electron.
- Chuyển UI sang web frontend.
- Đưa staging global thành default.
- Cho production chạy từ source folder.
- Bỏ qua health check hoặc rollback.
- Bật public ingress mặc định.
- Tự sửa/xóa dữ liệu người dùng trong quá trình cleanup.

Mọi thay đổi phải được nêu lý do, trade-off và ghi ADR mới.


---

# 01 — System Architecture

## 1. Mục tiêu

`tm-app-manager` là local-first Application Lifecycle Manager cho máy cá nhân hoặc máy chủ riêng. Nó quản lý source projects, build, staging, runtime, release, deploy, rollback và network routing. Sản phẩm gồm một CLI và một Desktop GUI native, dùng chung một Core.

## 2. Logical architecture

```text
                 ┌─────────────────────────────┐
                 │          User                │
                 └──────────────┬──────────────┘
                                │
                  ┌─────────────┴──────────────┐
                  │                            │
          ┌───────▼────────┐          ┌────────▼────────┐
          │ Native GUI     │          │ CLI: tm-app     │
          │ egui + eframe  │          │ clap            │
          └───────┬────────┘          └────────┬────────┘
                  │                            │
                  └─────────────┬──────────────┘
                                │
                     ┌──────────▼──────────┐
                     │ tm-app-core         │
                     │ Use cases / Events  │
                     └──────────┬──────────┘
                                │
        ┌───────────────────────┼────────────────────────┐
        │                       │                        │
  ┌─────▼─────┐         ┌───────▼──────┐        ┌────────▼──────┐
  │ Domain    │         │ Application  │        │ Infrastructure│
  │ types     │         │ services     │        │ adapters       │
  └───────────┘         └──────────────┘        └────────┬──────┘
                                                         │
                ┌────────────────────────────────────────┼──────────┐
                │               │             │          │          │
             Filesystem      Process        Build      Network    OS APIs
             Storage         Runtime        Toolchain  Ingress    Metrics
```

## 3. Architectural layers

### 3.1. Presentation layer

- `tm-desktop`: native desktop window, navigation, view state, widgets, theme.
- `tm-cli`: terminal command parsing, output formatting, exit codes.
- Chỉ đọc state qua application facade và gửi command/use-case request.
- Không được truy cập trực tiếp filesystem, process hoặc sockets từ UI module.

### 3.2. Application layer

`tm-app-core` điều phối use cases:

- Register/discover app.
- Validate and update app settings.
- Build staging snapshot.
- Start/stop/restart environment.
- Allocate/release port.
- Run health checks.
- Create release/deploy/rollback.
- Read logs and monitoring snapshots.
- Manage ingress configuration (V1 chỉ validate/store hoặc disabled).

### 3.3. Domain layer

Chứa entity/value object và invariant:

- `AppId`, `EnvironmentId`, `BuildId`, `ReleaseId`, `DeploymentId`.
- `AppManifest`, `AppSettings`, `EnvironmentConfig`.
- `PortLease`, `ProcessIdentity`, `HealthStatus`.
- `BuildStatus`, `ReleaseStatus`, `DeploymentStatus`.
- Domain errors và validation rules.

Không phụ thuộc egui, clap, Tokio process API, sysinfo, SQLite hay OS-specific crate.

### 3.4. Infrastructure layer

Implement các port/interface:

- filesystem + atomic writes;
- process spawn, inspect, stop tree;
- build adapter (Node/Nuxt/Next/Rust/custom);
- port probe;
- health HTTP/TCP/process;
- event/log storage;
- platform-specific path, process, service, firewall metadata.

## 4. Runtime model

### 4.1. GUI event loop không làm việc nặng

Không thực hiện build, scan filesystem lớn, đọc process table, HTTP health check hoặc đọc log lớn trên UI thread.

- GUI phát command vào async task/service layer.
- Kết quả trả về qua channel/event queue.
- Mỗi event có `event_id`, `app_id`, `environment`, timestamp và payload.
- UI chỉ cập nhật state và gọi `request_repaint` khi có thay đổi cần hiển thị.
- Có cancellation token cho thao tác có thể hủy; hủy build phải kết thúc process group an toàn.

### 4.2. Process tồn tại sau khi GUI đóng

- Runtime process phải được spawn tách khỏi GUI console/window theo platform adapter.
- stdout/stderr được redirect ra file hoặc log sink có giới hạn; không phụ thuộc stream consumer của GUI.
- Lưu PID + process start time + executable/command fingerprint + app/environment identity.
- Khi Manager mở lại, verify identity trước khi đánh dấu Running.
- Không tin PID đơn lẻ vì PID có thể được tái sử dụng.

### 4.3. Không yêu cầu daemon ở V1

V1 chạy CLI/GUI trực tiếp với cùng core library và shared state. Sử dụng per-app lock và atomic file update để tránh race. Remote/local daemon chỉ được đề xuất trong một ADR sau khi có use case cụ thể.

## 5. Cross-platform architecture

- Dùng `PathBuf` và `std::path`; không nối path bằng string separator.
- Lấy config/data/cache directories qua adapter dựa trên platform standard.
- Process tree termination phải có backend riêng: Windows Job Objects; Unix process groups/signals.
- Service management và auto-start không được giả định thống nhất giữa Windows/Linux/macOS.
- `sysinfo` chỉ dùng cho inventory/telemetry; không coi đây là abstraction duy nhất để terminate process tree.
- Mọi native API nằm trong `tm-platform-*`, không rò ra domain.

## 6. V1 deployment topology

```text
Source project
    │
    ▼
Source snapshot
    │
    ▼
Per-app staging workspace
    │
    ▼
Build adapter ──> Artifact + Build manifest
    │
    ▼
Validation + Health check
    │
    ▼
Immutable release folder
    │
    ▼
Deployment transaction
    │
    ▼
Production process
```

Network ingress chưa tự động publish. App có thể chạy localhost và được reverse proxy/tunnel bổ sung ở phase sau.

## 7. Non-functional goals

- GUI idle: không polling dày hoặc liên tục repaint khi không có thay đổi.
- Không block UI thread với I/O hoặc process wait.
- Registry/config writes atomic; backup trước migration.
- Không mất log khi GUI đóng.
- Một app build/deploy lỗi không ảnh hưởng app khác.
- Cleanup luôn có preview và retention policy.
- Hỗ trợ system path với Unicode và khoảng trắng.
- Không ghi secrets vào logs, manifests hoặc crash reports.


---

# 02 — Repository Structure & Cargo Workspace

## 1. Cấu trúc đề xuất

```text
tm-app-manager/
├── Cargo.toml
├── Cargo.lock
├── rust-toolchain.toml
├── README.md
├── LICENSE
├── .gitignore
│
├── apps/
│   ├── desktop/                    # Native GUI binary (Rust only)
│   │   └── src/
│   │       ├── main.rs
│   │       ├── app.rs
│   │       ├── app_state.rs
│   │       ├── navigation.rs
│   │       ├── command_bridge.rs
│   │       ├── screens/
│   │       └── view_models/
│   └── cli/                        # tm-app binary
│       └── src/
│           ├── main.rs
│           ├── commands/
│           └── output/
│
├── crates/
│   ├── tm-domain/                  # Pure domain types and invariants
│   ├── tm-app-core/                # Use cases/facade/events
│   ├── tm-config/                  # Settings load/save/migrations
│   ├── tm-registry/                # Project registry and discovery metadata
│   ├── tm-workspace/               # Paths, snapshots, staging workspaces
│   ├── tm-build/                   # Build orchestration
│   ├── tm-build-node/              # Node/Nuxt/Next/React adapters
│   ├── tm-build-rust/              # Cargo build adapter
│   ├── tm-runtime/                 # Environment/process lifecycle
│   ├── tm-port/                    # Port allocator and conflict checks
│   ├── tm-health/                  # HTTP/TCP/process health checks
│   ├── tm-release/                 # Immutable release manifests
│   ├── tm-deploy/                  # Deployment transaction/rollback
│   ├── tm-storage/                 # Storage layout, atomic file operations
│   ├── tm-logs/                    # Log sinks, tailing, retention
│   ├── tm-monitor/                 # System/app metrics snapshots
│   ├── tm-network/                 # Ingress abstractions and config validation
│   ├── tm-platform/                # Platform traits and capability model
│   ├── tm-platform-windows/        # Windows implementation, first target
│   ├── tm-platform-unix/           # Shared Unix implementation only where valid
│   └── tm-ui-kit/                  # egui theme/tokens/widgets (presentation only)
│
├── schemas/
│   ├── app-manifest.schema.json
│   ├── global-settings.schema.json
│   └── release-manifest.schema.json
├── examples/
├── docs/
├── adr/
├── tests/
│   ├── fixtures/
│   ├── integration/
│   └── cross-platform/
└── scripts/
```

## 2. Không tạo crate quá sớm

Cấu trúc trên là logical target. AI có thể giữ một số module trong ít crate hơn ở Phase 0 để giảm boilerplate, nhưng phải giữ boundaries trong module. Tách crate khi:

- có public API ổn định;
- cần test/feature flag riêng;
- có platform-specific dependency;
- có binary/library consumer riêng;
- ownership và dependency direction rõ ràng.

Không tạo crate chỉ vì mỗi folder cần một `Cargo.toml`.

## 3. Dependency direction

```text
tm-domain
   ▲
   │
tm-app-core ◄──────── Infrastructure adapters
   ▲
   │
 ┌─┴───────────┐
 │             │
tm-cli      tm-desktop
             │
          tm-ui-kit
```

Quy tắc:

1. `tm-domain` không phụ thuộc bất kỳ crate ứng dụng/UI/OS nào.
2. `tm-app-core` định nghĩa use-case input/output và ports cần thiết.
3. Infrastructure crates implement các ports.
4. `tm-cli` và `tm-desktop` phụ thuộc `tm-app-core`, không phụ thuộc lẫn nhau.
5. `tm-ui-kit` chỉ phụ thuộc egui/eframe (và các widget crate được duyệt); không gọi `tm-app-core` để giữ component thuần presentation.
6. Không đưa `egui` vào Core.
7. Không để `sysinfo::Process`, `tokio::process::Child`, `std::process::Child` hoặc `windows-sys` type xuất hiện trong domain public API.

## 4. Cargo workspace policy

- Dùng Cargo workspace resolver phù hợp với Rust edition đã chọn.
- `Cargo.lock` được commit cho ứng dụng desktop/CLI.
- Khai báo dependency tập trung trong `[workspace.dependencies]` khi có lợi.
- Pin major/minor theo baseline; lock exact transitive versions qua lockfile.
- Không bật feature mặc định không cần thiết.
- Bật `tokio` features có chọn lọc (`process`, `io-util`, `sync`, `time`, `rt-multi-thread`, `macros`, `net` khi dùng).
- Eframe: cân nhắc `default-features = false`; bật renderer `glow` và các feature desktop cần thiết. Linux window-system features phải kiểm tra riêng.
- Không bật `wgpu` trong build mặc định nếu đã chọn `glow`.

## 5. GUI application module layout

```text
apps/desktop/src/
├── main.rs
├── app.rs                 # eframe::App integration
├── app_state.rs           # route, selection, theme, modal/drawer state
├── command_bridge.rs      # async commands/events with core
├── navigation.rs
├── screens/
│   ├── overview.rs
│   ├── applications.rs
│   ├── app_detail.rs
│   ├── workspace.rs
│   ├── build_center.rs
│   ├── staging.rs
│   ├── releases.rs
│   ├── deployments.rs
│   ├── process_monitor.rs
│   ├── network.rs
│   ├── logs.rs
│   └── settings.rs
└── view_models/
    ├── overview_vm.rs
    ├── app_vm.rs
    └── operation_vm.rs
```

Each screen renders from a view model. Screen code must not perform blocking I/O.


---

# 05 — Native GUI Design System

## 1. Technology decision

- UI language: Rust only.
- UI framework: `egui`.
- Desktop integration: `eframe`.
- Optional widgets: `egui_extras` and `egui_dock`, only where needed.
- Native file picker: `rfd` behind a `PathDialog` adapter.
- No embedded web runtime, DOM, HTML, CSS, React or TypeScript.

The GUI must be a native Rust desktop application. `eframe` integrates egui with the native window/event system and renderer; it is not a webview shell.

## 2. Visual direction

**Linear Flat Glassmorphism + Bento UI**

- Flat and restrained, not skeuomorphic.
- Bento cards organize independent data regions.
- Glass-like treatment uses translucent fills, subtle borders and layered surfaces; do not require expensive real backdrop blur.
- Dark and Light palettes are first-class; System mode follows OS preference when supported.
- Use compact, readable typography and dense operational information without making controls tiny.
- Status colors are semantic and consistent.
- Motion is subtle and optional; respect reduced-motion preference where available.

## 3. Application shell

```text
┌──────────────────────────────────────────────────────────────────────┐
│ Topbar: Workspace / Search / Running Ops / Theme / Settings           │
├───────────────┬──────────────────────────────────────────────────────┤
│ Sidebar       │ Main content                                          │
│               │                                                       │
│ Overview      │ Page title + contextual actions                       │
│ Applications  │                                                       │
│ Workspace     │ Bento grid / data table / detail panel                │
│ Build Center  │                                                       │
│ Releases      │                                                       │
│ Deployments   │                                                       │
│ Processes     │                                                       │
│ Network       │                                                       │
│ Logs          │                                                       │
│ Settings      │                                                       │
├───────────────┴──────────────────────────────────────────────────────┤
│ Bottom operation strip: active builds / deploys / errors             │
└──────────────────────────────────────────────────────────────────────┘
```

Sidebar must collapse to icon rail on narrow windows. Main content must have sensible minimum sizes and scrolling behavior. Do not nest too many scroll areas.

## 4. Navigation and pages

### 4.1 Overview

- App count by state.
- DEV/STAGING/PROD running counts.
- Active builds/deployments.
- Recent operations and errors.
- CPU/RAM/system disk summary.
- Recent releases.
- Quick action: Add project, Build staging, Open app details.

### 4.2 Applications

- Search/filter by name, stack, status, environment.
- Data table with app name, framework, environment states, port, latest release, health.
- Add/discover project flow.
- Bulk selection may support safe, non-destructive actions only.

### 4.3 Application detail

- Header: app identity, stack, source path, status, quick actions.
- Environment tabs: DEV / STAGING / PROD.
- Bento cards: Runtime, Port, Health, Build, Release, Paths.
- Logs panel and recent operations.
- App-specific settings drawer/page.

### 4.4 Workspace

- Show source root and all resolved path roots.
- Browse/select path using native dialog.
- Validate path, detect permissions and disk space.
- Show whether path is inside source root, same volume, removable/network drive.
- Provide “Reset to default” per field and “Apply” confirmation.

### 4.5 Build Center

- Build queue with progress, phase, elapsed time, source snapshot ID.
- Per-app concurrency and cancel controls.
- stdout/stderr log viewer.
- Build result, artifact path, warnings and failure details.

### 4.6 Staging

- List staging builds and running staging instances.
- Compare build metadata with current production release.
- Run/stop staging, health check, promote to release.

### 4.7 Releases / Deployments

- Immutable release list with status/current marker.
- Deployment timeline and audit trail.
- Deploy and rollback confirmation modal showing exact app, release, port and health policy.

### 4.8 Process Monitor

- App/environment, PID, uptime, CPU, RAM, host/port, health.
- Show process identity verification state.
- Stop only processes that Manager can safely identify as managed.

### 4.9 Network

- Port allocation table.
- Domain/route configuration (future ingress phase).
- Exposure state clearly labeled Local / Private / Public.
- Public access disabled by default.

### 4.10 Settings

- General: language, theme, startup behavior, confirmation preferences.
- Storage: global roots and per-app overrides.
- Runtime: process scan interval, concurrency, log limits.
- Ports: ranges and conflict behavior.
- Network: provider, ingress defaults and access mode.
- Advanced: diagnostics, config export/import, migration status.

## 5. Reusable UI kit

All reusable widgets should live in `tm-ui-kit`:

- `AppShell`, `Sidebar`, `Topbar`, `PageHeader`.
- `BentoCard`, `MetricCard`, `SectionCard`.
- `StatusBadge`, `EnvironmentBadge`, `HealthIndicator`.
- `DataTable`, `SearchField`, `FilterChips`, `EmptyState`.
- `PrimaryButton`, `SecondaryButton`, `DangerButton`, `IconButton`.
- `Modal`, `ConfirmDialog`, `Drawer`, `Toast`.
- `ProgressPanel`, `OperationTimeline`, `LogViewer`, `TerminalOutput`.
- `PathField`, `PortField`, `EnvironmentEditor`.

Use stable widget IDs and predictable focus behavior. Reusable components should not start operations directly; they emit typed UI actions to the screen/application bridge.

## 6. Theme tokens

Define semantic tokens, not raw color literals scattered across screens:

```rust
pub struct ThemeTokens {
    pub canvas: Color32,
    pub surface: Color32,
    pub surface_raised: Color32,
    pub surface_glass: Color32,
    pub border_subtle: Color32,
    pub text_primary: Color32,
    pub text_secondary: Color32,
    pub accent: Color32,
    pub success: Color32,
    pub warning: Color32,
    pub danger: Color32,
    pub info: Color32,
    pub selection: Color32,
}
```

Also centralize spacing scale, corner radius, border width, row height, typography sizes, icon sizes and animation durations. Do not use color alone to convey state; include text/icon.

### Dark mode

- Deep neutral canvas, slightly elevated cards.
- Borders low contrast but visible.
- Accent used sparingly.
- Logs use readable semantic colors with adequate contrast.

### Light mode

- Neutral warm/cool canvas, white or lightly tinted surfaces.
- Thin borders and restrained shadows.
- Same semantic status mapping as Dark.

## 7. Immediate-mode UI state model

- UI state = current route, selected app/environment, filters, modal, drawer, theme, expanded panels.
- Domain/application state comes from Core query results/events.
- Do not duplicate source-of-truth process/build/deploy state in local widget state.
- Persist only user preferences and layout state, not operational truth.
- Keep `update/ui` rendering deterministic from current state.

## 8. Performance and responsiveness

- No synchronous filesystem/process/network work inside the frame callback.
- Use background tasks and channels; update UI from event queue.
- Debounce search input and expensive filtering.
- Virtualize long app/build/release/log lists; never render thousands of log lines in one frame.
- Refresh process/system metrics at a configurable, modest cadence; avoid full `sysinfo` refresh on every frame.
- Keep a single long-lived `sysinfo::System` instance in monitor service; request only metrics needed.
- Do not busy-loop or force continuous repaint when idle.
- Build progress/log streaming must remain responsive during heavy CPU and disk activity.

## 9. Accessibility and interaction

- Keyboard navigation for sidebar, tables and dialogs.
- Visible focus states.
- Tooltips for icon-only controls.
- Confirm destructive or production-impacting operations.
- Provide non-color state labels.
- Support scaling/DPI and Unicode text.
- Use eframe/egui accessibility integration where supported and validate it on target OS.

## 10. Native file dialogs

Use `PathDialog` abstraction. The initial implementation may use `rfd`; keep it replaceable because the crate documentation marks some API areas as unstable. Never call a synchronous file dialog from a latency-sensitive frame path if it blocks; use async path or launch the dialog outside critical UI updates.

## 11. GUI acceptance baseline

- App launches without WebView/browser dependencies.
- Dark, Light and System theme work.
- Sidebar navigation opens every implemented page.
- Window resize and DPI scaling do not clip essential controls.
- Long logs and project lists remain responsive.
- UI displays real Core state; no demo data in production mode.
- All primary buttons perform a real action or are visibly disabled with a reason.
- Close/reopen GUI does not stop a managed production process.


---

# 06 — Workspace, Storage & Project Discovery

## 1. Main principle

Path settings are configurable globally and per app. The default staging path is always inside the app's source root unless the user explicitly overrides it.

## 2. Path precedence

```text
App-specific path override
        ↓ if unset
Global path template/default
        ↓ if unset
Platform default
```

Persist only user overrides and stable IDs. Show the resolved absolute path in UI/CLI. Do not silently rewrite stored paths after a drive or folder is moved.

## 3. Default paths

### 3.1. Per-app staging (required default)

```text
<source_root>/.tm-app-manager/staging/
├── workspaces/<build_id>/        # Isolated source snapshot
├── artifacts/<build_id>/         # Build outputs/package
├── logs/<build_id>/              # Build stdout/stderr
├── manifests/<build_id>.json
└── cache/                        # Optional app-local cache
```

Staging must never contain a recursively included copy of itself. Snapshot exclusions must include `.tm-app-manager/**` from the source input. Build output paths must be explicit.

### 3.2. Production and persistent data

Default global app data root should be resolved through OS-standard data directories, with a user-visible option to choose a custom root:

```text
<AppManagerDataRoot>/apps/<app_id>/
├── releases/<release_id>/
├── current.json
├── config/
├── data/
├── logs/
├── backups/
└── state/
```

App-level overrides may move any of these roots to another local volume. Do not default Production under source root. If user explicitly chooses it, display a warning and require confirmation.

### 3.3. Global paths

- `configRoot`: global application settings/registry.
- `cacheRoot`: global download/tool metadata cache.
- `appDataRoot`: default production app data and releases root.
- `logsRoot`: global Manager logs.
- `backupRoot`: global settings/manifest backups.

The manager's own config/cache/data default should use standard OS locations via a platform-aware path library such as `dirs`, not a hard-coded drive.

## 4. Per-app path settings

Fields:

- `sourceRoot` (required; canonicalized).
- `stagingRoot` (optional; default `<sourceRoot>/.tm-app-manager/staging`).
- `releaseRoot` (optional; default `<appDataRoot>/apps/<app_id>/releases`).
- `appDataRoot` (optional; parent for `config`, `data`, `logs`, `backups`, `state`).
- `configRoot`, `dataRoot`, `logsRoot`, `backupRoot`, `cacheRoot` (optional granular overrides).

Rules:

1. Validate each path independently.
2. Display canonical/effective path and free disk space.
3. Detect same path assigned to incompatible purposes.
4. Warn if staging overlaps source except the designated manager subdirectory.
5. Warn if releaseRoot overlaps staging or source.
6. Warn if dataRoot/logsRoot/cacheRoot are within a cleanup target.
7. Do not delete empty parent directories unless user confirms.
8. Allow path templates only from approved placeholders: `${APP_ID}`, `${APP_SLUG}`, `${APP_DATA_ROOT}`, `${SOURCE_ROOT}`. Do not permit arbitrary environment expansion without explicit support.

## 5. Path change workflow

When user changes an existing root:

1. Validate new path and permissions.
2. Preview which files, builds and releases would be moved vs left in place.
3. Ask whether to move data, copy data or only change future target.
4. Create backup/manifest before move.
5. Copy to temporary destination; verify sizes/hashes; then mark active path.
6. Keep previous location until verification succeeds.
7. Never stop or delete currently running release solely because a storage preference changed.

V1 may implement “change path for future operations” first; data migration can be a later explicit workflow.

## 6. Workspace discovery

Discovery scans only user-selected roots and configured depth/ignore rules. Default max depth should be conservative (e.g. 2 levels) and configurable.

Detect project indicators:

| Indicator | Candidate stack |
|---|---|
| `package.json` + `nuxt.config.*` | Nuxt |
| `package.json` + `next.config.*` | Next.js |
| `package.json` + Vite config | Vite/React/Vue/Svelte (inspect package metadata) |
| `package.json` only | Node.js/custom npm project |
| `Cargo.toml` | Rust/Cargo |
| `.sln` / `.csproj` | .NET (later adapter) |
| `pyproject.toml` | Python (later adapter) |

Discovery only suggests commands and stack. It must not execute scripts, install dependencies or alter files.

Register flow:

- Show candidate name/path/stack/manifest.
- Show detected build/run commands and confidence/source of detection.
- Ask user to confirm command and environment variables.
- Resolve default paths and show storage estimate.
- Register with stable AppId.

## 7. Source snapshot policy

Build must run on a snapshot, not directly in the source project. Snapshot includes current working tree files by default (including uncommitted changes) because the user's expected build is the code currently on disk. UI must prominently show dirty Git state and offer:

- Snapshot current working tree (default).
- Snapshot last committed revision (optional).

Exclusions default:

- `.git/**`
- `.tm-app-manager/**`
- `node_modules/**`
- `.next/**`
- `.nuxt/**`
- `.output/**`
- `dist/**` and `target/**` unless explicitly needed as an input
- temporary OS/editor caches
- `.env`, `.env.*`, secret files, credential files

Allow per-app include/exclude rules. Do not exclude source-generated assets that are part of the app; require config for exceptions.

Do not use hardlinks for files that build tools may mutate. Prefer safe copy; use reflink/copy-on-write only when capability is verified and fallback exists.

## 8. .gitignore integration

Offer a suggested block:

```gitignore
# TM App Manager local workspaces
.tm-app-manager/
```

Do not modify `.gitignore` automatically without explicit user confirmation. If the repo already has a custom ignore policy, append only after showing a diff preview.

## 9. Cleanup and retention

- Cleanup starts with dry-run preview.
- Default cleanup only removes Manager-owned staging build folders older than configurable retention and not referenced by active operations.
- Never delete source files, current release, active process working directory, persistent data or secrets.
- Production releases have separate retention policy (default retain last 5 healthy releases; configurable).
- Use lock and verify ownership before deletion.
- Cleanup audit log includes deleted relative path, reason, size and timestamp; do not include secret content.


---

# 07 — Build, Release, Deployment & Rollback

## 1. Environment definitions

| Environment | Source | Build behavior | Purpose |
|---|---|---|---|
| DEV | Source root | Usually dev command / hot reload | Active coding |
| STAGING | Isolated source snapshot in staging workspace | Build candidate and run isolated artifact | Integration/acceptance test |
| PROD | Immutable release folder | Run only accepted release artifact | Stable service |

DEV/STAGING/PROD must have separate process identity, port, environment variables, log destination and health checks. Staging must not use production data by default.

## 2. Build workflow

```text
Select app + build profile
       ↓
Validate manifest / paths / toolchain
       ↓
Acquire per-app build lock
       ↓
Create source snapshot
       ↓
Resolve dependencies (policy-controlled)
       ↓
Run build command in staging workspace
       ↓
Capture exit code + logs
       ↓
Collect expected artifact paths
       ↓
Validate artifact manifest / hashes
       ↓
Build status = Succeeded or Failed
```

Build command must be explicit per app and shell invocation must be platform-aware. Avoid passing a composed command string to a shell when a program + argument vector can be used. For shell scripts intentionally required by app config, mark `shell: true` and show the exact command in UI before first execution.

## 3. Initial stack adapters

### 3.1. Node.js / package manager

- Detect `pnpm-lock.yaml`, `yarn.lock`, `package-lock.json`, `bun.lock*`.
- Do not assume package manager solely from `package.json`.
- Build command is user-confirmed (`pnpm run build`, `npm run build`, etc.).
- Dependency install policy is configurable; use lockfile-frozen install when possible.
- Do not copy `node_modules` from source by default; install in isolated workspace or use a controlled package-manager cache.

### 3.2. Nuxt

- Typical build artifact: `.output/`.
- Production command is app-configured, often Node executing `.output/server/index.mjs`.
- Required public/static assets must be included according to the framework output layout.
- Do not assume every Nuxt project uses the same adapter/runtime command.

### 3.3. Next.js

- Support standalone output only when the app is configured to produce it.
- Copy required static/public assets based on the specific output mode.
- Do not assume `.next/standalone` exists unless build output validation confirms it.
- Production command and working directory must be explicit.

### 3.4. Rust/Cargo

- Build in isolated workspace or controlled target dir.
- Support `cargo build --release` and configured `--bin`/target triple.
- Artifact path must resolve from Cargo metadata/config, not by guessing binary name.
- Copy required config/assets adjacent to binary or into release package as declared.

### 3.5. Custom

Support explicit `program`, `args`, `cwd`, environment map, timeout, expected outputs and packaging rules.

## 4. Build output and artifact manifest

Each successful build writes a manifest:

- schema version;
- app ID and build ID;
- source root and snapshot identity;
- Git commit/dirty flag when available;
- build command (redacted where needed);
- toolchain versions;
- start/end time and exit status;
- artifact roots and file hashes;
- warnings;
- environment requirements.

No secrets in manifest. Hash artifact files after build; fail promotion if required files are missing or hash calculation fails.

## 5. Release creation

Release folders are immutable after creation:

```text
<release_root>/<release_id>/
├── app/                    # Runtime artifact
├── release-manifest.json
└── checksums.sha256
```

Release IDs should be sortable and unique, for example timestamp + short random suffix. Do not overwrite an existing release ID. Copy from verified staging artifact into a temporary release folder, verify, then atomically rename to final release folder on same volume where supported.

No `.env` or secret material is packaged. Production config/secrets are injected from external config/secret store.

## 6. Deploy transaction

```text
Preflight
  -> Verify candidate release and hashes
  -> Validate ports/config and path permissions
  -> Record currently active release
  -> Acquire deploy lock
  -> Stop old process gracefully (with bounded timeout)
  -> Activate candidate release pointer/config
  -> Start candidate process
  -> Wait for readiness + health checks
       ├─ Success: mark deployment healthy; keep old release
       └─ Failure: stop candidate; restore old active pointer; start old release; verify rollback
```

V1 may briefly stop the old process during switch; zero-downtime deployment is not a requirement. Do not modify files in the current release. If a candidate fails, old release remains intact.

## 7. Health checks

Support configurable checks:

- process alive;
- TCP port accepts connection;
- HTTP endpoint returns allowed status (default 200–399 as configured);
- response contains expected marker (optional, avoid leaking sensitive body);
- startup grace period and timeout;
- consecutive success threshold;
- retry/backoff.

A process being alive is not sufficient to consider deploy successful.

## 8. Rollback

- Keep last N healthy releases (default 5; configurable).
- Keep currently running and last known good release regardless of retention count.
- Rollback selects a retained verified release.
- Use the same deployment transaction and health-check procedure.
- Record source deployment, target release, reason and health result.
- If rollback also fails, mark `Degraded`; do not delete either release and show operator action required.

## 9. Data migration

V1 should avoid automatic destructive data migrations. If a release requires a schema migration:

- Declare pre-deploy and post-deploy steps separately.
- Require explicit operator approval for irreversible migration.
- Backup before migration where feasible.
- Record migration version and result.
- Rollback must not claim data rollback unless a real restore/migration reversal was performed.

## 10. Build concurrency

- Different apps may build concurrently with configurable max concurrency.
- Same app may have only one build writing to the same staging profile at once.
- Each BuildId gets an isolated workspace/artifact/log folder.
- Global limit should account for disk space, RAM and CPU; start conservative.
- Cancel must terminate the full build process tree and mark the build outcome accurately.


---

# 08 — Port, Network, Ingress & Security

## 1. Local-first network defaults

- Apps bind to `127.0.0.1` by default unless app manifest explicitly requires another host.
- Do not expose every app port to LAN/Internet.
- Management UI/API is local-only in V1.
- Public ingress is disabled unless user explicitly configures it.
- Application ports are private backend ports; public clients should reach a reverse proxy/tunnel, not raw app ports.

## 2. Port Manager

Suggested configurable ranges (not mandatory defaults):

| Environment | Suggested range |
|---|---:|
| DEV | 30000–30999 |
| STAGING | 31000–31999 |
| PROD | 32000–32999 |

Port allocation rules:

1. Stable assignment per app + environment + protocol.
2. Lock the allocator while choosing/updating a lease.
3. Check registry conflicts and OS socket availability immediately before start.
4. Recheck bind/start result; a probe alone cannot guarantee the port stays free.
5. Store the actual allocated port and expose it in UI/CLI.
6. Allow manual override after conflict validation.
7. Release lease only when environment is removed or port explicitly reassigned.
8. Do not claim a reservation is guaranteed unless the manager owns and hands off the bound socket (not assumed for V1).

Applications may not all honor `PORT`/`HOST`. Each app manifest must declare supported environment variable names or command arguments. Never inject `PORT` and assume the app consumed it.

## 3. Host binding policy

- Default: `127.0.0.1` (or IPv6 loopback as configured).
- LAN binding: explicit opt-in and warning.
- Public binding (`0.0.0.0` / `::`): explicit opt-in, security warning and never default.
- Use firewall/provider integration only when implemented, capability-tested and confirmed by user. Do not silently alter OS firewall rules.

## 4. Ingress architecture

Define provider interface in V1, but do not enable network publishing automatically.

```text
Internet / Private Device
          │
          ▼
Ingress Provider (future)
          │
          ▼
Local reverse proxy / tunnel
          │
          ▼
127.0.0.1:<app_backend_port>
```

Provider candidates for later phases:

- Caddy: reverse proxy, host-based routing and HTTPS certificate management.
- Cloudflare Tunnel: outbound tunnel for publishing a configured app without opening inbound router ports.
- Tailscale: private network access between authorized devices.

These providers are optional adapters. Do not make them mandatory dependencies of Core or initial desktop binary.

## 5. Domain routing

Route record fields:

- route ID;
- app ID/environment;
- hostname;
- backend host/port;
- TLS mode/provider reference;
- exposure mode: `local`, `private`, `public`;
- enabled flag;
- authentication policy reference;
- last validation status.

One reverse proxy may route many hostnames to different localhost backend ports. Do not expose backend port ranges to the Internet.

## 6. Management plane protection

- Management API (if introduced later) binds to localhost/private interface only.
- Never publish unrestricted process start/stop/build/deploy endpoints.
- No anonymous remote shell or arbitrary command endpoint.
- Remote agent must use authenticated device identity, authorization scopes, request audit, replay protection and explicit allowlisted operations.
- Admin dashboard should be protected by authentication and access policy before any public hostname is activated.
- Separate public application routes from manager control plane routes.

## 7. Secrets

- Store secret references in manifests, not raw values.
- Prefer OS credential store or encrypted secret provider adapter.
- Redact secret environment keys and known secret values in logs.
- Do not put Cloudflare tokens, SSH keys, API keys, passwords or `.env` contents into registry/manifests/backups in plaintext.
- Config export must exclude secrets by default.

## 8. Network operation safety

Every operation that changes exposure must display:

- app and environment;
- hostname;
- backend address;
- exposure mode;
- authentication protection;
- expected public/private audience;
- exact provider action.

Require explicit confirmation before enabling LAN/public exposure. Disable/revert must be available. Record a timestamped audit event.

## 9. Network V1/V2 boundaries

V1:
- Port allocator;
- local TCP/HTTP health checks;
- display route-ready metadata;
- ingress provider interface and disabled state;
- no automatic DNS, firewall or tunnel changes.

V2:
- Caddy adapter and config validation/reload;
- Cloudflare Tunnel adapter if user configures it;
- domain and TLS status;
- Access/auth policy integration;
- explicit exposure confirmation.

V3:
- private remote control/agent only after a dedicated security review.


---

# 11 — Implementation Roadmap

## Delivery principle

Build a reliable Core first, then usable GUI screens backed by real functionality. No dashboard with fake data. Each phase must end with tests, screenshots (when GUI exists), CLI examples and a short completion report.

## Phase 0 — Repository foundation

Deliver:

- Cargo workspace and binaries: `tm-app`, `tm-app-manager` (desktop binary name can be `tm-app-manager`).
- `tm-domain`, `tm-app-core`, `tm-config`, platform traits.
- structured error/event models.
- global settings + versioned registry format.
- logging, lock and atomic write helper.
- CI checks: fmt, clippy, test, Windows build.

Exit criteria: clean build; CLI `version`, `doctor`, `settings show`; no UI required yet.

## Phase 1 — Workspace, Discovery & Path Settings

Deliver:

- multiple project roots;
- read-only discovery and registration;
- per-app path overrides;
- default staging inside source;
- effective path view and validation;
- safe source snapshot and exclusions;
- `.gitignore` suggestion only (not automatic modification).

Exit criteria: fixture project discovery, Unicode path test, snapshot excludes secrets and its own staging tree; no command executes during discovery.

## Phase 2 — Runtime & Port Manager

Deliver:

- environment model DEV/STAGING/PROD;
- process spawn/inspect/stop/restart;
- PID identity verification;
- log file redirection;
- port lease allocation and conflict checks;
- per-app/process lock;
- CLI runtime commands.

Exit criteria: GUI/CLI can identify same managed processes; stop doesn't affect unrelated process; process remains running after GUI closes.

## Phase 3 — Build & Staging

Deliver:

- build pipeline and operation events;
- Node/Nuxt/Next generic adapter and Rust adapter;
- build cancellation and concurrency;
- expected artifact validation;
- staging environment start + health checks;
- build logs and manifests.

Exit criteria: successful and failed fixture builds; staging runs in assigned port; production is untouched by staging build.

## Phase 4 — Release, Deploy & Rollback

Deliver:

- immutable release packaging;
- checksum verification;
- deployment journal;
- stop/switch/start/health-check transaction;
- rollback and release retention;
- confirmation flow for production operations.

Exit criteria: failed candidate automatically restores old release; no overwrite of current release; audit trail complete.

## Phase 5 — Native Rust GUI foundation

Deliver:

- `eframe` bootstrap;
- `tm-ui-kit` theme tokens and components;
- AppShell, sidebar, topbar, bottom operation panel;
- dark/light/system themes;
- application navigation;
- async command bridge and background events.

Renderer default: glow build profile; optional wgpu benchmark build. No webview.

Exit criteria: UI responsive during fixture build; theme and navigation tests; release build size recorded.

## Phase 6 — Functional GUI screens

Deliver:

- Overview;
- Applications and App Detail;
- Workspace settings;
- Build Center and Staging;
- Releases and Deployments;
- Process Monitor and Logs;
- modal/drawer/toast/empty/loading/error states.

Exit criteria: all primary controls call real use cases; GUI state matches CLI/Core state; no demo data.

## Phase 7 — Network & Ingress

Deliver in safe increments:

- port and route configuration UI;
- Caddy adapter/config validation;
- domain/TLS status;
- optional Cloudflare Tunnel integration;
- explicit exposure modes local/private/public;
- management plane local-only and access policy checks.

Exit criteria: can route a test app through configured proxy; disabling route removes exposure; never exposes Manager admin interface by default.

## Phase 8 — Linux/macOS portability and remote agent research

Deliver:

- Linux and macOS platform adapters;
- CI matrix and smoke tests;
- OS-specific install/distribution notes;
- evaluate remote agent in separate ADR.

Do not promise full support for an OS until runtime, path, process and native GUI tests pass there.

## Priority order

If time/resources are limited, prioritize Phase 0 → 4 before polishing GUI. The product's core value is safe lifecycle management; a beautiful dashboard without functioning build/deploy/rollback is not an acceptable release.


---

# 12 — AI Coding Agent Working Rules

## 1. Role

Implement `tm-app-manager` using this v2 documentation as the source of truth. Do not expand scope or replace architectural decisions without presenting evidence and recording an ADR.

## 2. Mandatory rules

1. All application code is Rust; Desktop GUI uses egui/eframe.
2. No Tauri, Electron, WebView, React, Next.js, TypeScript, HTML or CSS in the desktop product.
3. GUI and CLI use the same `tm-app-core` use cases.
4. Core/domain cannot import egui/clap/platform-specific types.
5. Staging default is per app under `<sourceRoot>/.tm-app-manager/staging`.
6. Build from a source snapshot, never directly into current Production release.
7. Production releases are immutable and persistent data is outside releases.
8. Project discovery must not execute scripts.
9. No public ingress or management API by default.
10. Do not kill unmanaged processes or delete user data.
11. Long-running operations must not block the GUI frame.
12. Never report an operation succeeded without checking its real exit/status/health result.

## 3. Work discipline

Before implementation:

- inspect repository and current code;
- read relevant specs and ADRs;
- identify existing features and preserve working functionality;
- state plan and files expected to change;
- resolve current dependency versions and MSRV.

During implementation:

- work in small phases;
- keep code compiling after each milestone;
- add tests with each core feature;
- run format, lint, unit, integration and platform build checks;
- do not use fake data as a substitute for unfinished integration;
- keep secrets and user-specific paths out of committed fixtures.

After each phase:

- summarize implemented functionality;
- list changed files/modules;
- report exact commands executed and results;
- list tests passed/failed/skipped;
- show known limitations and next phase;
- do not claim cross-platform support without tested targets.

## 4. GUI-specific rules

- Do not perform disk/process/network I/O in `eframe::App::ui`.
- Use async tasks/channels to communicate with Core.
- Avoid unbounded channels for high-frequency logs; use bounded queues and backpressure/drop policy with visible indication.
- Avoid full repaint loops while idle.
- Use reusable `tm-ui-kit` components and semantic theme tokens.
- Keep view state separate from domain state.
- All modals, buttons and menus must be functional or visibly disabled with a reason.
- Dark/Light/System themes must share the same layout and status semantics.

## 5. Build and release-specific rules

- Record source snapshot hash and build command.
- Validate expected artifact paths before creating release.
- Hash release artifacts.
- Use per-app locks and unique build/release IDs.
- Keep previous healthy release until new release passes health check.
- Rollback is a real process, not just changing a label/current pointer.
- Do not remove release folders while any managed process may still use them.

## 6. Security-specific rules

- Redact secrets in logs and diagnostics.
- No arbitrary remote command execution.
- No automatic firewall changes.
- Public exposure requires explicit opt-in and visible access policy.
- Use least privilege for OS integrations.
- Config parse failures must not cause destructive fallback writes.

## 7. Definition of Done

A task is complete only when:

- behavior matches the spec;
- success and failure paths are tested;
- logs and error messages are usable;
- docs/config examples are updated;
- no unrelated modules were broken;
- actual build/test output is reported.
