# Kiến trúc đề xuất cho PromptCAD

Mục tiêu đầu tiên là mở, pan, zoom và chọn đối tượng trên máy Windows không cài AutoCAD. Người dùng vẫn có thể xem bản vẽ cục bộ khi API không phản hồi. Hệ thống plugin cũ tiếp tục hoạt động trong AutoCAD trong thời gian thử nghiệm.

## Từ tệp DWG đến khung hình

```mermaid
flowchart TD
    DWG[DWG hoặc DXF] --> Reader[acadrust]
    Reader --> Document[Document và CadDocument]
    UI[Chuột, bàn phím] --> Commands[Lệnh có kiểu dữ liệu]
    Prompt[Đề xuất từ API] --> Preview[Kiểm tra và xem trước]
    Preview --> Commands
    Commands --> Geometry[Hình học 2D, khối hoặc TIN]
    Geometry --> Changes[Tập thay đổi]
    Changes --> Document
    Changes --> Undo[Lịch sử hoàn tác]
    Document --> Index[Chỉ mục không gian]
    Index --> Selection[Chọn và bắt điểm]
    Document --> Scene[Cảnh hiển thị]
    Scene --> GPU[wgpu]
    GPU --> Viewport[Khung nhìn]
    Document --> Save[Ghi tệp tạm và kiểm tra]
```

## Quyền sở hữu dữ liệu

| Thành phần | Giữ dữ liệu gì | Khi nào cập nhật |
|---|---|---|
| Document | Entity, layer, block, đơn vị và quan hệ tham chiếu chính xác | Khi giao dịch được chấp nhận |
| Chỉ mục không gian | ID và hộp bao của đối tượng | Khi thêm, xóa hoặc thay đổi phạm vi hình học |
| Cảnh hiển thị | Vùng buffer, vật liệu, liên kết từ vùng vẽ đến ID | Khi hình học hay kiểu hiển thị thay đổi |
| Viewport | Camera, DPI, kích thước, trạng thái chọn tạm | Khi nhận đầu vào hoặc đổi màn hình |
| Lịch sử | Thay đổi thuận và nghịch theo từng giao dịch | Khi commit, undo hoặc redo |

Dùng ID ổn định trong phiên và ánh xạ riêng tới handle DWG. Tránh dùng vị trí trong mảng làm ID lâu dài vì xóa hoặc dồn mảng có thể đổi vị trí. Khi một block thay đổi, đánh dấu mọi tham chiếu liên quan để cập nhật hộp bao và bộ nhớ đệm.

## Một lượt MOVE

1. Chuyển vùng chọn trên màn hình sang tọa độ bản vẽ. Tra chỉ mục để giảm số ứng viên, sau đó kiểm tra hình học chính xác bằng f64. Loại layer bị khóa theo quy tắc lệnh.
2. Giữ ID đã chọn và điểm gốc. Trong lúc kéo, viewport chỉ vẽ phép dịch tạm. Escape xóa phần xem trước.
3. Khi xác nhận, kiểm tra phiên bản tài liệu và trạng thái đối tượng. Ghi thay đổi vào một giao dịch, cập nhật hộp bao, vùng buffer và lịch sử.
4. Undo áp dụng phép nghịch hoặc khôi phục dữ liệu cũ nếu phép tính làm mất thông tin. Redo dùng lại tập thay đổi. Thử cả trường hợp đối tượng đã bị xóa trong lúc tác vụ nền chạy.

## Luồng xử lý và khôi phục

Luồng giao diện tiếp nhận sự kiện và trình bày khung hình. Nhóm worker dùng chung xử lý I/O nặng, giải mã, dựng mesh và tạo chỉ mục. Mỗi tác vụ mang ID tài liệu và số phiên bản. Bỏ kết quả quá hạn khi người dùng đóng tệp hoặc thực hiện lệnh mới. Giới hạn hàng đợi để thao tác rê chuột không tạo hàng trăm tác vụ chờ.

Khi lưu, giữ trạng thái nhất quán tại một phiên bản cụ thể. Ghi tệp tạm cùng thư mục đích, mở lại và so sánh đơn vị, layer, block, handle, hình học và các cảnh báo mất dữ liệu. Giữ tệp gốc nếu ghi lỗi hoặc thiếu dung lượng. Nếu tài liệu đã đổi trong lúc lưu, vẫn hiển thị trạng thái chưa lưu cho phiên bản mới.

## Tích hợp với PromptCad hiện có

Tách diễn giải câu lệnh khỏi thực thi. Ví dụ, yêu cầu vẽ đường dài 5 m theo trục X phải có điểm đầu, hệ tọa độ và đơn vị bản vẽ. Với bản vẽ dùng mm, phần xem trước phải thể hiện chiều dài 5.000 mm. Nếu chưa rõ đơn vị, yêu cầu người vẽ bổ sung trước khi ghi dữ liệu.

Dùng cùng bộ xử lý lệnh cho giao diện và đề xuất từ API. Giới hạn thao tác theo danh sách lệnh đã hỗ trợ, kiểm tra tham số và hiển thị phạm vi ảnh hưởng. Không thực thi trực tiếp mã tùy ý do mô hình trả về. Chỉ gửi phần dữ liệu cần thiết theo cấu hình chia sẻ. Các hợp đồng API này vẫn là đề xuất.
