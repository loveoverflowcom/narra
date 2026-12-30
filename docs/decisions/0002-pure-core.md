# 0002. Core thuần logic, `state_at(t)` tất định

**Trạng thái:** Accepted

## Bối cảnh

Web, iOS, Android và công cụ xuất video phải cho cùng một khung hình ở cùng một thời
điểm.

## Quyết định

`narra-core` là hàm thuần từ `story.json` và thời gian sang trạng thái, không giữ gì
giữa hai lần gọi. Thời gian là số nguyên mili giây. Phép tính chỉ gồm cộng, trừ, nhân,
chia trên số thực 64 bit, vốn cho cùng kết quả trên mọi nền tảng.

Crate là `no_std` để compiler giữ các ranh giới này.

## Phương án khác

- **Mỗi nền tảng tự tính:** sẽ lệch nhau, và chỉ phát hiện được bằng mắt.
- **Core cập nhật theo từng khung hình:** kết quả phụ thuộc đường đi, tua sẽ khác phát.
- **Thời gian là số thực:** so sánh ở biên cảnh dễ sai.

## Hệ quả

- Easing dùng `sin` hay `pow` không thêm được trực tiếp. Dùng đa thức.
- Trình phát phải tự lo đồng hồ và đồng bộ âm thanh.
