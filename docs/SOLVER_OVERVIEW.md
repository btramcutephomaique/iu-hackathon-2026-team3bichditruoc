# Tổng quan solver xếp rập (đợt nghiên cứu E001–E006, 14/12/2026)

File này dành cho người (hoặc AI) mới clone repo và cần hiểu nhanh: bài toán, solver làm gì, đo được gì, điểm yếu ở đâu.
Bản đầy đủ có hình minh họa nằm trong Claude Doc của team; nhật ký chi tiết từng thí nghiệm ở [`../experiments.md`](../experiments.md).

## 1. Bài toán

- Tấm vải 6000 × 1500 mm. Một **bộ** = tập mảnh rập của một chiếc quần (12–40 mảnh đa giác, có mảnh lõm). Xếp được càng nhiều **bộ hoàn chỉnh** càng tốt (n).
- Mảnh xoay tự do, không lật; các mảnh cách nhau ≥ 1 mm. Mỗi test tối đa 2 phút.
- Vượt giờ hoặc bố cục không hợp lệ thì test đó mất hết điểm (WA = L×W). Định dạng vào/ra: `checker/README_checker.md`.
- Điểm: hiệu suất = 1 − WA / (số test × 9 000 000 mm²). Đổi 1 bộ ở một test chỉ đổi điểm rất nhỏ nên so sánh bằng tổng n.

## 2. Kết quả đo (bench.py, solver bản E006, commit `e615af6`)

| Tập test | Tổng n | Hiệu suất TB | Hợp lệ | Thời gian lớn nhất | Bản đo |
|---|---|---|---|---|---|
| fast (33 test) | 566 | ≈ 71,7 % | 33/33 | 90,0 s | E006 |
| stress (8 test nặng) | 53 | ≈ 66 % | 8/8 | 88,6 s | E005 |
| extra (45 ca biên tự tạo) | 1415 | không so sánh | 45/45 | 87,6 s | E005 |

Lịch sử tổng n trên `fast`: E001 513 → E002 538 → E003 548 → E004 556 → E005 564 → E006 566.
Chưa đo: tập `std`, `holdout`, `full` và checker chính thức của BTC (checker trong repo do đội tự viết).

## 3. Phương pháp: Target-Big-First-BLF

Tham lam (greedy): đặt từng mảnh vào chỗ "trái nhất có thể", không bao giờ dời mảnh đã đặt.

1. **Một mảnh** (`Placer.place`): thử 4 góc xoay (0/90/180/270) × ~24 độ cao y (chia đều từ đáy đến sát mép trên, cộng hai mốc biên). Mỗi (góc, y) quét x từ trái sang phải đến chỗ đầu tiên không chạm; nếu chạm thì nhảy tới ngay sau hộp bao của mảnh bị chạm (+ khe 1,001 mm), khi tìm được chỗ trống thì chia đôi lùi lại cho sát. Chọn phương án có **mép phải = x + w** nhỏ nhất (hòa thì y thấp). Sau đó `slide()` đẩy mảnh xuống rồi sang trái cho sát, lặp 2 lần.
2. **Một bộ**: mảnh lớn (diện tích giảm dần) đặt trước, mảnh nhỏ lấp kẽ sau.
3. **Nhiều bộ** (`solve`): xếp bộ 1, bộ 2, ... trên cùng tấm vải đến khi một mảnh không đặt được thì bỏ bộ dở và dừng. Số bộ hoàn chỉnh là n.
4. **Thử n+1 bộ cùng lúc** (`solve_target`): biết n, gom mảnh của n+1 bộ vào một danh sách, sắp theo diện tích giảm dần (mảnh to của mọi bộ đặt trước, mảnh nhỏ lấp kẽ sau). Thất bại thì trả `None`. Mỗi lần thử bắt đầu từ tấm trống (suy ra từ code, chưa chạy kiểm).
5. **Dùng hết 90 s** (`main` + `Search`): 3 giai đoạn: (1) một lần `solve` với 24 độ cao y để có mốc n và ghi file; (2) với từng giá trị trong `N_Y_PORTFOLIO` thử n+1, n+2... (`push_target`); (3) thời gian còn lại chạy thêm `solve` với `n_y` khác rồi lại thử n+1. Chỉ bắt đầu lượt mới nếu 1,2 × lượt lâu nhất vẫn kịp trước hạn. Luôn có file hợp lệ trên đĩa (ghi file rỗng ngay từ đầu, ghi lại mỗi khi n tăng).

Kiểm tra khe 1 mm bằng `shapely.dwithin` (khoảng cách hình học chính xác, không dùng lưới); hình tròn lưu tâm + bán kính.

## 4. Bản đồ code `solver/solve.py` (~340 dòng)

| Khối | Dòng | Việc |
|---|---|---|
| Tham số | 30–37 | `GAP`, `ANGLES_DEG`, `N_Y_PORTFOLIO`, `SLIDE_TOL`, `TIME_BUDGET` |
| Hình dạng mảnh | 45–87 | `Orientation`, `PieceType`, `rotate` |
| Bố cục | 90–127 | `Layout.collisions()`: lọc nhanh bằng hộp bao rồi `dwithin` |
| Đặt mảnh | 130–224 | `Placer.leftmost_x`, `bisect`, `slide`, `place` |
| Hai kiểu xếp | 227–264 | `solve` (từng bộ), `solve_target` (n+1 bộ gộp) |
| Điều phối | 267–340 | `to_output`, `Search`, `main` |

Số dòng chỉ đúng cho commit `e615af6`.

## 5. Điểm yếu đã thấy (suy luận, chưa chứng minh)

- Chỉ 4 góc xoay vuông; mảnh xiên bị lãng phí kẽ.
- Greedy không sửa sai: mảnh đặt kém ở đầu làm hỏng chỗ cho mọi mảnh sau.
- "Mép phải nhỏ nhất" thiên về dựng đứng mảnh dài, tạo cột có khe dọc.
- Test nặng (`stress`) không tiến bộ từ E001 (n = 53).
- Python có thể quá chậm cho ~700 mảnh trong 90 s; có thể phải viết lõi bằng C++.

## 6. Hướng thử tiếp (chỉ là suy luận, đừng tin mù)

| Hướng | Ý tưởng | Rủi ro |
|---|---|---|
| Cụm ghép sẵn | Ghép 2–3 mảnh khớp nhau thành khối rồi xếp khối | Khó, chưa có số đo |
| Sửa chồng lấn kiểu sparrow | Cho phép chồng tạm rồi đẩy ra | Cần lõi nhanh (C++) |
| Chọn góc và vị trí tốt hơn | Thêm góc 45°, đổi tiêu chí chọn | Dễ, nhưng tăng thời gian kiểm tra va chạm |

Trong `experiments.md`, phần "Ý tưởng ứng viên" của mỗi thí nghiệm cũng chỉ là suy luận của agent lúc đó.

## 7. Chạy lại

```powershell
python solver/solve.py dataset/official/train/set_000000.json out.json
python checker/checker.py dataset/official/train/set_000000.json out.json --strict
python tools/plot_layout.py dataset/official/train/set_000000.json out.json layout.png
python bench.py --solver "python solver/solve.py"                       # tập fast, ~45 phút
python bench.py --solver "python solver/solve.py" --set stress --time-limit 120
```

Cần Python 3, numpy, shapely (vẽ hình cần thêm matplotlib). Solver không dùng mạng. Quy tắc làm việc, vòng thí nghiệm và các tầng test: [`../CLAUDE.md`](../CLAUDE.md).

## 8. Các file đáng đọc

| File | Nội dung |
|---|---|
| `solver/solve.py` | Solver bản E006 |
| `experiments.md` | Nhật ký tiếng Việt: mục Tóm tắt ở đầu, từng E bên dưới |
| `bench/best_*.json` | Kết quả tốt nhất từng tập (bench dùng để so sánh) |
| `plots/` | Bố cục `set_000000` của E001 (24 bộ, 66,9 %) và E006 (27 bộ, 75,3 %) |
| `research/nesting_sota_2026.md` | Ghi chú nghiên cứu các phương pháp nesting hiện đại |
| `DECLARATIONS.md` | Công cụ, thư viện, AI đã dùng |
