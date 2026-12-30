# 0001. Gói ZIP dựng trên Readium manifest

**Trạng thái:** Accepted

## Bối cảnh

Một truyện gồm chữ, ảnh, nhạc và timeline, cần đi cùng nhau trong một file, mở được
khi không có mạng và sửa được bằng công cụ phổ thông.

## Quyết định

File `.narra` là ZIP với entry đầu `mimetype` không nén, như EPUB. `manifest.json`
theo Readium Web Publication Manifest. Timeline nằm riêng trong `story.json`.

Đường dẫn chỉ dùng chữ cái ASCII, chữ số và `.`, `_`, `-`. Nhờ vậy không còn lỗ hổng
`..`, một tên có dấu không bị hiểu thành hai tên vì hai cách mã hóa Unicode, và cùng
một chuỗi dùng được cho ZIP, URL và mọi hệ điều hành.

## Phương án khác

- **Dạng nhị phân riêng:** phải tự viết mọi công cụ.
- **EPUB có thêm timeline:** kéo theo cả bộ quy tắc của EPUB, trong khi reader EPUB
  vẫn không phát được timeline.
- **Manifest tự thiết kế:** phải nghĩ lại metadata, ngôn ngữ và tài nguyên.

## Hệ quả

- Mục lục của ZIP nằm cuối file, nên streaming sẽ dùng các file rời trên HTTP chứ
  không đọc dần ZIP.
- Tác giả không đặt tên file có dấu được. `narra validate` báo lỗi rõ.
