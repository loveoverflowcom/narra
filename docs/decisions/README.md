# Quyết định

Mỗi quyết định khó đảo ngược có một ADR, viết theo [mẫu](0000-template.md).

- **Accepted**: đã chốt. Muốn đổi thì viết ADR mới thay thế.
- **Proposed**: đã có trong đặc tả và code để thử, nhưng chờ chủ dự án đồng ý.
- **Open**: chưa có câu trả lời. Đừng tự chọn trong lúc viết code.

| ADR | Quyết định | Trạng thái |
| --- | --- | --- |
| [0001](0001-package-container.md) | Gói ZIP dựng trên Readium manifest | Accepted |
| [0002](0002-pure-core.md) | Core thuần logic, `state_at(t)` tất định | Accepted |
| [0003](0003-tiled-timeline.md) | Cảnh nối liền nhau, transition thuộc cảnh đến | Proposed |
| [0004](0004-language-neutral-story.md) | Mọi câu chữ nằm trong text document | Proposed |

0001 và 0002 ghi lại điều README đã nêu từ đầu.

## Câu hỏi còn mở

| # | Câu hỏi | Vì sao đáng lo | Chốt trước |
| --- | --- | --- | --- |
| Q1 | Giấy phép: MIT hoặc Apache-2.0 cho code, CC BY 4.0 cho đặc tả, như README dự kiến? | Chưa có file giấy phép thì chưa ai được phép dùng hay đóng góp | Nhận đóng góp từ ngoài |
| Q2 | Chữ nằm ở đâu trên canvas, dùng font nào? | Đặc tả chưa nói, nên hai trình phát sẽ hiện khác nhau. Font trong gói chưa có tác dụng | M2 |
| Q3 | AAC có nên là codec âm thanh cơ bản? | AAC phụ thuộc bộ giải mã của hệ điều hành và có lịch sử bằng sáng chế. Cần thử thật trên ba trình duyệt, so với Opus | M2 |
| Q4 | Tên miền, đăng ký media type, `$id` của schema, `conformsTo` | Khó đổi sau khi phát hành | M3 |
| Q5 | Readium có bắt buộc link `self` trong manifest đã đóng gói không? | Chưa đọc được bản gốc khi viết đặc tả này. Hiện coi là không bắt buộc | M3 |
| Q6 | Lời đọc và thời lượng cảnh khác nhau theo ngôn ngữ thì mô tả thế nào? | Bản dịch dài hơn có thể không kịp đọc trong cùng thời lượng | Có giọng đọc |
| Q7 | Truyện chưa biết `durationMs` thì mô tả thế nào? | Live cần điều này | Live |
| Q8 | Dữ liệu cho Study: câu hỏi, chỗ ẩn chữ | README nêu Study nhưng chưa có dữ liệu nào cho nó | Study |
| Q9 | Dự phòng cho AVIF và Opus có dùng `alternate` không? | Hiện chỉ cảnh báo khi dùng codec ngoài mức cơ bản | Dùng codec ngoài mức cơ bản |
