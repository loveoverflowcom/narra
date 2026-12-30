# Hướng dẫn cho agent và người đóng góp

Narra là định dạng mở cho truyện theo từng cảnh. Đặc tả là gốc, Rust là
implementation tham chiếu.

## Bản đồ

| Cần gì | Đọc ở đâu |
| --- | --- |
| Luật của định dạng | `spec/narra-0.1.md`, `schema/story-0.1.schema.json` |
| Ranh giới giữa các crate | `docs/architecture.md` |
| Điều đã chốt, đang đề xuất, còn mở | `docs/decisions/README.md` |
| Việc tiếp theo | `docs/roadmap.md` |
| Cách kiểm thử, thêm fixture | `docs/testing.md`, `fixtures/README.md` |
| Phiên bản và tương thích | `docs/versioning.md` |

## Lệnh

Chạy đủ bốn lệnh trước khi coi là xong. CI chạy các lệnh này, build
cho WebAssembly và đóng gói truyện mẫu.

```bash
cargo fmt --all --check
```

```bash
cargo clippy --workspace --all-targets --locked -- -D warnings
```

```bash
cargo test --workspace --locked
```

```bash
python3 scripts/check-docs.py
```

## Luật chung

1. **Đặc tả trước.** Thay đổi hành vi của định dạng đi theo thứ tự spec → schema →
   fixture → code, trong cùng một thay đổi.
2. **Không tự trả lời câu hỏi còn mở.** Nếu việc đang làm chạm vào một câu hỏi trong
   `docs/decisions/README.md`, hãy hỏi chủ dự án.
3. **Giữ ranh giới.** `narra-core` luôn là `no_std`. `narra-pack` không mở file. Luật
   của định dạng không nằm trong `narra-cli`.
4. **File `.narra` là đầu vào không tin cậy.** Không panic, không cấp phát theo kích
   thước mà file tự khai, từ chối những gì không chắc.
5. **Dữ liệu lạ không phải lỗi.** Member và loại hiệu ứng không biết thì bỏ qua kèm
   cảnh báo.
6. **Không làm trước cho tương lai.** Không tạo crate, module, trait hay tùy chọn khi
   chưa có nơi dùng.

## Quy ước Rust

- Dùng Rust stable mới nhất, edition 2024. Không có `unsafe`.
- API công khai có doc comment. Comment khác chỉ giải thích lý do.
- Lỗi trong nội dung truyện là `Diagnostic`, có mã ở Phụ lục A của đặc tả. `Error` dành
  cho việc không đọc được gì.
- Dependency mới cần lý do rõ, tắt default features không dùng, và phải build được cho
  `wasm32-unknown-unknown` nếu nằm trong core hoặc pack.

## Ngôn ngữ

Tài liệu và skill viết bằng tiếng Việt. Đặc tả, code, comment, thông báo của CLI và
commit message viết bằng tiếng Anh.

## Skill

Nằm trong `.agents/skills/`. Việc nhỏ không cần skill, chỉ cần file này.

| Skill | Dùng khi |
| --- | --- |
| `narra-design-spec` | Đổi định dạng, timeline hoặc hành vi phát |
| `narra-design-architecture` | Thêm crate, dependency, đổi ranh giới, viết ADR |
| `narra-test-conformance` | Thêm fixture, tìm chỗ code lệch đặc tả |
| `narra-benchmark` | Đo hoặc tối ưu hiệu năng |
| `narra-review` | Review một thay đổi |
