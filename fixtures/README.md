# Fixtures

Dữ liệu kiểm thử cho `story.json`, dùng được với mọi ngôn ngữ lập trình.

| Thư mục | Nội dung |
| --- | --- |
| `valid/` | Truyện hợp lệ |
| `invalid/` | Truyện phải bị từ chối. Mỗi file minh họa một luật |
| `expected/` | Kết quả mong đợi, cùng tên file |

Kết quả cho truyện hợp lệ gồm cảnh báo và trạng thái ở vài thời điểm. `atMs` là thời
gian truyền vào `state_at`, `state` có dạng ở mục 6 của
[đặc tả](../spec/narra-0.1.md):

```json
{ "diagnostics": [], "states": [{ "atMs": 0, "state": {} }] }
```

Kết quả cho truyện không hợp lệ gồm mọi lỗi theo thứ tự tìm thấy. `schemaAccepts` cho
biết riêng JSON Schema có chấp nhận file đó không:

```json
{ "diagnostics": [{ "severity": "error", "code": "", "location": "" }], "schemaAccepts": false }
```

Số được so với sai số 1e-9. Lời của thông báo lỗi không được so.

## Thêm hoặc sửa

1. Viết file trong `valid/` hoặc `invalid/`.
2. Tạo file cùng tên trong `expected/`. Với truyện hợp lệ, liệt kê các thời điểm cần lấy
   mẫu: `{ "states": [{ "atMs": 0 }, { "atMs": 500 }] }`. Với truyện không hợp lệ, `{}`
   là đủ.
3. Sinh phần còn lại:

   ```bash
   NARRA_BLESS=1 cargo test -p narra-core --test conformance
   ```

4. **Tự tính lại từng giá trị mới từ đặc tả.** Lệnh trên chép kết quả của code, kể cả khi
   code sai.
5. Chạy `cargo test` không có `NARRA_BLESS`.
