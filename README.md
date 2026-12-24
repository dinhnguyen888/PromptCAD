# PromptCAD Desktop

Bản thử nghiệm chỉ đọc trên nhánh `system/build_from_scratch`. Ứng dụng chạy cục bộ với Rust, acadrust và wgpu. Không cần AutoCAD hay API. [Plugin AutoCAD và hệ thống quản trị](https://github.com/dinhnguyen888/PromptCAD/tree/master) vẫn ở nhánh `master`.

## Chạy thử

Dùng Rust stable và Cargo. Trên Windows x64 cần MSVC Build Tools cùng Windows SDK để biên dịch. Bản đã kiểm tra dùng Rust 1.100.1.

```sh
cargo test --locked
cargo run --locked -- samples/plate.dxf
cargo run --locked -- --inspect samples/plate.dxf
```

Có thể mở trực tiếp `promptcad.exe` rồi thả tệp DWG hoặc DXF vào cửa sổ. Cửa sổ console ghi thông tin adapter, thời gian đọc và các cảnh báo. Tệp mở lỗi không thay thế bản vẽ đang xem.

| Thao tác | Chức năng |
|---|---|
| Lăn chuột · kéo trái · Home | Zoom tại con trỏ · pan · vừa khung |
| Nhấp trái | Chọn theo điểm, hiện ID |
| Nhấp phải hai góc đối diện | Chọn các đối tượng nằm trọn trong vùng chữ nhật |
| Tab · L | Chuyển layer trên thanh tiêu đề · bật/tắt layer đó |
| Esc · W | Hủy mở hoặc bỏ chọn · đóng bản vẽ |

Esc loại kết quả cũ. Nếu bộ giải mã đang chạy, luồng đọc có thể tiếp tục đến khi giải mã xong. Chuyển layer biên dịch lại cảnh trên luồng giao diện, có thể chậm với tệp lớn. Chọn vùng dùng hộp bao gần đúng cho chữ. Chưa xác minh đầy đủ font, hatch, block, Xref hoặc proxy trên bản vẽ sản xuất. Chưa có chỉnh sửa và lưu.

## Đo hiệu năng

Thay đường dẫn mẫu bằng cùng tệp DWG cho cả hai lệnh. Giữ nguyên kích thước cửa sổ và không thao tác khi đo.

```sh
cargo run --locked -- --reuse samples/plate.dxf
cargo run --locked -- --prepare samples/plate.dxf
```

Mỗi lệnh zoom 30 bước vào và 30 bước ra. Cả hai dùng renderer acadrust. `--reuse` giữ buffer khi đổi camera, `--prepare` gọi lại prepare mỗi khung. Thời gian tính giữa các lần gửi khung hình, bao gồm chờ sự kiện. Đây chưa phải phép đo GPU riêng hay so sánh với renderer cập nhật từng vùng. Mốc đầu tính từ khi ứng dụng nhận đường dẫn sau khởi tạo GPU đến khi gửi khung đầu có bản vẽ.

## Nguồn và giấy phép

Cargo.lock khóa [acadrust tại fda4db0](https://github.com/hakanaktt/acadrust/tree/fda4db097d97e2bd9b8594abe3c977e14f0ff148) vì bản 0.6.9 trên crates.io thiếu tính năng gpu. [src/gpu.rs](src/gpu.rs) phát triển từ ví dụ render_view.rs theo [MPL-2.0](LICENSE-MPL-2.0). Cần rà soát danh mục dependency thực tế trước khi phát hành.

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

## Kết quả thử trên Windows x64

GTX 1650, driver 560.94, Vulkan, bản dev không tối ưu. Mỗi chế độ chạy một lần, 60 bước zoom, cùng mẫu lines.dwg 100.000 LINE (SHA-256 `5B57F3321198795766B7E8E1B0E4D5E59A97E88E2DA6F42118FC49ECAB0B5189`). Cả hai dựng 100.000 nét và không báo bỏ qua đối tượng.

| Chế độ | Đọc | Biên dịch cảnh | Khung đầu | Trung vị khi zoom | P95 |
|---|---:|---:|---:|---:|---:|
| reuse | 473 ms | 472 ms | 1,068 s | 16,64 ms | 17,50 ms |
| prepare | 489 ms | 490 ms | 1,095 s | 95,54 ms | 99,37 ms |

Giữ buffer khi đổi camera là mặc định. Chưa đo bộ nhớ đỉnh hoặc so ảnh với bản tham chiếu. WSLg với Wayland và llvmpipe có lúc lỗi cấu hình surface Vulkan. Đã chạy được qua X11 với libxkbcommon-x11-0 và libxcb-xkb1 bằng lệnh `env -u WAYLAND_DISPLAY cargo run --locked -- samples/plate.dxf`.
