# Narra

**Định dạng mở cho truyện ngắn theo từng cảnh: xem như phim, đọc như sách.**

> *Narra is an open, text-first format for short scene-based stories. One `.narra` file holds real text, still images, music and a timeline, and can be watched, read or studied. The reference implementation is in Rust; players for web and mobile are planned.*

> [!NOTE]
> Đặc tả 0.1 đang là bản nháp và có thể thay đổi. Đã có công cụ dòng lệnh để đóng gói và kiểm tra file, chưa có trình phát.

## Vì sao cần Narra?

Khi một truyện ngắn được xuất thành video, chữ bị nung vào hình: không tìm kiếm, không dịch, không chọn được. Các định dạng sách như EPUB giữ được chữ, nhưng không có timeline kiểu phim.

Narra giữ chữ là chữ. Hình, nhạc và hiệu ứng đi kèm theo thời gian, và một file dùng được theo ba cách:

| Chế độ | Cách trải nghiệm |
| --- | --- |
| `watch` | Tự chạy theo nhạc và timeline |
| `read` | Cuộn để đọc, không phụ thuộc thời gian |
| `study` | Chạm để đi tiếp, có câu hỏi và ẩn bớt chữ |

## Dùng thử

Cần [Rust](https://rustup.rs) bản stable mới nhất.

```bash
cargo run -p narra-cli -- pack examples/mua-01
```

```bash
cargo run -p narra-cli -- inspect mua-01.narra
```

Lệnh đầu kiểm tra [truyện mẫu](examples/README.md) và tạo `mua-01.narra`. Lệnh sau in nội dung của file; thêm `--at 4300` để xem trạng thái ở giây 4,3.

## Bên trong một file `.narra`

File `.narra` là một gói ZIP, xây trên cấu trúc `manifest.json` của Readium Web Publication. Narra bổ sung `story.json` để mô tả timeline.

```text
mua-01.narra
├── mimetype            application/vnd.narra+zip (file đầu tiên, không nén)
├── manifest.json       tên, tác giả, danh sách tài nguyên
├── story.json          cảnh, thời lượng, chuyển động, hiệu ứng
├── text/vi.html        toàn bộ phần chữ, mỗi ngôn ngữ một file
├── img/01.webp
└── audio/music.m4a
```

Ví dụ `story.json` với một cảnh:

```json
{
  "version": "0.1",
  "canvas": { "w": 1080, "h": 1920 },
  "durationMs": 3000,
  "scenes": [
    {
      "id": "s1",
      "startMs": 0,
      "endMs": 3000,
      "image": { "src": "img/01.webp", "altRef": "s1-image" },
      "motion": { "type": "zoom", "from": 1, "to": 1.06 },
      "fx": [{ "type": "grain", "amount": 0.3 }],
      "text": { "ref": "s1", "in": { "type": "blur", "durationMs": 800 } },
      "transition": { "type": "dissolve", "durationMs": 600 }
    }
  ],
  "audio": [{ "src": "audio/music.m4a", "startMs": 0, "gainDb": -12 }]
}
```

`story.json` không chứa câu chữ nào: `ref` và `altRef` trỏ tới `id` trong file chữ. Vì vậy dịch truyện chỉ cần thêm một file HTML. Luật đầy đủ nằm trong [đặc tả 0.1](spec/narra-0.1.md).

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

## Cấu trúc repo

```text
narra/
├── spec/               đặc tả định dạng
├── schema/             JSON Schema cho story.json
├── fixtures/           file mẫu đúng, file mẫu lỗi, kết quả mong đợi
├── examples/           truyện mẫu
├── crates/
│   ├── narra-core      kiểu dữ liệu, kiểm tra, state_at(t)
│   ├── narra-pack      đọc, ghi và kiểm tra gói .narra
│   └── narra-cli       lệnh pack, validate, inspect
├── docs/               kiến trúc, quyết định, lộ trình
└── .agents/skills/     quy trình làm việc cho AI agent
```

`narra-wasm`, `narra-ffi` và `players/web` sẽ được thêm khi bắt đầu làm.

## Tài liệu

- [Tầm nhìn](docs/vision.md) và [lộ trình](docs/roadmap.md)
- [Kiến trúc](docs/architecture.md) và [các quyết định, câu hỏi còn mở](docs/decisions/README.md)
- [Kiểm thử](docs/testing.md), [hiệu năng](docs/performance.md), [phiên bản](docs/versioning.md)
- [Đóng góp](CONTRIBUTING.md)

## Giấy phép

Dự kiến: code theo MIT hoặc Apache-2.0 (tùy người dùng chọn), đặc tả theo CC BY 4.0. File giấy phép chưa được thêm vào repo.
