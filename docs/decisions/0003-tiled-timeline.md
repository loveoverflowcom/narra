# 0003. Cảnh nối liền nhau, transition thuộc cảnh đến

**Trạng thái:** Proposed

## Bối cảnh

README phác thảo `startMs`, `endMs` và `transition` nhưng chưa nói: giữa hai cảnh có
khoảng trống thì hiện gì, hai cảnh chồng nhau thì cảnh nào thắng, transition chạy lúc
nào, và `state_at` ở đúng điểm cuối trả về gì.

## Quyết định

- Cảnh lát kín timeline: cảnh đầu bắt đầu ở 0, cảnh sau bắt đầu ở nơi cảnh trước kết
  thúc, cảnh cuối kết thúc ở `durationMs`.
- Mỗi cảnh là khoảng nửa mở `[startMs, endMs)`. Thời gian ngoài truyện được kẹp về
  `durationMs`, nơi trả về điểm kết thúc của cảnh cuối. Mọi `t` đều có đúng một kết quả.
- Transition thuộc cảnh đến và chạy trong phần đầu của cảnh đó. Cảnh trước đứng yên ở
  trạng thái kết thúc. Thiếu cảnh trước thì coi là canvas trống.
- Mọi hiệu ứng là object có `type`, và mọi thời lượng tên là `durationMs`. README dùng
  chuỗi `"in": "blur"` không có thời lượng và dùng `ms` cho transition.

## Phương án khác

- **Chỉ ghi thời lượng từng cảnh:** gọn hơn và không thể sai khớp, nhưng sửa một cảnh
  sẽ đẩy mọi cảnh sau lệch khỏi nhạc.
- **Cho cảnh chồng nhau để tạo transition:** `state_at` phải trả về nhiều cảnh và cần
  thêm luật thứ tự.

## Hệ quả

- `endMs` và `durationMs` là thông tin lặp, đổi lại lỗi gõ sai bị phát hiện ngay.
- Chèn một cảnh vào giữa phải sửa thời gian các cảnh sau. Xem lại nếu viết tay thấy
  phiền; có thể giải quyết bằng công cụ.
