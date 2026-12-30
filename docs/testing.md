# Kiểm thử và conformance

Một implementation tuân thủ Narra khi nó cho cùng kết quả với `fixtures/`. Rust
không có quyền ưu tiên: nếu code và đặc tả khác nhau thì sửa code, hoặc sửa đặc tả
kèm lý do.

| Lớp | Kiểm tra | Ở đâu |
| --- | --- | --- |
| Conformance | Mã lỗi và `state_at(t)` khớp fixture | `crates/narra-core/tests/conformance.rs` |
| Schema | Schema và validator không mâu thuẫn trên từng fixture | Cùng file |
| Spec | Mọi mã lỗi ở Phụ lục A.1 đều có fixture, và ngược lại | Cùng file |
| Gói | Container, manifest, text document và đầu vào độc hại | `crates/narra-pack/tests/package.rs` |
| Đầu cuối | Đóng gói, kiểm tra và đọc truyện mẫu | `crates/narra-cli/tests/cli.rs` |
| Tài liệu | Link nội bộ và frontmatter của skill | `scripts/check-docs.py` |

Định dạng fixture và cách thêm mới: [`fixtures/README.md`](../fixtures/README.md).

## Quy ước

- Schema viết tay, vì nó là một phần của chuẩn và không nên phụ thuộc kiểu dữ liệu
  Rust. Test giữ hai bên khớp nhau.
- So sánh số với sai số 1e-9 để implementation khác dùng cách tính khác vẫn đạt.
- Lời của thông báo lỗi không nằm trong hợp đồng, chỉ mã và vị trí.

## Khoảng trống đã biết

- Fixture cấp gói đang nằm trong test Rust, nên implementation khác chưa dùng lại
  được. Tách ra khi có implementation thứ hai.
- Member lạ bên trong một hiệu ứng đã biết, ví dụ gõ sai tên, bị bỏ qua mà không có
  cảnh báo.
- Chưa có fuzzing cho `Package::read_from` và text document. Cần có trước khi trình
  phát mở file từ nguồn lạ.
