# Thiết kế hành vi phát

Đọc khi thay đổi chạm tới thời gian, hiệu ứng hoặc trạng thái. Định nghĩa chính thức
nằm ở mục 5 và 6 của đặc tả; đây là những chỗ dễ sai khi mở rộng nó.

## Câu hỏi phải trả lời được

- Khoảng thời gian có nửa mở `[start, end)` không? Ở đúng `start`, ở `end - 1`, ở `end`
  và ở cuối truyện thì trạng thái là gì?
- Nhảy thẳng tới `t` có cho cùng kết quả với phát từ đầu tới `t` không?
- Hiệu ứng dài hơn cảnh thì sao? Hai hiệu ứng cùng chạy thì cái nào trước?
- Trong transition, cảnh trước ở trạng thái nào? Nếu chưa tải được cảnh trước thì sao?
- Công thức có trả đúng giá trị đầu và cuối, không lệch vì làm tròn không?

## Ràng buộc

- Công thức chỉ dùng cộng, trừ, nhân, chia. `sin`, `pow`, `exp` cho kết quả khác nhau
  giữa các nền tảng.
- Ngẫu nhiên như hạt grain do trình phát lo. Nếu nó phải lặp lại được thì cần `seed`
  trong định dạng.
- Core không biết độ dài thật của âm thanh, kích thước thật của ảnh, hay chữ dài mấy dòng.
- Trạng thái mô tả *có gì*, không mô tả *vẽ thế nào*.

## Thời điểm lấy mẫu cho fixture

`0`; giữa hiệu ứng; mili giây cuối của hiệu ứng và ngay sau đó; mili giây cuối của cảnh
và ngay đầu cảnh sau; `durationMs`; một giá trị lớn hơn `durationMs`.
