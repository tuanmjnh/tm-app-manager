# Báo cáo Phase 0 — Nền móng

Ngày: 2026-12-13 · Nhánh: `phase-0-foundation` · Version: 0.1.0

Mốc: scaffold đủ CLI + GUI shell, chưa có registry/build/runtime/deploy.

## 1. Module đã triển khai

| Crate/module | Nội dung |
|---|---|
| `tm-domain` | `TmError` (Config/Io/SchemaVersion/Platform/NotImplemented), `ErrorCode` 0/1/3/4/5/6, `GLOBAL_SETTINGS_SCHEMA_VERSION = 1` |
| `tm-platform` | trait `Platform` (name/config/data/temp/home), `NativePlatform` qua `directories`, override `TM_APP_MANAGER_ROOT` |
| `tm-core::atomic` | `write_atomic`: file tạm cùng thư mục → `sync_all` → `rename`, xoá tmp khi lỗi |
| `tm-core::settings` | `GlobalSettings`/`PathDefaults` (camelCase JSON), `default_settings`, `load_settings` (từ chối schema mới hơn), `save_settings` |
| `tm-core::doctor` | `DoctorReport`/`Check`/`CheckStatus`, 5 check: platform, quyền ghi config, quyền ghi data, parse settings, tính tuyệt đối của 6 root |
| `tm-cli` | binary `tm-app`: `version`, `doctor`, `--json`, `--verbose` (log ra stderr) |
| `apps/desktop` | Tauri 2 shell: command `core_info`, sidebar 9 mục (chỉ Overview bật), top bar chọn theme thật, empty state lấy số liệu Core |

## 2. File quan trọng

- `crates/tm-domain/src/error.rs` — nguồn sự thật của exit code.
- `crates/tm-core/src/settings.rs` — schema settings + ghi atomic.
- `crates/tm-core/src/doctor.rs` — logic doctor dùng chung CLI và GUI.
- `crates/tm-cli/src/main.rs`, `src/output.rs` — adapter CLI.
- `apps/desktop/src-tauri/src/lib.rs` — command `core_info` (gọi `run_doctor`, không hardcode).
- `apps/desktop/src/{App.tsx,components/**,lib/ipc.ts,index.css}` — shell + tokens semantic.
- `docs/cli-exit-codes.md`, `docs/decisions/0001-phase-0-scope.md`, `CHANGELOG.md`.

## 3. Quyết định kỹ thuật và lý do

1. **4 crate** thay vì 19: chỉ tạo crate khi có code thật; `tm-build`/`tm-runtime`/`tm-deploy` để Phase 2–3.
2. **Settings JSON có version + ghi atomic** thay vì SQLite: chưa có dữ liệu quan hệ; SQLite sẽ vào cùng registry/journal.
3. **`TM_APP_MANAGER_ROOT`** để test cô lập và portable install, thay vì hardcode `%APPDATA%`.
4. **Doctor dùng `default_settings` khi chưa có `settings.json`** để báo đường dẫn thật sẽ dùng, thay vì "skipped" vô nghĩa.
5. **GUI không suy diễn**: `healthy` lấy từ `report.is_healthy()`; không có nút giả, mục chưa có thì `disabled` + `aria-disabled`.
6. **Capability chỉ `core:default`**: Phase 0 không cần fs/shell/opener.
7. **Test fixture trong `target/test-tmp`**: môi trường agent từ chối ghi `%TEMP%`, code production không đổi.

## 4. Lệnh đã chạy và kết quả thật

| Lệnh | Kết quả |
|---|---|
| `cargo fmt --all --check` | exit 0 |
| `cargo clippy --all-targets --all-features -- -D warnings` | exit 0, không warning |
| `cargo test --workspace` | 18 passed, 0 failed (cli 4, domain 2, core 10, platform 2) |
| `cargo build` (apps/desktop/src-tauri) | `Finished dev profile` |
| `pnpm exec tauri build --no-bundle` | exit 0, `Finished release profile` 2m37s, exe tại `target/desktop/release/` |
| `pnpm lint` | exit 0 |
| `pnpm test` | 1 file / 1 test passed |
| `pnpm build` | dist 13.43 kB CSS + 224.22 kB JS |
| `tm-app version` | `tm-app 0.1.0 (core 0.1.0, schema 1, windows)` |
| `tm-app doctor` (có `TM_APP_MANAGER_ROOT`) | 5 check, healthy, exit 0 |
| `tm-app doctor --json` | JSON hợp lệ duy nhất trên stdout, camelCase |
| Render bundle qua `vite preview` + Playwright | sidebar 9 mục, "Chưa có ứng dụng nào được đăng ký.", `Core 0.1.0 · windows · schema 1` |

## 5. Lỗi chưa giải quyết

1. **Không mở được cửa sổ Tauri trong sandbox của agent**: `pnpm tauri dev` → `Failed to setup app: Access is denied. (os error 5)` khi tạo WebView2/window. Nguyên nhân là sandbox chặn ghi ngoài workspace (`%APPDATA%`, `%LOCALAPPDATA%`), không phải lỗi code: cùng binary build sạch, frontend render đúng. **Cần chạy `pnpm -C apps/desktop tauri dev` trên máy thật để xác nhận cửa sổ.**
2. **`tm-app doctor` mặc định trong sandbox trả exit 6** vì `%APPDATA%\tm-app-manager` không ghi được — hành vi đúng (doctor báo thật), không phải bug.
3. **Chưa có lệnh ghi `settings.json`**: file chỉ được tạo khi có use case gọi `save_settings`; hiện `doctor` dùng defaults. Phase 1 sẽ thêm khi có registry.
4. **`save_settings` bỏ key lạ** do build mới hơn ghi: đã ghi `shortcut:` trong code; xử lý khi settings có key do phiên bản khác sở hữu.

## 6. Rủi ro còn lại

- **Theme tối** chỉ được kiểm bằng token + `class="dark"`, chưa có test tự động; rủi ro lệch màu giữa dashboard/bảng sau này.
- **`GLOBAL_SETTINGS_SCHEMA_VERSION` chỉ chặn chiều mới hơn**; chưa có migration cho bản cũ.
- **Chưa test trên macOS/Linux**: code dùng `directories` + `std::env::consts::OS`, nhưng CI hiện chỉ Windows (theo yêu cầu Windows-first).
- **Vite 8 / TypeScript 7 rất mới**: đã build và test pass; nếu tooling Tauri gặp lỗi lạ, hạ `typescript` về 5.x và ghi lý do.
- **CSP** đã đặt chặt nhưng chưa kiểm bằng trình duyệt thật khi chạy trong Tauri.

## 7. Hậu kiểm code review (cùng ngày)

Review nhánh `516b353..60e35e0`: 0 Critical, 7 Important. Đã sửa và kiểm lại:

| Vấn đề | Cách sửa | Kiểm chứng |
|---|---|---|
| `src-tauri/Cargo.lock` lệch manifest từ `cd781fc` | Commit lock đã regenerate; thêm `--locked` vào bước `tauri build` CI | `cargo build --locked` exit 0 |
| `tsconfig.app.json` thiếu `strict` | Thêm `strict` + `noUncheckedSideEffectImports`; code vốn đã strict-clean | `pnpm build` (tsc -b) exit 0 |
| Doctor báo healthy khi cả 6 root nằm trên volume không tồn tại | `roots_check` kiểm ancestor gần nhất phải là thư mục; có test | `settings.json` trỏ `Q:/TM/*` → `[fail] settings.values`, exit 6 |
| `TM_APP_MANAGER_ROOT` tương đối ghi ra ngoài app root | Từ chối qua `TmError::Platform`; test `relative_root_override_is_rejected` | `doctor` với `..\relroot` → exit 5 kèm thông báo |
| CSP thiếu `connect-src ipc:` | Thêm vào `tauri.conf.json` | chưa xác minh trong webview thật |
| 6 root mặc định nằm trong Roaming | `data_dir()` chuyển sang `data_local_dir()`; `default_settings` suy ra root từ `data_dir()` | `doctor` với root override in đúng đường dẫn local |
| Chưa lint crate `src-tauri` trong CI | Thêm `cargo fmt --check` + `cargo clippy -D warnings` cho manifest đó | fmt 0, clippy 0 |
| BOM UTF-8 làm settings.json không parse được | Strip BOM trước `serde_json`; test `utf8_bom_is_tolerated` | test pass |
| `--verbose` không in gì | Thêm một dòng `tracing::debug!` lúc khởi động | `--verbose` in ra stderr |
| `save_settings` fail trên máy mới vì thiếu thư mục config | `create_dir_all` parent trước khi ghi; test `save_creates_the_missing_config_directory` | test pass |
| Test `failed_write_leaves_original_intact` không test đúng tên | Đổi sang target là thư mục cùng đường dẫn, kiểm không còn file tạm | test pass |
| README crate thiếu dòng phụ thuộc (§17.14) | Thêm cho `tm-domain`, `tm-core` | — |
| `docs/cli-exit-codes.md` mô tả quá rộng cho code 3 | Sửa thành "cannot be parsed, or its values are invalid" | — |

Chưa sửa (ghi nhận, rẻ hơn khi làm cùng Phase 1–2): retry `ERROR_ACCESS_DENIED` cho `rename` trên Windows, fsync thư mục cha, `schemaVersion` thấp hơn bản hỗ trợ, theme chưa lưu `localStorage`, `@vitest/coverage-v8` chưa dùng, chưa pin `packageManager`.

## 8. Phase tiếp theo và tiêu chí hoàn thành

**Phase 1 — App Registry + Workspace Discovery + per-app path settings + snapshot**

Hoàn thành khi:

- `tm-app app add|list|remove` ghi registry atomic, có backup trước khi sửa.
- Phát hiện stack (Node/Nuxt/Next/Rust/custom) từ file manifest, không chạy script.
- Staging mặc định `<sourceRoot>/.tm-app-manager/staging`, production ngoài source root, không hardcode ổ đĩa.
- Snapshot build chỉ copy file đã khai báo, không follow symlink ngoài policy.
- GUI đọc danh sách app thật từ Core (không demo data), empty state chuyển thành danh sách khi có app.
- Test: registry round-trip, path an toàn (từ chối source root/home/root), discovery trên fixture repo, GUI list.
