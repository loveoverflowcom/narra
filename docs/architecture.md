# Kiến trúc

Đặc tả ở [`spec/narra-0.1.md`](../spec/narra-0.1.md) là gốc. Mọi thành phần khác
hoặc triển khai nó, hoặc kiểm tra việc triển khai nó.

## Các lớp

```text
           spec + schema + fixtures        hợp đồng, không phụ thuộc ngôn ngữ
                      │
                 narra-core                story.json → Story → state_at(t)
                      │
                 narra-pack                gói, manifest, text document
              ┌───────┼────────┐
        narra-cli  narra-wasm  narra-ffi   cầu nối ra bên ngoài
                      │        │
                 player web   player iOS, Android
```

Đã có: `narra-core`, `narra-pack`, `narra-cli`. Phần còn lại nằm trong
[lộ trình](roadmap.md) và chỉ được tạo khi bắt đầu làm.

| Thành phần | Trách nhiệm | Không được |
| --- | --- | --- |
| `narra-core` | Phân tích và kiểm tra `story.json`, tính `state_at(t)` | Dùng `std`; biết tới ZIP, HTML hay manifest |
| `narra-pack` | Đọc, ghi và kiểm tra cả gói, làm việc trên byte | Mở file theo đường dẫn, dùng mạng, giải mã ảnh hay âm thanh |
| `narra-cli` | File, tham số dòng lệnh, in kết quả | Chứa luật của định dạng |
| Trình phát | Đồng hồ, vẽ, phát âm thanh, nhận thao tác | Tự tính lại trạng thái; chèn text document chưa qua kiểm tra |

Dependency chỉ đi từ dưới lên trong sơ đồ: cầu nối → pack → core.

## Ranh giới được bảo vệ thế nào

- `narra-core` là `no_std`, nên compiler chặn filesystem, mạng và đồng hồ. Nó cũng
  chặn các hàm như `sin`, vốn cho kết quả khác nhau giữa các nền tảng.
- `Story` chỉ tạo được qua `Story::parse`. Có `Story` nghĩa là dữ liệu đã hợp lệ,
  nên `state_at` không có trường hợp lỗi.
- CI build `narra-core` và `narra-pack` cho WebAssembly.

## Một khung hình

```text
file .narra ─ Package::read_from ─▶ Package ─ check ─▶ Story + diagnostics
                                                         │
đồng hồ của trình phát ──────── t ───────────▶ state_at(t) ─▶ State ─▶ vẽ
```

Tua, phát và xuất video đi cùng một đường. Core không giữ trạng thái giữa hai lần
gọi.

## Chừa chỗ cho tương lai

Chưa có code cho các phần này, chỉ có những lựa chọn giữ cho chúng khả thi:

- **Streaming.** ZIP chỉ là vỏ chứa. Cùng các file đó đặt trên HTTP với cùng đường
  dẫn vẫn là một gói hợp lệ. Mỗi cảnh có thời gian tuyệt đối và chỉ cần cảnh ngay
  trước nó cho transition, nên tải từng phần được.
- **Live.** Cần thêm cách nối cảnh khi chưa biết `durationMs`. Đây là câu hỏi mở,
  xem [Q7](decisions/README.md#câu-hỏi-còn-mở).
- **WASM và FFI.** `State` serialize được sang JSON. Có thể thay bằng binding có
  kiểu khi số đo cho thấy JSON là nút thắt.

## Khác với định hướng ban đầu

| Định hướng | Hiện tại | Lý do |
| --- | --- | --- |
| `benchmarks/` | `crates/narra-core/benches/` | Cargo tự nhận, chưa có benchmark nào vượt phạm vi một crate |
| `docs/architecture/`, `docs/roadmap/` | Một file cho mỗi chủ đề | Mỗi thư mục sẽ chỉ có một file |
| `narra-wasm`, `narra-ffi`, `players/` | Chưa tạo | Tránh module rỗng |
