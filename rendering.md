# Quản lý RAM, CPU và GPU

Mục tiêu là giữ thao tác chuột phản hồi nhanh trên bản vẽ lớn, đồng thời giảm lượng dữ liệu phải sao chép. Khi màn hình đứng yên, ứng dụng chỉ cần vẽ lại nếu nội dung thay đổi.

## Chi phí bộ nhớ

CadDocument giữ hình học chính xác. Chỉ mục chỉ cần ID và hộp bao. Cảnh hiển thị giữ dữ liệu đã chuyển đổi cần cho GPU. Theo dõi riêng RAM của mô hình, chỉ mục, bản ghi undo, vùng tạm khi upload và tài nguyên GPU. Đo cả lúc mở tệp, sau khung hình đầu và sau khi đóng.

[Renderer của acadrust](https://github.com/hakanaktt/acadrust/blob/fda4db097d97e2bd9b8594abe3c977e14f0ff148/src/render/gpu.rs#L24) dùng 96 byte cho mỗi instance nét. Một polyline có thể sinh nhiều instance. Bảng dưới chỉ tính một buffer theo công thức số instance nhân stride rồi chia 1.048.576.

| Instance | Hiện tại 96 byte | Thử nghiệm 32 byte | Thử nghiệm 24 byte |
|---:|---:|---:|---:|
| 100.000 | 9,16 MiB | 3,05 MiB | 2,29 MiB |
| 1.000.000 | 91,55 MiB | 30,52 MiB | 22,89 MiB |
| 5.000.000 | 457,76 MiB | 152,59 MiB | 114,44 MiB |
| 10.000.000 | 915,53 MiB | 305,18 MiB | 228,88 MiB |

Chỉ thử cấu trúc gọn cho LINE đơn giản. Bốn tọa độ f32 chiếm 16 byte, chỉ số kiểu nét và ID u32 chiếm thêm 8 byte. Đo lại căn chỉnh, chi phí tra bảng và độ chính xác. Dành đường vẽ riêng cho cung, hatch, chữ và nét phức tạp. Phần 24 và 32 byte là ước tính, chưa có triển khai đo được.

### Giảm RAM đỉnh

- Chuẩn bị dữ liệu theo lô có giới hạn. Nếu tăng kích thước buffer, tính cả thời gian buffer cũ và mới cùng tồn tại. Giải phóng vùng tạm sau khi GPU dùng xong.
- Dùng mảng riêng cho tọa độ, ID và thuộc tính khi thao tác hàng loạt thực sự hưởng lợi từ SIMD. Đo chi phí tạo bản sao trước khi giữ lâu dài.
- Chia ảnh, PDF, Xref và terrain thành vùng có thể nạp theo nhu cầu. Khi thiếu bộ nhớ, loại tài nguyên hiển thị có thể dựng lại trước. Cần bổ sung hỗ trợ ở bộ đọc nếu định dạng buộc giải mã toàn bộ.
- Đặt giới hạn lịch sử theo byte. Gộp một lần kéo dài thành một giao dịch. Theo dõi phần còn giữ sau khi đóng tài liệu để phát hiện cache tăng vô hạn.

## Cách chia việc giữa CPU và GPU

CPU giữ hình học f64, giải giao điểm, bắt điểm chính xác và kiểm tra ràng buộc. GPU xử lý phép biến đổi hiển thị, tô màu, raster và vẽ lặp. Chỉ chuyển lọc đối tượng sang compute shader sau khi đo thời gian duyệt trên CPU và chi phí truyền kết quả.

| Thao tác | CPU | GPU |
|---|---|---|
| Mở tệp | Giải mã, tạo chỉ mục, chuẩn bị dữ liệu theo lô | Nhận và vẽ từng lô sẵn sàng |
| Pan hoặc zoom | Cập nhật camera, tìm vùng mới và chọn mức chi tiết | Tái sử dụng buffer, cập nhật camera và vẽ |
| Đổi một đối tượng | Tính lại hộp bao và phạm vi bị ảnh hưởng | Cập nhật vùng tương ứng nếu renderer hỗ trợ |
| Rê chuột | Tìm ứng viên qua R-tree rồi kiểm tra f64 | Vẽ lớp đánh dấu và điểm bắt |
| Cửa sổ đứng yên | Chờ sự kiện | Không gửi thêm khung hình khi không có thay đổi |

Với i5-10400, thử một nhóm Rayon chung 4 worker cho tác vụ nền. Thử ít worker hơn cho tệp nhỏ. Đo riêng mức 6 và 12 khi người dùng chỉ đợi mở tệp. Tránh tạo thêm một nhóm luồng cho từng DWG. Đặt quyền ưu tiên cho tác vụ liên quan đến vùng nhìn hiện tại và hủy tác vụ đã lỗi thời.

## Trình tự dựng khung hình

1. Chọn adapter, ghi lại tên GPU, backend, giới hạn thiết bị và trạng thái dùng phần mềm. Trên Windows thử DirectX 12 và Vulkan, trên Linux thử Vulkan. Kiểm tra trường hợp chỉ có GPU tích hợp.
2. Bắt đầu với [render_view](https://github.com/hakanaktt/acadrust/blob/fda4db097d97e2bd9b8594abe3c977e14f0ff148/examples/render_view.rs#L215). Gọi prepare khi cần tải cảnh và render khi vẽ. Tránh dùng render_rgba trong vòng lặp tương tác vì đường này đọc ảnh từ GPU về CPU.
3. Khi pan và zoom, cập nhật camera trước. Kiểm tra riêng chữ vì atlas phụ thuộc góc nhìn và kích thước viewport. Tách cập nhật chữ khỏi buffer nét nếu dựng lại atlas gây giật.
4. Lọc đối tượng ngoài vùng nhìn bằng R-tree cho 2D hoặc BVH cho 3D. Giảm số tam giác theo sai số chiếu ra pixel. Khi bắt điểm hoặc in, truy vấn hình học chính xác.
5. Dùng instancing cho block. Một block 100 đoạn chèn 10.000 lần có thể chia sẻ 100 đoạn và 10.000 phép biến đổi nếu kiểu nét cho phép. Thử cả block lồng, phản chiếu, màu ByBlock và tỷ lệ không đều.
6. Khi sửa đối tượng, đo số byte upload. Renderer hiện tại có thể tải lại cả tập nét trong prepare. Muốn cập nhật từng vùng cần thêm bảng ánh xạ ID tới buffer và xử lý vùng trống sau khi xóa.

### Độ chính xác ở tọa độ lớn

Giữ tọa độ DWG, camera, tính toán trắc địa, khối lượng và bắt điểm ở f64. Trừ gốc cục bộ trong f64 rồi mới chuyển sai khác sang f32 cho GPU. Chọn gốc theo ô để tránh ghi lại toàn cảnh mỗi khi camera di chuyển. Chuyển đổi hệ tọa độ địa lý là bước riêng, cần biết đúng múi chiếu và đơn vị.

Thử cùng một cụm đường ở gần gốc và tại tọa độ VN-2000. Phóng tới mức thấy chi tiết nhỏ nhất, di chuyển qua biên ô, kiểm tra nét nối, tọa độ bắt điểm, khoảng cách và dữ liệu sau lưu. Đổi gốc hiển thị không được làm thay đổi tọa độ tệp.

## Rủi ro tích hợp

OpenCADStudio khóa wgpu 29.0.4. Cấu hình acadrust/gpu đã khảo sát phân giải wgpu 30.0.0. Kiểm tra cargo tree -d trước khi ghép GUI. Chọn các phiên bản chia sẻ được Device, Queue và texture. Đo chi phí nếu phải dùng hai thiết bị. Khi mất thiết bị, giữ tài liệu trên CPU, tạo lại tài nguyên GPU và thử khôi phục khung nhìn.
