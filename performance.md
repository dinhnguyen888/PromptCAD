# Đo hiệu năng đọc DWG

Trên mẫu 100.000 LINE, 12 luồng cho thời gian đọc ngắn nhất. Với ứng dụng tương tác, nên thử 4 luồng trước vì mức này dùng ít thời gian CPU hơn và RAM đỉnh thấp hơn. Cần đo độ trễ giao diện khi tải để xác nhận lựa chọn.

## Máy và dữ liệu thử

- Intel Core i5-10400, 6 nhân, 12 luồng. WSL2 Linux x64 thấy khoảng 7,7 GiB RAM.
- Máy có NVIDIA GeForce GTX 1650 4 GB. Phép đo này chỉ đọc DWG bằng CPU. Chưa đo GPU, VRAM hoặc tốc độ Windows native.
- acadrust 0.6.9, feature mặc định, Rust release với opt-level 2 và codegen-units 64. Xem [commit đã dùng](licensing.md).
- Mẫu lớn dùng DWG AC1027, lưới 500 cột và 200 hàng. Mỗi đoạn đi từ (x, y, 0) đến (x + 0,7, y + 0,5, 0). Mẫu nhỏ là tests/r2004_short_header_trailer.dwg trong acadrust, trả về hai entity.

## Số đo trên 100.000 LINE

| Worker Rayon | Đọc (ms) | RSS đỉnh (MiB) | CPU bình quân mỗi lượt (ms) |
|---:|---:|---:|---:|
| 1 | 176,8 | 109,0 | 197 |
| 2 | 148,5 | 108,9 | 228 |
| 4 | 119,7 | 108,8 | 242 |
| 6 | 115,4 | 108,8 | 278 |
| 12 | 97,6 | 124,0 | 382 |

Từ 4 lên 6 luồng giảm khoảng 4,3 ms. Từ 4 lên 12 giảm khoảng 22,1 ms nhưng thêm 15,2 MiB RSS đỉnh và khoảng 140 ms CPU cộng dồn mỗi lượt. Với mẫu hai đối tượng, trung vị của 1 luồng là 0,976 ms và 12 luồng là 2,715 ms. Chi phí điều phối đáng kể trên tệp nhỏ.

## Cách tái lập và tính kết quả

1. Dùng cùng phiên bản acadrust, tạo CadDocument với DxfVersion::AC1027, thêm 100.000 EntityType::Line theo công thức trên, ghi bằng DwgWriter::write_to_file. Tạo tệp một lần ngoài thời gian đọc.
2. Chạy ba vòng theo thứ tự 1, 2, 4, 6, 12. Mỗi mức khởi động tiến trình riêng với RAYON_NUM_THREADS tương ứng. Dùng GNU time với định dạng %M %U %S %e.
3. Trong mỗi tiến trình, lặp sáu lượt. Bắt đầu đồng hồ ngay trước DwgReader::from_file, dừng ngay khi read trả về. Đếm entity sau khi dừng đồng hồ. Hủy tài liệu trước lượt tiếp theo.
4. Lấy trung vị năm lượt sau lượt đầu cho mỗi tiến trình. Cột đọc là trung vị của ba trung vị. RSS là giá trị lớn nhất của ba tiến trình chia 1.024 để đổi KiB sang MiB. CPU là trung vị của tổng user và system từng tiến trình chia sáu. Số này bao gồm khởi động, đếm và giải phóng dữ liệu.
5. Đối chiếu [30 dòng dữ liệu gốc](benchmark-data.md). CPU có thể dài hơn thời gian thực vì nhiều luồng chạy đồng thời. Không dùng số này để suy ra phần trăm CPU của ứng dụng khi nghỉ.

Phép thử sử dụng bộ nhớ đệm hệ điều hành, không xóa cache giữa các lượt. Chính acadrust tạo tệp lớn nên chưa kiểm tra khả năng tương thích giữa các nhà cung cấp. Tệp thực có chữ, hatch, ảnh và block có thể cho kết quả khác đáng kể.

## Mục tiêu thử nghiệm cho ứng dụng

| Kịch bản | Mục tiêu ban đầu | Cách kiểm tra đề xuất |
|---|---:|---|
| Khởi động | Dưới 1 giây | Từ lúc tạo tiến trình tới lúc nhận thao tác đầu tiên. Tách lần mở nguội và mở lại |
| Tài liệu trắng | Dưới 100 MB RAM | Ghi bộ nhớ tiến trình sau khi giao diện ổn định, báo VRAM riêng |
| Để yên | Dưới 1% CPU | Trung bình 60 giây sau khi hết tác vụ nền, ghi quy ước tính CPU |
| Đọc 100.000 LINE | Dưới 200 ms | Dùng lại quy trình trên. Báo thời gian tới khung hình đầu riêng |
| Pan và zoom 100.000 đối tượng đơn giản | 120 FPS | Ngân sách 8,33 ms mỗi khung |
| Pan và zoom 1 triệu đối tượng đơn giản | 60 FPS | Ngân sách 16,67 ms mỗi khung |
| Bắt điểm | Dưới 10 ms | Từ sự kiện chuột đến kết quả hình học, báo phân vị 95 |

Các mục tiêu giao diện chưa có số đo. Khi đo đồ họa, dùng cùng độ phân giải, DPI, quỹ đạo camera và số đối tượng nhìn thấy. Ghi phiên bản driver, backend, VSync, tần số màn hình, MSAA và chế độ điện. Báo thời gian khung hình ở phân vị 50, 95 và 99 cùng số byte upload, draw call, RAM và VRAM đỉnh. Nếu màn hình giới hạn dưới 120 Hz, tách thời gian GPU khỏi tốc độ trình chiếu.

Bổ sung các bộ thử nhiều block giống nhau, hatch đặc, chữ tiếng Việt, Xref thiếu tài nguyên, tọa độ lớn, bề mặt TIN và khối 3D. Lặp thao tác mở, sửa, hoàn tác và đóng để tìm bộ nhớ còn giữ. Chỉ so kết quả khi ảnh hiển thị và kết quả hình học tương đương.
