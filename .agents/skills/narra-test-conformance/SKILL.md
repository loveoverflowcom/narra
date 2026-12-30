---
name: narra-test-conformance
description: Tạo fixture Narra và kiểm tra implementation có tuân thủ đặc tả. Dùng khi thêm hoặc sửa file trong fixtures/, khi conformance test hỏng, khi nghi code, schema và spec lệch nhau, hoặc khi kiểm tra một implementation mới. Không dùng để đổi luật của định dạng.
---

# Fixture và conformance

## Đọc trước

- Luật cần kiểm tra trong `spec/narra-0.1.md`.
- `fixtures/README.md`: định dạng file và lệnh sinh kết quả.
- `docs/testing.md`: lớp test nào phụ trách việc gì.

## Quy trình

### Thêm fixture

1. Chọn đúng chỗ. Luật của `story.json` thì dùng `fixtures/`. Luật của container,
   manifest hay text document thì thêm một dòng vào `crates/narra-pack/tests/package.rs`.
2. Bắt đầu từ `fixtures/valid/minimal.json` và chỉ đổi một thứ. Đặt tên theo luật bị vi
   phạm, ví dụ `timeline-gap`.
3. Tính kết quả mong đợi từ đặc tả **trước**, rồi mới chạy lệnh sinh theo
   `fixtures/README.md` và so hai bên.

### Khi kết quả lệch

1. Tìm câu trong đặc tả quyết định kết quả đúng.
2. Đặc tả rõ ràng: sửa bên sai, là code, schema hoặc fixture.
3. Đặc tả mơ hồ hoặc sai: chuyển sang `narra-design-spec`. Đừng sửa fixture cho khớp code.

## Kết quả

Fixture mới hoặc bản sửa, kèm câu trong đặc tả làm căn cứ.

## Checklist

- [ ] Mỗi fixture trong `invalid/` chỉ minh họa một luật.
- [ ] Đã tự tính lại mọi giá trị mà lệnh sinh thay đổi.
- [ ] `git diff fixtures/expected` chỉ có thay đổi đã dự tính.
- [ ] `cargo test --workspace` đạt khi không có `NARRA_BLESS`.
