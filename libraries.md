# Thư viện và định dạng bản vẽ

Ưu tiên thử đường đi ngắn nhất từ DWG tới màn hình. Bật thêm tính năng khi có ca thử cho chức năng đó. Xem [bảng phiên bản đã kiểm tra](licensing.md) để khóa nguồn trước khi dựng workspace.

## Năm thành phần chính

| Thành phần | Công việc | Giới hạn cần thử |
|---|---|---|
| acadrust | Đọc và ghi DWG nhị phân, DXF ASCII và nhị phân. Tùy chọn render biên dịch nét, vùng tô và chữ | So sánh dữ liệu sau khi lưu và mở lại, đặc biệt block động, đối tượng tùy biến, proxy và tham chiếu ngoài |
| OpenCADDocument | Bao CadDocument, chuyển đổi định dạng, lưu báo cáo mất dữ liệu | Đo chi phí chuyển đổi. Chỉ bật mline-pilot khi cần luồng IFCCAD |
| ocs_geom | Đường cong 2D trong mặt phẳng, giao điểm, offset và ánh xạ giữa các hệ tọa độ | Thử đường tiếp xúc, đoạn rất ngắn, cung đi qua góc 0 và điểm ở xa gốc |
| Solidcore | NURBS, B-rep, dựng khối và chia tam giác để vẽ | Đo thời gian Boolean và kiểm tra tính kín của khối. Mesh hiển thị không thay thế mặt giải tích |
| ocs_tin | Mặt tam giác, lưới cao độ, đường đồng mức, giao mặt và khối lượng | Kiểm tra điểm trùng, vùng khuyết, tam giác suy biến, quy ước dấu đào đắp |

[OpenCADDocument](https://github.com/HakanSeven12/opencaddocument/blob/6e9a20acf654bce56029248d964a68908b873cac/src/lib.rs) bọc trực tiếp CadDocument. Có thể chuyển quyền sở hữu khi đổi lớp xử lý. ocs_geom đã phụ thuộc Solidcore qua tên nlib nên chỉ tắt giao diện 3D chưa chắc loại được mã hình học 3D khỏi cây Cargo.

### Các tính năng acadrust

| Feature | Khi cần |
|---|---|
| parallel | Mặc định trên desktop, dùng Rayon đọc ghi song song |
| serde | Tuần tự hóa dữ liệu khi tính năng phía trên cần |
| render | Biên dịch cảnh trên CPU để lấy nét, vùng tô, glyph |
| gpu | Kéo theo render, wgpu và pollster để vẽ |
| import, export | Nhập thêm định dạng hoặc xuất GLB. Đánh giá dependency riêng trước khi bật |

### Phân công trong Solidcore

solidcore giữ hình học. solidcore-record biểu diễn B-rep và bản ghi trao đổi. solidcore-convert chuyển đổi giữa các mô hình. solidcore-ops điều phối dựng khối, gồm extrude, revolve, sweep, loft và Boolean. solidcore-tess tạo mesh hiển thị. solidcore-step phục vụ trao đổi STEP. Nếu cần bộ ghi STEP riêng của OpenCADStudio, kiểm tra lại bản vá và thông báo trong [step-export](https://github.com/HakanSeven12/OpenCADStudio/tree/e147cde5a4b18ff3cc1b4887cfc48dc282d4837a/crates/step-export).

## Định dạng và cách kiểm tra

- **DWG và DXF** là đích chỉnh sửa đầu tiên. OpenCADStudio công bố phiên bản lưu từ R14 đến 2018. PromptCAD chỉ nên công bố từng phiên bản đã vượt qua kiểm tra đọc, sửa, lưu, mở lại và so sánh bằng phần mềm độc lập.
- **DWF và DWFx** dùng cho phát hành và tham chiếu. OpenCADStudio đọc DWF 6 dạng W2D, DWFx dạng trang XPS và xuất DWF 6. Mã đọc nằm trong ocs_model, mã xuất trong ocs_commands, đều thuộc GPL. Cần triển khai độc lập hoặc chọn thư viện phù hợp. Không hứa chỉnh sửa DWF như DWG.
- **IFCCAD** dùng bộ chuyển đổi ifccad cho IFCX. Kiểm thử riêng trước khi công bố khả năng làm việc với IFC BIM. **STEP** cần kiểm tra đơn vị, mặt và khối sau khi trao đổi.
- **PDF, ảnh và font** cần kiểm tra độ chính xác khi in, quyền nhúng font, đường dẫn tương đối và hành vi khi thiếu tài nguyên.

## Thư viện bổ sung đã sàng lọc sơ bộ

| Nhóm | Lựa chọn | Giấy phép khai báo chủ yếu |
|---|---|---|
| Giao diện và cửa sổ | Iced, iced_aw, winit | MIT hoặc Apache-2.0 |
| GPU, đường nét và raster | wgpu, lyon_tessellation, tiny-skia | MIT hoặc Apache-2.0, riêng tiny-skia là BSD-3-Clause |
| Font và văn bản | cosmic-text, fontdb, ttf-parser, skrifa | MIT hoặc Apache-2.0 |
| Toán và truy vấn hình học | glam, nalgebra, kurbo, parry2d-f64, parry3d-f64 | MIT hoặc Apache-2.0 tùy gói |
| Đa giác, tam giác và chỉ mục | cavalier_contours, i_overlay, spade, rstar | MIT hoặc Apache-2.0 |
| Trắc địa | proj4rs, proj4rs-geodesic, crs-definitions | MIT hoặc Apache-2.0, dữ liệu crs-definitions là CC0 |
| PDF, ảnh, văn phòng | hayro, printpdf, lopdf, image, tiff, resvg, calamine | MIT hoặc Apache-2.0 tùy gói |
| Đồ thị thao tác | OpenCADGraph | MPL-2.0 |

Đây là danh sách ứng viên. Cây 287 gói chỉ bao phủ cấu hình của năm thư viện chính. Khi chọn UI, đối chiếu từng bản fork và tính năng Cargo. Kiểm tra kỹ phiên bản wgpu trước khi trao đổi texture hoặc dùng chung thiết bị.

## Phần cần tách khỏi ứng dụng đóng

Tránh sao chép ocs_base, ocs_model, ocs_io, ocs_render, ocs_commands, ocs_ui, ocs_session, ocs_solid, ocs_save, ocs_survey, ocs_ifc, ocs_expr, ocs_plugin_api và ocs_mcp từ OpenCADStudio vì các module này khai báo GPL. Giấy phép wgpu không bao phủ mã renderer do OpenCADStudio viết.

ocs_constraints dùng LGPL-2.1-or-later. bim-drawing và bim-drawing-ifc dùng LGPL-3.0-or-later. Phiên bản đầu bỏ qua các gói này. Nếu đưa vào sau, đánh giá riêng cơ chế thay thế, liên kết lại và cung cấp nguồn theo giấy phép tương ứng.
