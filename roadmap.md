# Lộ trình xây dựng PromptCAD độc lập

## 1. Trình xem DWG và DXF

Bắt đầu bằng chương trình đọc tệp không giao diện để tách thời gian giải mã khỏi thời gian vẽ. Khóa phiên bản thư viện, lưu Cargo.lock và kiểm tra [giấy phép](licensing.md). Dùng mẫu 100.000 LINE làm mốc so sánh ban đầu.

- Dựng cửa sổ, chọn adapter và ghi log backend. Mở tệp trên worker, cho phép hủy và giữ giao diện phản hồi.
- Hiển thị nét, cung, chữ, hatch và block. Thêm zoom theo con trỏ, pan, zoom extents, bật tắt layer và chọn bằng cửa sổ.
- Hiển thị cảnh báo với font, Xref hoặc đối tượng chưa hỗ trợ. Đảm bảo đóng tệp giải phóng tài nguyên có thể thu hồi.

**Điều kiện chuyển bước.** Mở được bản vẽ trên máy không cài AutoCAD. So ảnh với tệp tham chiếu, kiểm tra tọa độ chọn và ghi [số đo](performance.md) trên GPU thật. Ghi riêng lỗi tương thích và vấn đề hiệu năng.

## 2. Trình biên tập 2D

Triển khai giao dịch và undo trước khi thêm nhiều lệnh. Thử LINE, POLYLINE, CIRCLE, ARC, MOVE và ERASE. Sau đó thêm OFFSET, TRIM, EXTEND, FILLET, CHAMFER, layer, block và dimension. Dùng một luồng thực thi cho bàn phím, chuột và yêu cầu từ API.

| Ca thử | Kết quả cần kiểm tra |
|---|---|
| Bắt đầu vẽ rồi nhấn Escape | Không phát sinh entity hoặc lịch sử thừa |
| Di chuyển một block rồi undo và redo | Vị trí, vùng chọn và hộp bao đúng sau từng bước |
| Chỉnh sửa gần tọa độ lớn | Không mất điểm bắt khi phóng sâu hoặc qua biên ô |
| Lưu tệp chứa proxy chưa hỗ trợ | Cảnh báo rõ phần có nguy cơ mất, giữ bản gốc |
| Hết dung lượng hoặc lỗi khi ghi | Tài liệu vẫn mở, có thể lưu sang nơi khác |
| Mở lại bằng trình đọc độc lập | So sánh đơn vị, layer, hình học, block, text và liên kết handle |

**Điều kiện chuyển bước.** Có ma trận đọc và ghi riêng theo định dạng, phiên bản và loại đối tượng. Mỗi lỗi làm sai hình học hoặc mất dữ liệu cần một mẫu hồi quy. Chỉ công bố hỗ trợ cho những trường hợp đã xác minh.

## 3. Tính năng chuyên ngành

- **Địa hình.** Dùng ocs_tin để dựng bề mặt, mặt cắt và tính khối lượng. Thử hai mặt phẳng song song cách nhau 1 m trên vùng 10 × 10 m. Trị tuyệt đối của thể tích phải là 100 m³. Đảo thứ tự mặt để kiểm tra quy ước dấu.
- **Khối 3D.** Thử extrude, revolve, sweep, loft và Boolean trên Solidcore. Kiểm tra thể tích, số mặt, cạnh hở và sai số sau khi xuất nhập STEP. Dùng độ chi tiết mesh khác nhau để bảo đảm phép đo dựa trên hình học gốc.
- **Tự động hóa.** Bắt đầu với lệnh có tham số xác định. Cho người vẽ xem trước thay đổi, hủy hoặc hoàn tác cả nhóm. Kiểm tra tình huống API ngắt giữa chừng và tài liệu đã đổi phiên bản.
- **Mở rộng.** Thiết kế API plugin sau khi mô hình giao dịch ổn định. Rà soát riêng giấy phép các thư viện BIM, bộ giải ràng buộc và tài sản đi kèm.

Trước mỗi lần phát hành, lưu báo cáo tương thích, số đo trên máy tham chiếu, danh mục thành phần, thông báo bản quyền và đường dẫn mã nguồn MPL tương ứng.
