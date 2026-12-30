# 0004. Mọi câu chữ nằm trong text document

**Trạng thái:** Proposed

## Bối cảnh

README trỏ chữ bằng `text/vi.html#s1` ngay trong `story.json`, nên thêm tiếng Anh phải
nhân bản cả timeline. README cũng chưa có chỗ cho mô tả ảnh, và chưa giới hạn HTML nào
được phép, trong khi trình phát web sẽ chèn HTML đó vào trang.

## Quyết định

- `story.json` không chứa câu chữ nào. Nó chỉ trỏ tới `id`: `text.ref` cho lời của cảnh,
  `image.altRef` cho mô tả ảnh.
- Mỗi ngôn ngữ là một text document có cùng bộ `id`, khai báo bằng `alternate` trong
  manifest.
- Tên truyện, tác giả và định danh chỉ nằm trong manifest, nên bỏ `id` ở đầu
  `story.json`.
- Text document là tập con nhỏ của HTML, đồng thời là XML hợp lệ. Mọi thứ ngoài danh
  sách cho phép là lỗi.

## Phương án khác

- **Mô tả ảnh là chuỗi trong `story.json`:** câu chữ nằm ở hai nơi, người dịch dễ bỏ sót.
- **HTML bất kỳ rồi làm sạch khi phát:** mỗi trình phát làm sạch một kiểu, và lỗi làm
  sạch là lỗ hổng bảo mật.
- **Markdown:** không có `id` chuẩn, và có nhiều biến thể.

## Hệ quả

- Dịch truyện là sao chép một file rồi sửa chữ.
- Kiểm tra được bằng XML parser, vốn có sẵn ở mọi nền tảng.
- Viết tay chặt hơn HTML thường: phải viết `<br/>` và không có comment.
- Chưa có link. Thêm sau thì tương thích, cho phép trước rồi bỏ thì không.
