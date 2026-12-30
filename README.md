# Narra

**Định dạng mở cho truyện ngắn theo từng cảnh: xem như phim, đọc như sách.**

> *Narra is an open, text-first format for short scene-based stories. One `.narra` file holds real text, still images, music and a timeline, and can be watched, read or studied. The reference implementation is planned in Rust, with players for web and mobile.*

> [!NOTE]
> Dự án đang ở giai đoạn thiết kế, chưa có code. Mọi thứ dưới đây là bản phác thảo cho 0.1 và có thể thay đổi.

## Vì sao cần Narra?

Khi một truyện ngắn được xuất thành video, chữ bị nung vào hình: không tìm kiếm, không dịch, không chọn được. Các định dạng sách như EPUB giữ được chữ, nhưng không có timeline kiểu phim.

Narra giữ chữ là chữ. Hình, nhạc và hiệu ứng đi kèm theo thời gian, và một file dùng được theo ba cách:

| Chế độ | Cách trải nghiệm |
| --- | --- |
| `watch` | Tự chạy theo nhạc và timeline |
| `read` | Cuộn để đọc, không phụ thuộc thời gian |
| `study` | Chạm để đi tiếp, có câu hỏi và ẩn bớt chữ |

## Bên trong một file `.narra`

File `.narra` là một gói ZIP, xây trên cấu trúc `manifest.json` của Readium Web Publication. Narra bổ sung `story.json` để mô tả timeline.

```text
mua-01.narra
├── mimetype            application/vnd.narra+zip (file đầu tiên, không nén)
├── manifest.json       tên, tác giả, danh sách tài nguyên
├── story.json          cảnh, thời lượng, chuyển động, hiệu ứng
├── text/vi.html        toàn bộ phần chữ
├── img/01.webp
├── audio/music.m4a
└── fonts/serif.woff2
```

Ví dụ `story.json` với một cảnh:

```json
{
  "version": "0.1",
  "id": "mua-01",
  "canvas": { "w": 1080, "h": 1920 },
  "durationMs": 3000,
  "scenes": [
    {
      "id": "s1",
      "startMs": 0,
      "endMs": 3000,
      "image": "img/01.webp",
      "motion": { "type": "zoom", "from": 1, "to": 1.06 },
      "fx": [{ "type": "grain", "amount": 0.3 }],
      "text": { "ref": "text/vi.html#s1", "in": "blur" },
      "transition": { "type": "dissolve", "ms": 600 }
    }
  ],
  "audio": [{ "src": "audio/music.m4a", "startMs": 0, "gainDb": -12 }]
}
```

**Codec**

| Mức | Ảnh | Âm thanh |
| --- | --- | --- |
| Cơ bản, trình phát bắt buộc hỗ trợ | WebP | AAC |
| Nhẹ, tùy chọn | AVIF | Opus |

Ảnh, nhạc và font đã nén sẵn nên được lưu nguyên trong ZIP. Chỉ JSON và HTML được nén thêm.

## Nguyên tắc thiết kế

1. **Chữ luôn đọc được**, kể cả khi ảnh, nhạc hoặc hiệu ứng bị lỗi.
2. **Khung hình là hàm của thời gian.** `state_at(t)` luôn trả về cùng kết quả với cùng `t`, nên tua chính xác và xuất video được từ cùng logic.
3. **Mỗi cảnh độc lập**, có `id` riêng và không phụ thuộc cảnh khác. Nhờ vậy sau này có thể phát từng phần.
4. **Hiệu ứng mô tả ý nghĩa, không chứa shader.** Mỗi nền tảng tự vẽ; gặp hiệu ứng lạ thì bỏ qua.
5. **Lõi thuần logic.** `narra-core` không đụng tới file, mạng, đồng hồ hay codec.
6. **Chung một bộ kiểm thử.** Mọi trình phát phải cho kết quả khớp với các file mẫu.

## Cấu trúc repo dự kiến

```text
narra/
├── spec/               đặc tả định dạng
├── schema/             JSON Schema
├── fixtures/           file mẫu đúng, file mẫu lỗi, kết quả mong đợi
├── crates/
│   ├── narra-core      kiểu dữ liệu, kiểm tra, state_at(t)
│   ├── narra-pack      đọc và ghi gói .narra
│   ├── narra-cli       lệnh pack, validate, inspect
│   ├── narra-wasm      cầu nối web (wasm-bindgen)
│   └── narra-ffi       cầu nối iOS và Android (UniFFI)
└── players/
    └── web/            trình phát tham chiếu, TypeScript + HTML/CSS
```

## Lộ trình

- [ ] Đặc tả 0.1, JSON Schema, `narra-core` và file mẫu
- [ ] `narra-pack` và `narra-cli`: một lệnh tạo ra file `.narra`
- [ ] `narra-wasm` và trình phát web trên Chrome, Safari, Firefox
- [ ] App mẫu iOS và Android dùng WebView, mở được file khi không có mạng
- [ ] `narra-ffi` và trình phát native, nếu WebView không đủ mượt

Chưa làm trong 0.1: phát trực tiếp, DRM, trình soạn thảo và bộ vẽ GPU riêng.

## Giấy phép

Dự kiến: code theo MIT hoặc Apache-2.0 (tùy người dùng chọn), đặc tả theo CC BY 4.0. File giấy phép chưa được thêm vào repo.
