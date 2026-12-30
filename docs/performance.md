# Hiệu năng

Đo trước, tối ưu sau. Một thay đổi vì hiệu năng phải kèm số trước và sau; thay đổi
làm code phức tạp hơn mà không nhanh hơn rõ rệt thì bỏ.

## Đo gì

| Chỉ số | Công cụ | Trạng thái |
| --- | --- | --- |
| Thời gian parse, `state_at` khi tua ngẫu nhiên | `cargo bench -p narra-core` | Có |
| Kích thước gói | `narra pack`, `narra inspect` | Có |
| Thời gian từ mở file tới khung hình đầu, độ trễ tua | Trình phát web | Khi có trình phát |
| CPU và bộ nhớ khi phát, kích thước WASM | Trình phát web | Khi có trình phát |

Chưa đặt ngân sách cho các chỉ số của trình phát vì chưa có số liệu. Milestone trình
phát web phải đặt chúng.

## Mốc đầu tiên

Máy ảo Intel Xeon 2.10 GHz, 4 nhân, Rust 1.100.1. Chỉ dùng để so bậc độ lớn, đừng so
trực tiếp với máy khác.

| Benchmark | 20 cảnh | 1000 cảnh |
| --- | --- | --- |
| `parse` | 56 µs | 2,6 ms |
| `state_at` | 44 ns | 61 ns |

Một khung hình ở 60 Hz có 16,7 ms, nên `state_at` không cần cache hay tối ưu thêm.
Nút thắt nếu có sẽ ở giải mã ảnh và vẽ.

## Đánh đổi đang chấp nhận

`Package` giữ cả gói trong bộ nhớ, tối đa 512 MiB. Đơn giản và đủ cho truyện ngắn;
truyện mẫu chỉ 162 kB. Chuyển sang đọc từng file khi số đo trên điện thoại cho thấy
cần.
