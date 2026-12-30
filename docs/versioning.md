# Phiên bản và tương thích

Quy tắc bắt buộc cho reader nằm ở [mục 9 của đặc tả](../spec/narra-0.1.md#9-compatibility).
Trang này nói cách dự án quản lý phiên bản.

## Hai số phiên bản

| Phiên bản | Ở đâu | Tăng khi |
| --- | --- | --- |
| Định dạng | `version` trong `story.json`, tên file spec và schema | Đặc tả đã phát hành thay đổi |
| Crate | `Cargo.toml`, chung cho cả workspace, theo SemVer | Phát hành code |

Hai số độc lập: crate `0.4.0` vẫn có thể đọc định dạng `0.1`.

## Giai đoạn 0.x

- Đặc tả còn ghi **Draft** thì được sửa tại chỗ, không tăng số.
- Sau khi phát hành, mọi thay đổi về nghĩa cần số mới, file spec mới và file schema
  mới. File cũ giữ nguyên.
- 0.x mới được phép phá vỡ 0.x cũ, nhưng ADR phải nêu cách chuyển đổi file cũ.

## Từ 1.0

Thay đổi được coi là **tương thích** khi reader cũ bỏ qua nó mà truyện vẫn đọc được:
thêm member không bắt buộc, thêm loại hiệu ứng. Các thay đổi sau cần major mới: đổi nghĩa, đổi đơn vị, đổi giá trị mặc định,
thêm member bắt buộc, bỏ member.

Đặc tả không bao giờ dùng tên bắt đầu bằng `x-`. Tiền tố đó dành cho phần mở rộng
riêng.
