---
name: narra-review
description: Review một thay đổi của Narra về tính đúng, tương thích, bảo mật và hiệu năng. Dùng khi được yêu cầu review diff, branch hoặc pull request, hoặc tự kiểm tra trước khi mở pull request. Chỉ báo cáo, không sửa khi chưa được yêu cầu.
---

# Review

## Đọc trước

- Toàn bộ diff và mục đích của thay đổi.
- `AGENTS.md`, phần "Luật chung".
- Phần đặc tả và ADR mà diff chạm tới.

## Quy trình

1. Chạy bốn lệnh trong `AGENTS.md`. Hỏng thì báo trước tiên.
2. Tìm theo thứ tự sau, dừng ở mức phù hợp với diff:

   **Đúng đặc tả.** Hành vi đổi mà spec, schema hoặc fixture không đổi, hay ngược lại.
   `fixtures/expected` đổi mà không có lý do từ đặc tả.

   **Tương thích.** File hợp lệ trước đây có bị từ chối, hoặc cho trạng thái khác không?
   Dữ liệu lạ có còn được bỏ qua không? Mã lỗi cũ có đổi nghĩa không?

   **Đầu vào độc hại.** Với code chạm tới container, manifest hoặc text document: tràn số,
   chỉ số ngoài mảng, đệ quy theo dữ liệu, cấp phát theo số do file khai, đường dẫn ra
   ngoài gói, HTML mà XML parser và HTML parser hiểu khác nhau.

   **Tất định.** Hàm toán không nhất quán giữa các nền tảng, thứ tự lấy từ `HashMap`, giờ hệ
   thống, kết quả phụ thuộc lần gọi trước.

   **Đọc được và tiếp cận được.** Có trường hợp nào chữ biến mất vì ảnh, âm thanh hay hiệu
   ứng hỏng không?

   **Dư thừa.** Code, tùy chọn hoặc dependency chưa có nơi dùng. Tài liệu nói lại điều đã có
   ở chỗ khác.

3. Với mỗi nghi ngờ, dựng một file hoặc một lời gọi cụ thể gây ra lỗi. Không dựng được thì
   ghi rõ là chưa chắc, hoặc bỏ.

## Kết quả

Danh sách lỗi, nặng trước nhẹ sau. Mỗi lỗi có `file:dòng`, đầu vào gây lỗi, hậu quả và
hướng sửa. Không có lỗi thì nói vậy và nêu phần nào chưa kiểm tra được.

## Checklist

- [ ] Mỗi lỗi có tình huống cụ thể.
- [ ] Phân biệt lỗi mới với lỗi có từ trước.
- [ ] Không báo những gì `rustfmt` và `clippy` đã lo.
