# PromptCAD độc lập trên desktop

[PromptCad hiện tại](https://github.com/dinhnguyen888/PromptCAD/blob/d5ac7b779a3de7e20cff0b5a18b1f15be388398f/README.md) dùng plugin AutoCAD, API và trang quản trị. Bộ tài liệu này đề xuất một ứng dụng desktop có thể tự mở và vẽ DWG khi máy không cài AutoCAD. Nhánh này chỉ chứa tài liệu. Mã nguồn hiện có nằm trên nhánh `master`. Chưa có trình CAD độc lập để cài đặt.

## Đọc theo công việc

| Câu hỏi | Tài liệu |
|---|---|
| Phần nào có thể đưa vào sản phẩm đóng mã nguồn? | [Giấy phép và quy trình phát hành](licensing.md) |
| Một thư viện xuất hiện do đâu? | [Bảng 287 dependency](dependency-matrix.md) |
| Nên chọn thư viện nào cho từng chức năng? | [Thư viện và định dạng](libraries.md) |
| Ai giữ dữ liệu và xử lý lệnh? | [Kiến trúc ứng dụng](architecture.md) |
| Làm sao tránh tải lại bản vẽ khi pan và zoom? | [RAM, CPU và GPU](rendering.md) |
| Đã đo được gì trên máy tham chiếu? | [Phép đo và chỉ tiêu](performance.md) · [30 kết quả gốc](benchmark-data.md) |
| Bắt đầu lập trình từ đâu? | [Lộ trình và điều kiện nghiệm thu](roadmap.md) |

## Quyết định cần kiểm chứng đầu tiên

Dựng trình xem Rust đọc DWG bằng acadrust, giữ một mô hình bản vẽ và hiển thị bằng wgpu. Dùng đúng một tệp thử cho hai hướng render, một hướng dùng renderer có sẵn của acadrust và một hướng chỉ cập nhật vùng thay đổi. So sánh thời gian đến khung hình đầu, độ mượt khi phóng to và bộ nhớ đỉnh trước khi quyết định viết renderer riêng.

Kết quả có sẵn gồm phân tích tĩnh dependency và phép đo đọc DWG bằng CPU. Chưa đo GPU, tốc độ chỉnh sửa hay mức tương thích với bản vẽ sản xuất.
