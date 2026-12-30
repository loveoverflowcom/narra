---
name: narra-design-architecture
description: Phân tích kiến trúc Narra và ghi ADR. Dùng khi thêm crate, dependency, player hay cầu nối WASM/FFI, khi chuyển trách nhiệm giữa các crate, đổi API công khai, hoặc cần so sánh phương án khó đảo ngược. Không dùng cho thay đổi nằm gọn trong một module.
---

# Thiết kế kiến trúc

## Đọc trước

- Vấn đề cụ thể và nơi nó xuất hiện trong code.
- `docs/architecture.md`, `docs/decisions/README.md` và ADR liên quan.
- `docs/roadmap.md`: việc này thuộc milestone nào.

## Quy trình

1. Nêu vấn đề bằng một ví dụ có thật. Nếu nó chỉ xảy ra ở milestone sau, ghi vào roadmap
   rồi dừng.
2. So ít nhất hai phương án, trong đó có phương án không làm gì. Với mỗi cái: chạm crate
   nào, thêm dependency gì, sau này bỏ có khó không.
3. Kiểm tra ranh giới trong bảng của `docs/architecture.md`. Muốn phá một ranh giới thì
   phải có ADR.
4. Với dependency mới, xem cây phụ thuộc thật, giấy phép, và khả năng build cho WASM:

   ```bash
   cargo tree -p narra-pack -e normal
   ```

   ```bash
   cargo check -p narra-core -p narra-pack --target wasm32-unknown-unknown
   ```

5. Viết ADR từ `docs/decisions/0000-template.md`, dùng số kế tiếp, trạng thái Proposed.
   Chỉ chủ dự án chuyển sang Accepted.
6. Thêm dòng vào bảng trong `docs/decisions/README.md`. Cập nhật `docs/architecture.md`
   nếu cấu trúc đổi.

## Kết quả

Một ADR ngắn có khuyến nghị rõ ràng, và code nếu được yêu cầu triển khai.

## Checklist

- [ ] ADR nêu cả điều bị mất và dấu hiệu cần xem lại.
- [ ] Không có crate, module hay trait nào chưa có nơi dùng.
- [ ] Dependency chỉ đi theo hướng cầu nối → pack → core.
- [ ] ADR cũ bị thay thế đã ghi số của ADR mới.
