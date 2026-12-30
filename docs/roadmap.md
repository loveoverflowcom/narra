# Lộ trình

Mỗi milestone xong khi đạt tiêu chí của nó, không theo ngày.

## M1. Nền tảng (hiện tại)

Bản nháp đặc tả 0.1, schema, fixture, `narra-core`, `narra-pack`, `narra-cli` và một
truyện mẫu.

**Xong khi:** các ADR đang ở trạng thái Proposed được chốt.

## M2. Trình phát web

`narra-wasm` và `players/web` bằng TypeScript cùng HTML/CSS, có Watch và Read.

**Xong khi:**
- Truyện mẫu chạy trên Chrome, Safari và Firefox.
- Trạng thái lấy qua WASM khớp fixture.
- Read dùng được bằng bàn phím và trình đọc màn hình, Watch theo
  `prefers-reduced-motion`.
- Có số đo khởi động và tua, từ đó đặt ngân sách trong
  [`performance.md`](performance.md).

Cần chốt trước: [Q2 và Q3](decisions/README.md#câu-hỏi-còn-mở).

## M3. Phát hành 0.1

Bỏ nhãn Draft, sau khi trình phát web đã chứng minh đặc tả dùng được.

**Xong khi:** có giấy phép, changelog, bản dựng CLI, và không còn câu hỏi mở nào chặn
0.1.

## Sau 0.1

Thứ tự tùy nhu cầu thật:

- App mẫu iOS và Android dùng WebView, mở file khi không có mạng.
- Study có câu hỏi và ẩn bớt chữ.
- `narra-ffi` và trình phát native, nếu WebView không đủ mượt.
- Streaming từng phần, rồi live.

## Skill để dành

Chỉ tạo khi có việc thật để làm:

| Skill | Tạo khi |
| --- | --- |
| `narra-build-player` | Bắt đầu M2 |
| `narra-release` | Bắt đầu M3 |
