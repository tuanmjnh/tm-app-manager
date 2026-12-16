# Changelog

Theo [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), version theo SemVer.

## [Unreleased]

## [0.1.0] — 2026-12-13

### Added

- Rust workspace (`tm-domain`, `tm-platform`, `tm-core`, `tm-cli`) với CI Windows.
- `TmError`/`ErrorCode` với exit code ổn định (0/1/3/4/5/6).
- `Platform` trait + `NativePlatform` (directories), override bằng `TM_APP_MANAGER_ROOT`.
- Settings toàn cục có version, ghi atomic (tmp → sync → rename), từ chối schema mới hơn.
- `run_doctor`: kiểm tra platform, quyền ghi config/data, parse settings, tính tuyệt đối của 6 root.
- CLI `tm-app version|doctor` với `--json` chỉ in JSON trên stdout.
- Tauri shell: command `core_info` thật, sidebar 9 mục, empty state không dữ liệu giả, theme system/light/dark.
- ADR Phase 0, `docs/cli-exit-codes.md`, báo cáo phase.
