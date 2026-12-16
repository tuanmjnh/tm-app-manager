# ADR 0001 — Phạm vi Phase 0

- Ngày: 2026-12-13
- Trạng thái: Accepted

## Bối cảnh

Spec `docs/TM-App-Manager-Architecture-v1.md` mô tả một sản phẩm lớn (registry, build, runtime, deploy, ingress, logs). Chủ dự án chọn mốc đầu tiên là **Phase 0: scaffold đủ CLI + GUI shell**, không phải CLI-only và không phải vertical slice build.

Ràng buộc từ spec:

- Một Core cho cả CLI và GUI; React không chứa nghiệp vụ.
- Dữ liệu bền vững nằm ngoài thư mục release; không hardcode ổ đĩa.
- Không hiển thị dữ liệu demo, không báo Healthy/Running giả.
- Mỗi phase có test, docs, changelog, báo cáo (§17).

## Quyết định

1. **4 crate ở Phase 0**: `tm-domain` (entities + error taxonomy), `tm-platform` (OS facts qua `directories`), `tm-core` (use case: settings, doctor, atomic write), `tm-cli` (binary `tm-app`). `tm-build`, `tm-runtime`, `tm-deploy` tách ở Phase 2–3 khi có code thật.
2. **`tm-platform` đơn nhất**, không tách `tm-platform-windows`; tách khi cần Job Objects (Phase 2).
3. **Settings toàn cục = JSON có version + ghi atomic** (`tmp` → `sync_all` → `rename`). SQLite hoãn tới khi có dữ liệu quan hệ (registry/journal).
4. **Exit code CLI là hợp đồng ổn định**, ghi tại `docs/cli-exit-codes.md`, nguồn sự thật là `TmError::code()`.
5. **GUI Phase 0 chỉ có 1 command `core_info`** và capability `core:default`. Shell hiển thị đúng những gì Core trả về; các mục sidebar khác `disabled` + `aria-disabled`.
6. **`TM_APP_MANAGER_ROOT`** cho phép đổi gốc dữ liệu (portable install / test cô lập), thay cho việc hardcode `%APPDATA%`.

## Hệ quả

- Phase 0 không có registry, build, runtime, deploy — sidebar là khung, không phải tính năng.
- Thêm crate mới phải kèm lý do; mặc định mở rộng crate đã có.
- Khi thêm key settings mới, phải nâng `GLOBAL_SETTINGS_SCHEMA_VERSION` nếu build cũ không được phép ghi đè (hiện tại ghi lại sẽ bỏ key lạ — xem `save_settings`).
- Doctor không kiểm tra khả năng ghi của thư mục temp: đó là nhiễu môi trường, không phải dữ liệu của app.
