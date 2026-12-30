# Đóng góp

> Repo chưa có giấy phép ([Q1](docs/decisions/README.md#câu-hỏi-còn-mở)), nên quyền sử
> dụng và đóng góp code chưa rõ ràng. Hãy bắt đầu bằng issue.

## Bắt đầu

Cần Rust stable mới nhất và Python 3. Các lệnh kiểm tra, luật chung và quy ước code nằm
trong [`AGENTS.md`](AGENTS.md), áp dụng cho cả người lẫn agent.

## Gửi thay đổi

1. Thay đổi định dạng thì mở issue trước, kèm một đoạn truyện cần tới nó.
2. Tách nhánh từ `develop`. Mỗi pull request làm một việc.
3. Thay đổi hành vi đi kèm spec, schema, fixture và code trong cùng pull request.
4. Pull request nêu vấn đề, cách giải quyết và phần nào chưa kiểm tra được.

## Báo lỗi

Kèm file `.narra` hoặc `story.json` nhỏ nhất gây ra lỗi, lệnh đã chạy và kết quả. Lỗi bảo
mật thì báo riêng cho người quản lý repo, đừng mở issue công khai.
