# TM App Manager — Bộ tài liệu kiến trúc và triển khai v2

> **Dành cho AI Coding Agent và người phụ trách dự án**  
> Project: `tm-app-manager`  
> Architecture: **Rust Core + Native Rust GUI (egui/eframe) + CLI**  
> UI: Linear Flat Glassmorphism + Bento UI, Dark / Light / System  
> Target: Windows trước; kiến trúc portable để mở rộng Linux và macOS  
> Phiên bản tài liệu: v2.0 · Ngày: 2026-12-13

## 1. Quyết định cốt lõi

Bản v2 thay thế hoàn toàn quyết định GUI của bản v1:

- GUI viết hoàn toàn bằng Rust với `egui` + `eframe`.
- **Không sử dụng** Tauri, Electron, React, Next.js, TypeScript, HTML hoặc CSS cho Desktop UI.
- CLI dùng `clap`; GUI và CLI gọi chung `tm-app-core`.
- Mặc định staging được đặt trong thư mục của từng project tại `<source_root>/.tm-app-manager/staging`.
- Production releases, persistent data và logs được tách khỏi source theo đường dẫn tùy chỉnh từng app.
- Core không phụ thuộc GUI framework, CLI framework hoặc hệ điều hành cụ thể.
- V1 tập trung quản lý local DEV / STAGING / PROD. Ingress/public access có interface nhưng mặc định tắt.

## 2. Đọc tài liệu theo thứ tự

| Thứ tự | Tài liệu | Mục đích |
|---|---|---|
| 1 | [00-decisions.md](docs/00-decisions.md) | Các quyết định đã chốt, không tự ý đổi |
| 2 | [01-architecture.md](docs/01-architecture.md) | Kiến trúc tổng thể và luồng dữ liệu |
| 3 | [02-repository-structure.md](docs/02-repository-structure.md) | Cargo workspace và trách nhiệm từng crate |
| 4 | [03-core-contracts.md](docs/03-core-contracts.md) | Domain model, use cases, event, error |
| 5 | [04-cli-spec.md](docs/04-cli-spec.md) | Đặc tả CLI |
| 6 | [05-ui-design-system.md](docs/05-ui-design-system.md) | Design system và các màn hình egui |
| 7 | [06-workspace-storage.md](docs/06-workspace-storage.md) | Workspace, path settings, staging và discovery |
| 8 | [07-build-release-deploy.md](docs/07-build-release-deploy.md) | Build, staging, release, deploy, rollback |
| 9 | [08-network-security.md](docs/08-network-security.md) | Port, domain, ingress và bảo mật |
| 10 | [09-configuration-schemas.md](docs/09-configuration-schemas.md) | Cấu hình JSON và quy tắc migration |
| 11 | [10-testing-acceptance.md](docs/10-testing-acceptance.md) | Test plan và acceptance criteria |
| 12 | [11-roadmap.md](docs/11-roadmap.md) | Phase triển khai |
| 13 | [12-ai-working-rules.md](docs/12-ai-working-rules.md) | Quy tắc làm việc cho AI Coding Agent |

Các quyết định kiến trúc quan trọng được ghi thêm tại thư mục [adr/](adr/). Cấu hình ví dụ nằm trong [examples/](examples/).

## 3. Hướng dẫn AI bắt đầu

1. Đọc README và toàn bộ `docs/00` đến `docs/03` trước khi tạo code.
2. Tạo repository skeleton và Cargo workspace; chưa làm UI dashboard trước khi Core contracts được xác định.
3. Hoàn tất Phase 0 và Phase 1 theo `docs/11-roadmap.md`.
4. Chạy test và báo cáo kết quả thực tế trước khi chuyển phase.
5. Không tự ý đưa lại Tauri/WebView/React hoặc chuyển staging sang global root làm mặc định.

## 4. Dependency baseline đã đối chiếu

Tài liệu kiểm tra nguồn chính thức ngày 2026-12-13. Dải phiên bản được tham khảo:

| Crate | Baseline tham khảo | Ghi chú |
|---|---:|---|
| `egui` / `eframe` | `0.38.x` | Cùng nhánh UI |
| `egui_extras` | `0.38.x` | Chỉ thêm tính năng thực sự cần |
| `egui_dock` | `0.23.x` | Tương thích `egui 0.38`; optional |
| `clap` | `4.6.x` | CLI derive |
| `tokio` | `1.54.x` | Async process/I/O; bật feature có chọn lọc |
| `sysinfo` | `0.40.x` | Kiểm tra MSRV; docs hiện hành ghi Rust 1.95+ |
| `rfd` | `0.18.x` | Native file dialog; bọc sau adapter |
| `dirs` | `7.x` | Lấy thư mục cấu hình/cache/data theo OS |

Đây là baseline để AI kiểm tra và resolve phiên bản tại thời điểm build, không phải chỉ thị tự động nâng mọi dependency. Luôn commit `Cargo.lock`, chạy `cargo tree -d`, `cargo audit` (nếu môi trường có), và kiểm tra MSRV trước khi khóa phiên bản.

## 5. Tài liệu tham khảo chính thức

- [egui repository](https://github.com/emilk/egui)
- [egui docs](https://docs.rs/egui/latest/egui/)
- [eframe docs](https://docs.rs/eframe/latest/eframe/)
- [eframe changelog](https://github.com/emilk/egui/blob/main/crates/eframe/CHANGELOG.md)
- [egui_extras](https://docs.rs/egui_extras/latest/egui_extras/)
- [egui_dock](https://docs.rs/egui_dock/latest/egui_dock/)
- [clap](https://docs.rs/clap/latest/clap/)
- [Tokio process](https://docs.rs/tokio/latest/tokio/process/)
- [sysinfo](https://docs.rs/sysinfo/latest/sysinfo/)
- [rfd](https://docs.rs/rfd/latest/rfd/)
- [dirs](https://docs.rs/dirs/latest/dirs/)

---

**Source of truth:** bộ tài liệu v2 này thay thế tài liệu `TM-App-Manager-Architecture-v1.md`. Nếu có mâu thuẫn, tuân theo v2 và ghi ADR nếu cần thay đổi quyết định.
