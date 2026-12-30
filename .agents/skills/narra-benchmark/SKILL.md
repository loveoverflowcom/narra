---
name: narra-benchmark
description: Đo và so sánh hiệu năng Narra, gồm thời gian parse, state_at, tua và kích thước gói. Dùng khi được yêu cầu tối ưu, khi một thay đổi có thể làm chậm narra-core hoặc narra-pack, hoặc khi cần cập nhật mốc trong docs/performance.md.
---

# Đo hiệu năng

## Đọc trước

- `docs/performance.md`: chỉ số, mốc và đánh đổi hiện tại.
- `crates/narra-core/benches/story.rs`.

## Quy trình

1. Viết ra câu hỏi cần trả lời và mức chênh lệch đủ để đổi quyết định.
2. Chưa có benchmark cho câu hỏi đó thì thêm, với dữ liệu giống truyện thật.
3. Đo bản gốc trước khi sửa. Không chạy việc nặng khác cùng lúc:

   ```bash
   cargo bench -p narra-core --bench story -- --save-baseline before
   ```

4. Sửa code, rồi so trên cùng máy:

   ```bash
   cargo bench -p narra-core --bench story -- --baseline before
   ```

5. Chênh lệch nhỏ thì chạy lại cả hai để biết mức nhiễu.
6. Kích thước gói thì so số byte mà `narra pack examples/mua-01` in ra.
7. Không nhanh hơn rõ rệt thì bỏ thay đổi.

## Kết quả

Bảng trước và sau, kèm CPU, phiên bản Rust và kết luận: giữ hay bỏ.

## Checklist

- [ ] Hai lần đo cùng máy, cùng dữ liệu, cùng profile.
- [ ] Có nêu khoảng dao động, không chỉ một con số.
- [ ] Conformance test vẫn đạt.
- [ ] Chỉ cập nhật mốc trong `docs/performance.md` khi giữ thay đổi.
