# Kiến thức phiên 1 (E001–E006, 14/12/2026), cô đọng

Nguồn: `docs/reference/BAO_CAO_SESSION1.pdf`, `archive/session1/experiments_session1.md`, mã `archive/session1/solve_b0.py`. Đã đẩy lên GitHub ở nhánh `research/e001-e006-target-blf`. Số liệu bên dưới là **đo trên tầng `fast` cũ** (33 test phân tầng, thiếu ca khó), không so trực tiếp với tầng mới.

## Kết quả

| Tập | Tổng n | Hiệu suất TB | Hợp lệ | Thời gian lớn nhất |
|---|---|---|---|---|
| `fast` (33 test), bản E006 | 566 (E001: 513) | ≈ 71,7 % | 33/33 | 90,0 s |
| `stress` (8 test nặng), E005 | 53 | ≈ 66 % | 8/8 | 88,6 s |
| `extra` (45 ca biên), E005 | 1415 | không so sánh | 45/45 | 87,6 s |

Chưa đo ở phiên 1: `std`, `holdout`, `full`, checker chính thức của BTC. Checker trong repo do đội tự viết. Hiệu suất ở đây = 1 − tổng WA / (số test × 9 000 000 mm²), khác thước đo n/n_ub của phiên 2.

## Solver B0 "Target-BigFirst-BLF" (Python, numpy + shapely, ~340 dòng)

Thuật toán tham lam: đặt từng mảnh vào chỗ "trái nhất có thể", không dời mảnh đã đặt.
1. **Đặt một mảnh:** thử 4 góc xoay (0°, 90°, 180°, 270°) × ~24 độ cao y; với mỗi hàng quét x từ trái sang phải (nhảy qua hộp bao của mảnh bị chạm, rồi chia đôi với sai số 0,25 mm để chui vào chỗ lõm); chọn tư thế có **mép phải** (x + w) nhỏ nhất, hòa thì y thấp hơn; sau đó nén xuống rồi sang trái hai lần. Khe 1 mm kiểm bằng khoảng cách vector chính xác (`shapely.dwithin`, khe đích 1,001 mm).
2. **Từng bộ:** mảnh của một bộ sắp theo diện tích giảm dần; hết chỗ thì dừng, số bộ trọn vẹn là n (một lần xếp 4–16 s).
3. **Thử n+1 bộ cùng lúc (`solve_target`, E005):** gom mọi mảnh của n+1 bộ, sắp theo diện tích giảm dần, đặt lần lượt; mảnh to của mọi bộ thành khối đều, mảnh nhỏ lấp khe sau. Một mảnh không vừa là thất bại.
4. **Dùng hết 90 s (`main`):** (1) xếp từng bộ với n_y = 24 để có mốc; (2) với mỗi n_y trong danh sách 12 giá trị, thử n+1 (lặp khi còn thành công); (3) thời gian còn lại: chạy lại từng bộ với các n_y khác, mỗi lần kèm thử n+1. Luôn ghi sẵn file rỗng hợp lệ và ghi đè mỗi khi tìm được bố cục tốt hơn.

## Các thí nghiệm

| Mã | Đổi gì | Tổng n (`fast`) |
|---|---|---|
| E001 | Baseline: bottom-left từng bộ, 4 góc, 12 độ cao y; 4/33 test bị cắt giờ | 513 |
| E002 | Quét x bắt đầu từ chỗ lần trước dừng (nhanh ~9×, 45,8 s → 5,1 s; 4 test hết bị cắt giờ) | 538 |
| E003 | 24 độ cao y thay vì 12 | 548 |
| E004 | Multi-start theo n_y, giữ kết quả tốt nhất | 556 |
| E005 | Thử n+1 bộ cùng lúc, mảnh to của mọi bộ trước | 564 |
| E006 | Dùng giờ: thử n+1 trước, multi-start sau (+2, không phân biệt được với nhiễu) | 566 |

Bước nhảy lớn nhất (E002) đến từ việc **hết bị cắt giờ**, không phải xếp khéo hơn. Mỗi bước sau chỉ thêm +10, +8, +8, +2; 8 test `stress` không tăng bộ nào (n = 53 từ E001 đến E005).

## Điểm yếu đã thấy

- Chỉ 4 góc xoay vuông: cạnh cong của rập quần không ăn khớp; còn khe 30–80 mm giữa các mảnh lớn.
- Greedy không sửa sai: một mảnh đặt chưa khéo làm hỏng chỗ cho mọi mảnh sau.
- Tiêu chí "mép phải nhỏ nhất" dựng đứng mảnh dài, tạo cột với khe dọc giữa chúng.
- Luôn dùng gần hết 90 s (sẽ thua tiêu chí phụ "chạy nhanh hơn" khi WA bằng nhau).
- Nhiễu: đổi chi tiết nhỏ làm n từng test lên xuống ±1 gần như ngẫu nhiên; +1…+3 bộ trên 33 test có thể chỉ là nhiễu, +8 trở lên mới đáng tin.
- Bench cũ ~45 phút cho 33 test (~81 s/test; suy luận là chạy tuần tự), và tầng `fast` thiếu đuôi khó: tỉ lệ diện tích bộ/tấm lớn nhất 0,083 so với 0,150 trong 1000 file, số đỉnh lõm lớn nhất 1015 so với 1663.

## Ba họ hướng đã đề xuất (suy luận của phiên 1)

| Họ | Ý tưởng | Ghi chú |
|---|---|---|
| 1. Lát cụm (tile) | tối ưu kỹ một khối (1 bộ, hoặc 2 bộ xoay 180° đan nhau), lặp bằng tịnh tiến, xử lý rìa | **hướng của phiên 2.** Rủi ro: khối tách rời thì mất phần mảnh nhỏ lấp lỗ giữa các bộ mà B0 đang tận dụng |
| 2. Tăng n rồi tách chồng lấn (kiểu sparrow) | đặt n+1 bộ cho chồng lấn tạm thời rồi dịch mảnh về 0 chồng lấn | SOTA strip packing (sparrow, Rust, MIT; 89–92 % theo tác giả, chạy 20 phút, 3 luồng); ~700 mảnh trong ~90–100 s là câu hỏi mở |
| 3. Tinh chỉnh chọn góc/vị trí trong khung B0 | thêm góc, đổi tiêu chí, tăng tốc va chạm | E002–E006 cho thấy lợi ích giảm dần; khó vượt ~75 % |

Bối cảnh tài liệu: xem `research/nesting_sota_2026.md` (sparrow, jagua-rs, các tiền lệ lát cụm và khớp cặp mảnh). Bài toán đúng như đề (tấm cố định, tối đa số bộ hoàn chỉnh) không tìm thấy trong tài liệu; điều này nghĩa là "tôi không tìm thấy", chưa phải đã chứng minh không tồn tại.
