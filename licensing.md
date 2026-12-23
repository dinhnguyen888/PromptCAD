# Giấy phép cho bản phân phối PromptCAD đóng mã nguồn

Trong phạm vi đã kiểm tra, cả năm thư viện đều có phương án sử dụng trong ứng dụng thương mại đóng mã nguồn. Bốn thư viện MPL yêu cầu cung cấp mã nguồn phần thuộc MPL khi phân phối. Solidcore dùng Apache-2.0. Kết quả này áp dụng cho các phiên bản dưới đây, chưa bao gồm toàn bộ ứng dụng PromptCAD hay bộ cài.

## Nguồn và phiên bản

Mốc đối chiếu là [OpenCADStudio 2026.52.0](https://github.com/HakanSeven12/OpenCADStudio/blob/e147cde5a4b18ff3cc1b4887cfc48dc282d4837a/Cargo.lock). Mỗi liên kết dẫn tới đúng commit dùng trong khảo sát.

| Thư viện | Phiên bản | Giấy phép | Phạm vi dự kiến |
|---|---|---|---|
| [acadrust](https://github.com/hakanaktt/acadrust/blob/fda4db097d97e2bd9b8594abe3c977e14f0ff148/Cargo.toml) | 0.6.9 | MPL-2.0 | DWG, DXF, tùy chọn render |
| [OpenCADDocument](https://github.com/HakanSeven12/opencaddocument/blob/6e9a20acf654bce56029248d964a68908b873cac/Cargo.toml) | 0.1.0 | MPL-2.0 | Mô hình bản vẽ, bộ chuyển đổi |
| [ocs_geom](https://github.com/HakanSeven12/OpenCADStudio/blob/e147cde5a4b18ff3cc1b4887cfc48dc282d4837a/crates/ocs_geom/Cargo.toml) | 0.1.0 | MPL-2.0 | Đường cong, giao điểm, offset |
| [Solidcore](https://github.com/tangency-labs/solidcore/blob/8d13606427d8f54d4acb41d01ad6aee88579283a/crates/solidcore/Cargo.toml) | 1.0.1 | Apache-2.0 | B-rep, NURBS, thao tác khối |
| [ocs_tin](https://github.com/HakanSeven12/OpenCADStudio/blob/e147cde5a4b18ff3cc1b4887cfc48dc282d4837a/crates/ocs_tin/Cargo.toml) | 0.1.0 | MPL-2.0 | Bề mặt TIN, lưới và khối lượng |

OpenCADStudio khai báo GPL-3.0-or-later ở [manifest gốc](https://github.com/HakanSeven12/OpenCADStudio/blob/e147cde5a4b18ff3cc1b4887cfc48dc282d4837a/Cargo.toml). Hai crate nội bộ trên khai báo MPL riêng. Khi tách chúng, giữ bằng chứng nguồn gốc từng tệp, bản quyền và bản vá manifest. Không suy rộng giấy phép của chúng sang mã ở thư mục bên cạnh.

## Kết quả phân tích Cargo

| Cấu hình | Windows MSVC x64 | Linux x64 |
|---|---:|---:|
| Mặc định | 84 | 85 |
| Thêm serde và mline-pilot của OpenCADDocument | 173 | 173 |
| Thêm acadrust/gpu vào mặc định | 162 | 149 |
| Bật cả hai nhóm tính năng | 245 | 232 |

[Bảng 287 cặp tên và phiên bản](dependency-matrix.md) gộp mọi nền tảng. Cargo 1.100.1 chạy trên Linux x64. Cây gồm dependency thường, build và proc-macro, loại dev-dependency và dự án kiểm tra. Số gói không đo dung lượng RAM hay kích thước file cài. Các cây Windows là kết quả phân giải theo target, chưa xác nhận bằng bản build Windows.

Cấu hình mặc định gồm cả solidcore-ops, solidcore-convert, solidcore-tess, solidcore-record và solidcore-step. Hai tính năng import và export của acadrust chưa nằm trong phép thử. UI, trình cài đặt, plugin, font và thư viện hệ thống phải được kiểm tra theo cấu hình thực tế.

### Vì sao có kết quả tìm kiếm LGPL và GPL?

- [r-efi 5.3.0](https://docs.rs/crate/r-efi/5.3.0) và [6.0.0](https://docs.rs/crate/r-efi/6.0.0) xuất hiện qua getrandom cho UEFI khi chọn efi_rng. Cả hai vắng mặt trên hai target desktop. Biểu thức MIT OR Apache-2.0 OR LGPL-2.1-or-later cho phép chọn MIT. Ghi lại lựa chọn nếu phân phối gói này.
- mline-pilot bật ifccad và selection-storage. [Trình xem tùy chọn trong format-explorer](https://github.com/OpenAEC-Foundation/ifccad/blob/09cbd01eda99254665c714afe252366483751b2d/format-explorer/src/THIRD-PARTY.txt) dùng OpenCADStudio GPL. Cây Cargo chỉ dùng thư viện ifccad MPL. Tránh đóng gói cả thư mục công cụ.
- Văn bản MPL nhắc tới GPL trong định nghĩa giấy phép thứ cấp. Tên trường lgpl trong LOGPALETTE cũng khớp từ khóa. Cần đọc ngữ cảnh từng kết quả.
- [Solidcore ghi rõ nguồn gốc](https://github.com/tangency-labs/solidcore/blob/8d13606427d8f54d4acb41d01ad6aee88579283a/ATTRIBUTION.md) từ SMLib và SM_API của NVIDIA USD BRep. Theo tác giả, phần chuyển đổi OCCT và các lớp tích hợp USD nằm ngoài mã chuyển sang Rust.

## Quy trình phát hành

1. Tách tệp ứng dụng riêng khỏi tệp MPL. Nếu chép mã MPL vào tệp mới, xem lại phạm vi MPL của tệp đó. Khi phát hành, giữ thông báo, cung cấp mã nguồn phần MPL đúng bản đã giao, gồm bản sửa đổi, và chỉ rõ nơi lấy mã cho người nhận. Xem [MPL 2.0, mục 3.1–3.3](https://www.mozilla.org/en-US/MPL/2.0/) và [FAQ về liên kết tĩnh](https://www.mozilla.org/en-US/MPL/2.0/FAQ/).
2. Giữ [thông báo ACadSharp MIT](https://github.com/hakanaktt/acadrust/blob/fda4db097d97e2bd9b8594abe3c977e14f0ff148/THIRD_PARTY_NOTICES.md) của acadrust. Với Solidcore, kèm LICENSE và NOTICE, ghi rõ tệp đã sửa theo [Apache-2.0 mục 4](https://www.apache.org/licenses/LICENSE-2.0).
3. Với biểu thức AND, đáp ứng cả hai vế. Kiểm tra BSD-3-Clause của encoding_rs và Unicode-3.0 của unicode-ident, dữ liệu Unicode đi kèm ifccad. Lưu bản quyền font và các tài sản riêng.
4. Chạy lại kiểm tra trên manifest và lockfile của từng bản phát hành. So sánh cả tên, phiên bản, nguồn Git, tính năng và giấy phép. Đọc riêng các gói thiếu SPDX, có nhiều lựa chọn hoặc chứa mã bên thứ ba.
5. Đối chiếu cây Cargo với tệp thực sự phát hành. Lưu bảng thành phần, URL mã MPL, thông báo bên thứ ba và mã băm bộ cài cùng bản phát hành. Kiểm tra đường dẫn tải từ máy chưa đăng nhập.

Các lệnh sau dùng tại workspace Rust của bản phát hành có Cargo.lock. Chạy với đúng cờ tính năng của bản cài. Chỉ dùng target all để tìm thêm trường hợp phụ thuộc nền tảng.

```bash
cargo tree --locked --target x86_64-pc-windows-msvc -e normal,build
cargo tree --locked --target x86_64-unknown-linux-gnu -e normal,build
cargo tree --locked --target all -e normal,build
cargo metadata --locked --format-version 1 > metadata.json
```

Danh sách metadata có thể rộng hơn cây theo target. Ghép bằng định danh gói, lọc theo cây rồi mới đếm. Đây là đánh giá kỹ thuật có phạm vi giới hạn. Các trường hợp chưa rõ quyền phân phối cần được xem xét riêng.
