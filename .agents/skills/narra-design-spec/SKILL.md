---
name: narra-design-spec
description: Thiết kế hoặc sửa định dạng Narra, gồm story.json, manifest, text document, container, scene, timeline, hiệu ứng, state_at(t) và hành vi phát. Dùng khi thêm, đổi, bỏ một member, loại hiệu ứng, mã lỗi hay luật kiểm tra. Không dùng khi chỉ sửa code cho khớp đặc tả đã có.
---

# Thiết kế đặc tả

## Đọc trước

- Yêu cầu: truyện nào cần thay đổi này, hiện không làm được gì.
- `spec/narra-0.1.md`, phần liên quan và mục 9 về tương thích.
- `docs/decisions/README.md`: thay đổi có chạm quyết định đã chốt hay câu hỏi còn mở
  không.
- `docs/versioning.md`: có cần số phiên bản mới không.
- Nếu ảnh hưởng tới thời gian, hiệu ứng hay `state_at`:
  [references/playback.md](references/playback.md).

## Quy trình

1. Viết thử một đoạn `story.json` hoặc text document dùng tính năng mới. Nếu đoạn hiện
   tại đã diễn đạt được, dừng lại và nói vậy.
2. Tìm chuẩn mở đã giải quyết việc này. Dùng lại tên và nghĩa của nó nếu hợp.
3. Trả lời trước khi viết luật:
   - Reader cũ gặp nó thì sao? Truyện có còn đọc được không?
   - Người không nhìn, không nghe được thì nhận được gì?
   - Read và Study xử lý thế nào, khi không có đồng hồ?
   - Giá trị biên, giá trị thiếu và giá trị sai cho kết quả gì?
   - File cố ý phá hoại lợi dụng được gì?
4. Quyết định khó đảo ngược thì viết ADR, trạng thái Proposed.
5. Sửa theo thứ tự: spec, schema, fixture (theo `narra-test-conformance`), code.
6. Sửa truyện trong `examples/` nếu tính năng đáng minh họa.

## Kết quả

- Luật trong spec viết bằng tiếng Anh, dùng MUST, SHOULD, MAY đúng nghĩa và kiểm tra
  được. Lý do nằm trong ADR.
- Schema, fixture và code khớp với spec trong cùng thay đổi.

## Checklist

- [ ] Người chưa đọc code Rust triển khai được chỉ từ spec.
- [ ] Mỗi luật mới có ít nhất một fixture hoặc test vi phạm nó.
- [ ] Mã lỗi mới có trong Phụ lục A.
- [ ] Ví dụ JSON trong spec và README vẫn đúng.
- [ ] Đơn vị nằm trong tên: `durationMs`, `gainDb`.
- [ ] Bốn lệnh trong `AGENTS.md` đều đạt.
