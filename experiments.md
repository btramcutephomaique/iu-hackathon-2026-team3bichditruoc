# Nhật ký thí nghiệm

> Agent mới: đọc **mục Tóm tắt** bên dưới trước, chỉ đọc chi tiết các mục E khi cần.
> Mọi quyết định GIỮ/HOÀN TÁC lấy từ dòng `VERDICT:` của `bench.py`, không tự diễn giải.
> **Chống neo:** các phần "Quyết định" là sự thật đo được. Các phần "Ý tưởng ứng viên" và bảng "Hướng đáng thử tiếp" là suy luận của agent cũ, KHÔNG phải đáp án hay hướng đã chốt: đọc bằng chứng, tự đánh giá, đừng làm theo mù quáng.

## Tóm tắt (cập nhật NGAY SAU mỗi thí nghiệm)

- **Bản tốt nhất hiện tại:** B0 + E002 (bắt đầu quét từ chỗ cũ) + E003 (24 độ cao y) + E004 (multi-start theo số độ cao y) + E005 (thử n+1 với thứ tự toàn cục) + E006 (ưu tiên thời gian cho thử n+1), `solver/solve.py` (commit E006)
- **Điểm trên tập `fast` (`python bench.py`):** tổng n **566**, tổng WA 84 062 915 mm² (hiệu suất TB ≈ 71,7 %), test hợp lệ 33/33, thời gian TB / lớn nhất: 81,3 / 90,0 s (multi-start dùng gần hết ngân sách 90 s)
  - Lưu ý cách đọc: "tổng WA" là **tổng của 33 test** (mỗi test tối đa 9 000 000 mm²), không phải của một tấm. Hiệu suất TB = 1 − tổng WA / (33 × 9 000 000).
  - Lưu ý độ nhiễu: một thay đổi nhỏ làm n từng test dao động ±1 (E002, E003). Mức tăng tổng n chỉ +1…+3 trên 33 test có thể là nhiễu; nên xác nhận bằng `--set std` trước khi tin.
- **Điểm trên `std` / `stress` / `holdout` / `full`:** Bản E005: stress n 53, 8/8, lớn nhất 88,6 s; extra 45/45 hợp lệ, n 1415, lớn nhất 87,6 s. Bản E006: chưa chạy stress/extra. std/holdout/full: chưa chạy.
- **Thí nghiệm gần nhất:** E006 (GIỮ, +2 có thể là nhiễu)

### Các hướng đã thử (sự thật đo được)

| Mã | Tên | Verdict | Tổng n trước → sau | Token | Ghi chú 1 dòng |
|---|---|---|---|---|---|
| E001 | Baseline B0: bottom-left từng bộ, 4 góc, 12 độ cao y | GIỮ | — → 513 | ~132 k (gồm đọc tài liệu) | hiệu suất ~66 %, 4/33 test hết giờ |
| E002 | Bắt đầu quét x từ chỗ lần trước dừng | GIỮ | 513 → 538 | ~6 k | nhanh ~9×, TB 5,1 s; n tăng nhờ hết bị cắt giờ |
| E003 | 24 độ cao y bắt đầu (thay 12) | GIỮ | 538 → 548 | ~4 k | 11 test tăng, 1 giảm; thời gian lớn nhất 16,4 s |
| E004 | Multi-start: 12 giá trị số độ cao y, giữ n lớn nhất | GIỮ | 548 → 556 | ~6 k | 0 test giảm; thời gian TB 71,9 s (×8) |
| E005 | Thử n_best+1 bộ, mọi mảnh của mọi bộ xếp theo diện tích giảm dần | GIỮ | 556 → 564 | ~9 k | 6 test tăng (+1/+2), 0 giảm |
| E006 | Ưu tiên thời gian cho thử n+1 trước multi-start | GIỮ | 564 → 566 | ~8 k | +2, chưa phân biệt được với nhiễu |

### Không nên thử lại

_(Chưa có.)_

### Hướng đáng thử tiếp (suy luận, KHÔNG phải đáp án đã chốt)

> Đây là suy luận của agent phiên 2026-12-14, không phải hướng đã chốt. Tự đánh giá lại trước khi chọn.

| Ý tưởng | Bằng chứng ủng hộ | Tự tin | Từ mục |
|---|---|---|---|
| **Họ 1 – Xây cấu trúc / lát cụm:** tìm một khối gọn (1 bộ, hoặc 2 bộ xoay 180° đan nhau), tối ưu kỹ khối đó, rồi lặp lại bằng phép tịnh tiến và xử lý phần rìa | Mọi bộ giống hệt nhau. Tác giả sparrow (§12) thừa nhận thuật toán của họ không khai thác được tính lặp lại. Tốc độ: chỉ tối ưu ~40 mảnh thay vì ~700. Rủi ro: khối tách rời thì mất phần đan xen giữa các bộ mà B0 đang tận dụng (mảnh nhỏ lấp lỗ); chưa đo | vừa | E001, research §1.3, §3.3 |
| **Họ 2 – Tăng dần n rồi tách chồng lấn** (kiểu sparrow): đặt n+1 bộ cho phép chồng tạm thời, rồi dịch mảnh để giảm chồng về 0; tách được thì lưu và thử n+2 | SOTA cho strip packing (sparrow, hiệu suất 89–92 % trên bộ rập quần áo, theo tác giả, chạy 20 phút). B0 chỉ ~66 % nên trần còn rất cao. Rủi ro lớn: Python quá chậm cho ~700 mảnh trong 90 s (B0 đã mất ~50 µs cho mỗi lần kiểm tra va chạm); có thể phải viết lõi bằng C++ | vừa (trần cao), thấp (làm kịp và đủ nhanh) | research §2.1, §3.2 |
| **Họ 3 – Cải thiện chọn góc và vị trí** trong khung B0: thêm góc (45°, nghiêng nhẹ ±few°), thêm độ cao y, đổi tiêu chí (vd giảm diện tích hộp bao/tăng tiếp xúc thay vì chỉ mép phải), tăng tốc kiểm tra va chạm để có thời gian tìm kỹ hơn | Hình E001: khe 30–80 mm giữa các mảnh lớn xoay dọc. Thử tay 16 vs 12 độ cao y: +1 bộ ở 1/3 file nhưng chậm gấp 2. Dễ làm, mỗi thí nghiệm đổi 1 thứ. Rủi ro: lợi ích nhỏ dần, khó vượt ~70–75 % | cao (có cải thiện nhỏ), thấp (cải thiện lớn) | E001 |
| **Hạ tầng – "ngân sách công việc" để bench song song:** solver có chế độ dừng sau N lần kiểm tra va chạm (chỉ dùng khi bench), bench chạy `--jobs 6` (cần `--reset-best` một lần, ghi lý do). Giờ thật đo riêng bằng `stress --jobs 1` | Mỗi E hiện tốn ~45 phút bench, toàn bộ là chờ solver dùng hết 90 s; dừng theo giờ thật nên chạy song song sẽ làm n thấp đi giả tạo | cao | E006 |
| Ghi chú tiến độ họ 3 (đo được): E002 +25 (do hết bị cắt giờ), E003 +10, E004 +8, E005 +8, E006 +2; stress không đổi từ E001 (n 53). Lợi ích đang giảm dần; bước nhảy lớn nhiều khả năng cần họ 1 hoặc họ 2 | E002–E006 | vừa | E006 |

---

## E006 – Ưu tiên thời gian cho lần thử n+1 (mọi số độ cao y) trước multi-start từng bộ  [GIỮ]  2026-12-14 22:05 → 22:50 (45 phút, chủ yếu là bench 46 phút)  token ~8 k (200 k → ~208 k)  commit bdfb087 → (commit E006)

**Ý tưởng và giả thuyết:**
Nguồn: ý tưởng ứng viên E005. Thấy hợp lý vì đã đo: lần thử n+1 (E005) cho +8 bộ, còn 12 cấu hình multi-start theo n_y (E004) cũng chỉ +8, nên thời gian đổ vào lần thử n+1 có vẻ "đáng tiền" hơn. Giả thuyết: sau lần chạy từng-bộ đầu tiên, thử n+1 với lần lượt mọi n_y trước rồi mới chạy multi-start từng bộ → thêm vài bộ.
Phản biện: ở test mà n+1 không khả thi, mọi lần thử đều thất bại và ăn mất thời gian của multi-start → có thể có test tụt.

**Thay đổi cụ thể:** `solver/solve.py`: gom phần điều phối thời gian vào lớp `Search` (`run_set_by_set`, `push_target`, `time_left_for_a_run`). `main()`: (1) một lần chạy từng bộ với n_y = 24; (2) với mỗi n_y trong `N_Y_PORTFOLIO`: thử n+1 (lặp khi còn thành công); (3) thời gian còn lại: chạy từng bộ với các n_y còn lại, mỗi lần kèm một lần thử n+1 (như E005). Hàm xếp không đổi.

**Kết quả và phân tích:** `python bench.py --solver "python solver/solve.py"` (fast, 2752 s).

| Chỉ số | Trước (E005) | Sau |
|---|---|---|
| Tổng n | 564 | **566** |
| Tổng WA (mm²) | 84 926 953 | 84 062 915 (hiệu suất TB ≈ 71,7 %) |
| Test hợp lệ | 33/33 | 33/33 |
| Thời gian TB / lớn nhất (s) | 79,8 / 88,4 | 81,3 / 90,0 |
| Test tệ đi | | không có |

31 test giữ nguyên, 2 test +1. **Cảnh báo về độ tin cậy:** +2 trên 33 test nằm trong mức dao động ±1/test đã quan sát ở E002/E003, nên chưa phân biệt được "cải tiến thật" với "nhiễu"; ghi là **chưa rõ**. Phản biện (test tụt) không xảy ra. Thời gian lớn nhất 90,0 s: chạm đúng hạn nội bộ, vẫn cách giới hạn 120 s là 30 s.

**Quyết định:** `VERDICT: GIỮ` — lý do của bench: tổng n tăng 564 → 566, không có test xấu mới. Chưa chạy lại stress/extra cho E006 (thay đổi chỉ là thứ tự các lần chạy, không đổi hàm xếp; nên chạy ở đầu phiên sau).

**Ý tưởng ứng viên:** _(suy luận; KHÔNG phải hướng đã chốt)_

| Ý tưởng | Bằng chứng ủng hộ | Tự tin |
|---|---|---|
| Chế độ "ngân sách công việc" cho bench (dừng sau N lần kiểm tra va chạm thay vì 90 s) để chạy `--jobs 6` mà kết quả không phụ thuộc tải CPU | Mỗi E hiện tốn ~45 phút bench vì solver luôn dùng hết 90 s; solver dừng theo giờ thật nên chạy song song sẽ làm n thấp đi giả tạo | cao (về tốc độ phát triển) |
| Ngừng tinh chỉnh phần điều phối thời gian | E004 +8, E005 +8, E006 +2: lợi ích đang giảm dần; stress không đổi từ E001 | vừa |

---

## E005 – Thử n_best+1 bộ với thứ tự toàn cục "mảnh lớn của mọi bộ trước"  [GIỮ]  2026-12-14 20:36 → 21:21 (45 phút, chủ yếu là bench 45 phút)  token ~9 k (186 k → ~195 k)  commit 1745da6 → (commit E005)

**Ý tưởng và giả thuyết:**
Nguồn: hình bố cục E001 (mảnh nhỏ của mọi bộ dồn vào lỗ ở mép trái, phần phải chỉ còn mảnh lớn với khe hở) và kinh nghiệm phổ biến của bottom-left là "xếp theo diện tích giảm dần" (research §2.1: sparrow dựng nghiệm đầu bằng BL). Ở B0, thứ tự giảm dần chỉ áp dụng *trong* một bộ. Giả thuyết: nếu biết trước mục tiêu n (lấy n tốt nhất hiện có + 1), xếp **mọi** mảnh của n bộ theo diện tích giảm dần thì mảnh lớn xếp thành khối đều, mảnh nhỏ lấp khe ở khắp tấm → đạt được n+1 ở một số test.
Phản biện: mỗi lần thử thất bại tốn thời gian ngang một lần chạy, nên multi-start (E004) chạy được ít cấu hình hơn → có thể mất phần lợi của E004 ở vài test.

**Thay đổi cụ thể:** `solver/solve.py`:
- Bản ghi bố cục lưu thêm `set_id` (trước đó suy ra từ thứ tự).
- Hàm mới `solve_target(problem, deadline, n_y, n_target)`: danh sách mọi mảnh của n_target bộ (bản sao thứ k của loại có quantity q thuộc bộ k // q + 1), sắp theo diện tích giảm dần, xếp bằng đúng `Placer` cũ; một mảnh không vừa hoặc hết giờ → thất bại (trả None).
- `main()`: sau mỗi lần chạy của multi-start, thử `solve_target(best_n + 1)` với cùng số độ cao y; thành công thì ghi output và thử tiếp +1; thất bại thì sang cấu hình kế tiếp. Vẫn giữ quy tắc "chỉ bắt đầu lần chạy mới nếu còn ≥ 1,2 × lần lâu nhất".
- Thử tay trước bench: set_000000 25 → 27, hợp lệ cả ở `checker --strict`, min gap 1,001 mm.

**Kết quả và phân tích:** `python bench.py --solver "python solver/solve.py"` (fast, 2693 s).

| Chỉ số | Trước (E004) | Sau |
|---|---|---|
| Tổng n | 556 | **564** |
| Tổng WA (mm²) | 87 353 571 | 84 926 953 (hiệu suất TB ≈ 71,4 %) |
| Test hợp lệ | 33/33 | 33/33 |
| Thời gian TB / lớn nhất (s) | 71,9 / 87,5 | 79,8 / 88,4 |
| Test tệ đi | | không có |

Phân bố thay đổi n theo test: 27 test giữ nguyên, 4 test +1, 2 test +2. Phản biện không xảy ra trên tập fast (0 test giảm). Giả thuyết đúng ở mức vừa: thứ tự toàn cục giúp ở ~1/5 số test.
Quan sát từ hình (set_000000): mảnh lớn cùng loại tự xếp thành cột/hàng đều đặn, gần giống "lát" (họ 1), dù thuật toán không hề cố ý lát.

**Kiểm tra thêm sau GIỮ (bản E005, 21:22 → 22:02):**
- `--set stress --time-limit 120`: tổng n 53 (vẫn bằng B0), 8/8 hợp lệ, thời gian TB 80,7 / lớn nhất 88,6 s. Dòng cuối `VERDICT: HOÀN TÁC` (bench: "không tốt hơn best (53 vs 53)"); đây là tầng kiểm tra giờ, không phải tầng quyết định của E005, nên không hoàn tác code. Sự thật đo được: E002–E005 chưa tăng được n nào ở 8 test nặng nhất.
- `--set extra`: 45/45 hợp lệ, tổng n 1415 (E004: 1364), 14 test tăng, 0 giảm, lớn nhất 87,6 s, `VERDICT: GIỮ`, đã ghi `best_extra.json`.

**Quyết định:** `VERDICT: GIỮ` — lý do của bench: tổng n tăng 556 → 564, không có test xấu mới.

**Ý tưởng ứng viên:** _(suy luận; KHÔNG phải hướng đã chốt)_

| Ý tưởng | Bằng chứng ủng hộ | Tự tin |
|---|---|---|
| Đổi thứ tự ưu tiên thời gian: chạy `solve_target` ngay sau lần chạy đầu với nhiều n_y, ít lần chạy từng-bộ hơn | E005: lần thử n+1 cho +1/+2 ở 6 test; multi-start theo n_y (E004) chỉ +8 trên 33 test với 12 cấu hình | vừa |
| Lát tường minh (họ 1): hình E005 cho thấy mảnh lớn tự xếp thành lưới đều → tối ưu trực tiếp một "ô lát" có thể còn chặt hơn | Quan sát hình, chưa đo | vừa |

---

## E004 – Multi-start: lặp lại cả lần xếp với nhiều số độ cao y, giữ n lớn nhất  [GIỮ]  2026-12-14 19:21 → 20:03 (42 phút, chủ yếu là bench 40 phút)  token ~6 k (172 k → ~178 k)  commit 44730bd → (commit E004)

**Ý tưởng và giả thuyết:**
Nguồn: ý tưởng ứng viên E003. Thấy hợp lý vì đã đo ở E002/E003: đổi tham số nhỏ làm n từng test dao động ±1 theo các hướng khác nhau, và solver chỉ dùng ≤ 16 s/90 s. Giả thuyết: chạy lại toàn bộ greedy với nhiều số độ cao y (24, 20, 28, 16, 32, …) rồi lấy bố cục n lớn nhất sẽ tăng tổng n vài bộ, và không test nào tụt (lần chạy đầu giống hệt E003).
Phản biện: (1) dùng gần hết 90 s → thua tiêu chí phụ "chạy nhanh hơn" khi bằng WA, và máy chấm chậm hơn thì các lần chạy sau bị cắt (vẫn an toàn vì lần đầu đã ghi output); (2) đây là "vét nhiễu" của greedy, không sửa nguyên nhân gốc (hiệu suất ~69 %).

**Thay đổi cụ thể:** `solver/solve.py`: `N_Y_STARTS` → `N_Y_PORTFOLIO = (24, 20, 28, 16, 32, 12, 36, 18, 30, 22, 26, 14)`; `Placer` nhận `n_y`; `solve()` trả thêm số bộ; `main()` chạy lần lượt từng cấu hình, chỉ bắt đầu lần mới nếu `thời điểm hiện tại + 1,2 × lần chạy lâu nhất` còn trước hạn 90 s, và ghi output ngay khi có bố cục tốt hơn.

**Kết quả và phân tích:** `python bench.py --solver "python solver/solve.py"` (fast, 2430 s).

| Chỉ số | Trước (E003) | Sau |
|---|---|---|
| Tổng n | 548 | **556** |
| Tổng WA (mm²) | 91 240 322 | 87 353 571 (hiệu suất TB ≈ 70,6 %) |
| Test hợp lệ | 33/33 | 33/33 |
| Thời gian TB / lớn nhất (s) | 8,6 / 16,4 | **71,9 / 87,5** |
| Test tệ đi | | không có |

8 test tăng, 0 test giảm (đúng như thiết kế). Lợi ích nhỏ (+1,5 %) so với chi phí thời gian (×8). Giả thuyết đúng.

**Quyết định:** `VERDICT: GIỮ` — lý do của bench: tổng n tăng 548 → 556, không có test xấu mới.
Lưu ý cho người dùng (không ảnh hưởng verdict): nếu cần ưu tiên tốc độ khi hòa WA, có thể giảm số cấu hình; đó là quyết định của người dùng.

**Kiểm tra thêm sau GIỮ (bản E004, 20:03 → 20:33):**
- `--set stress --time-limit 120`: tổng n 53 (bằng B0/E001), 8/8 hợp lệ, thời gian TB 78,0 / lớn nhất 83,4 s (< 120 s). Dòng cuối: `VERDICT: HOÀN TÁC` (lý do của bench: "không tốt hơn best (53 vs 53)"), nên `best_stress.json` giữ bản E001. Verdict này là của tầng stress (dùng để kiểm tra giờ), không phải tầng quyết định của E004 (fast), nên không hoàn tác code. Ghi nhận đã đo: các tiến bộ E002–E004 **không** tăng n ở 8 test nặng nhất (mỗi bộ 30–40 mảnh, chỉ 4–9 bộ).
- `--set extra`: 45/45 hợp lệ, tổng n 1364 (E001: 785, chủ yếu do `extra_026_single_piece_0` hết bị cắt giờ), thời gian lớn nhất 83,1 s, `VERDICT: GIỮ`, đã ghi `best_extra.json`. Tụt: `extra_035_needles_1` 14 → 13.

**Ý tưởng ứng viên:** _(suy luận; KHÔNG phải hướng đã chốt)_

| Ý tưởng | Bằng chứng ủng hộ | Tự tin |
|---|---|---|
| Đa dạng hóa multi-start bằng thứ khác ngoài số độ cao y (thứ tự mảnh, tập góc, tiêu chí chọn vị trí) | Max của 12 biến thể chỉ +8 bộ: các biến thể theo y quá giống nhau | thấp–vừa |
| Chuyển sang họ 1 hoặc 2 (lát cụm, tách chồng lấn) | Họ 3 (tinh chỉnh greedy) mỗi bước chỉ +1–2 %; hiệu suất ~70 % vẫn xa mức 85–90 % của tài liệu | vừa |

---

## E003 – Tăng số độ cao y bắt đầu 12 → 24  [GIỮ]  2026-12-14 19:14 → 19:19 (5 phút, gồm 6 phút bench chạy chồng)  token ~4 k (166 k → ~170 k)  commit 1392805 → (commit E003)

**Ý tưởng và giả thuyết:**
Nguồn: ý tưởng ứng viên của E002 (dùng thời gian thừa). Thấy hợp lý vì đã đo: thời gian lớn nhất chỉ 9,9 s/90 s, và thử tay ở E001 cho thấy 16 độ cao y cho thêm 1 bộ ở 1/3 file. Giả thuyết: lưới y mịn gấp đôi cho mỗi mảnh nhiều vị trí ứng viên hơn → tổng n tăng vài bộ, thời gian tăng ~2 lần nhưng vẫn xa hạn 90 s.
Phản biện: bố cục là greedy nên lưới mịn hơn không chắc tốt hơn ở mọi test (một lựa chọn "tốt hơn" cho mảnh này có thể làm hỏng chỗ cho mảnh sau).

**Thay đổi cụ thể:** `solver/solve.py`: `N_Y_STARTS = 24` (trước 12). Không đổi gì khác.

**Kết quả và phân tích:** `python bench.py --solver "python solver/solve.py"` (fast, 339 s).

| Chỉ số | Trước (E002) | Sau |
|---|---|---|
| Tổng n | 538 | **548** |
| Tổng WA (mm²) | 94 512 951 | 91 240 322 (hiệu suất TB ≈ 69,3 %) |
| Test hợp lệ | 33/33 | 33/33 |
| Thời gian TB / lớn nhất (s) | 5,1 / 9,9 | 8,6 / 16,4 |
| Test tệ đi | | set_000878: 13 → 12 |

11 test tăng n, 1 test giảm (đúng như phản biện: greedy không đơn điệu theo độ phân giải). Giả thuyết đúng ở mức "tăng nhỏ" (+1,9 % tổng n). Thời gian tăng ~1,7 lần.

**Quyết định:** `VERDICT: GIỮ` — lý do của bench: tổng n tăng 538 → 548, không có test xấu mới.

**Ý tưởng ứng viên:** _(suy luận; KHÔNG phải hướng đã chốt)_

| Ý tưởng | Bằng chứng ủng hộ | Tự tin |
|---|---|---|
| Multi-start: chạy vài cấu hình (vd số độ cao y khác nhau, thứ tự mảnh khác) trong ngân sách thời gian, giữ bố cục n lớn nhất | E002/E003: thay đổi nhỏ làm từng test lên/xuống ±1 bộ khác nhau (000026, 000878 tụt trong khi test khác tăng) → lấy max nhiều lần chạy sẽ ăn được phần "nhiễu" này; còn ~70 s thừa | vừa |
| Thêm góc 45°/nghiêng nhẹ | Chưa có bằng chứng đo; mảnh quần dài nên 45° có thể phí | thấp |

---

## E002 – Bắt đầu quét x từ chỗ lần quét trước dừng (tăng tốc)  [GIỮ]  2026-12-14 19:10 → 19:13 (3 phút + 4 phút bench)  token ~6 k (156 k → ~162 k)  commit b853cc3 → (commit E002)

**Ý tưởng và giả thuyết:**
Nguồn: profile ở E001 (set_000004: mỗi lần quét theo một độ cao y tốn ~19 lần kiểm tra va chạm, phần lớn là đi qua vùng đã xếp kín) và 4/33 test fast bị cắt ở hạn 90 s. Lý lẽ: solver chỉ *thêm* mảnh, nên vùng trống chỉ co lại; chỗ mà lần quét trước (cùng loại mảnh, cùng góc, cùng y) không tìm được thì lần này cũng không. Giả thuyết: bắt đầu quét từ chỗ cũ làm solver nhanh hơn nhiều lần mà bố cục gần như không đổi; tổng n tăng nhờ các test đang hết giờ được chạy xong.
Phản biện trước khi làm: phép quét là heuristic (nhảy qua hộp bao), không phải "trái nhất tuyệt đối", nên bắt đầu từ chỗ cũ có thể bỏ qua một lỗ mà quét từ 0 lẽ ra tìm thấy nhờ một chuỗi nhảy khác. Vì vậy có thể có test tụt n.

**Thay đổi cụ thể:** `solver/solve.py`, `Placer.scan_start` (dict khóa = (loại mảnh, góc, y)). `leftmost_x` bắt đầu từ giá trị lưu; tìm được thì lưu x tìm được; không tìm được thì lưu x bị chặn cuối cùng. Không đổi tham số nào khác.

**Kết quả và phân tích:** `python bench.py --solver "python solver/solve.py"` (fast, 216 s).

| Chỉ số | Trước (E001) | Sau |
|---|---|---|
| Tổng n | 513 | **538** |
| Tổng WA (mm²) | 100 182 176 | 94 512 951 |
| Test hợp lệ | 33/33 | 33/33 |
| Thời gian TB / lớn nhất (s) | 45,8 / 90,6 | **5,1 / 9,9** |
| Test tệ đi | | set_000026: 25 → 24 |

Theo từng test: 4 test hết giờ ở E001 đều tăng mạnh: set_000070 24→29, set_000335 19→27, set_000423 20→23, set_000881 20→29. set_000260 22→23, set_000026 25→24, các test khác giữ nguyên n. Giả thuyết đúng: nhanh ~9 lần, n tăng chủ yếu nhờ hết bị cắt giờ. Việc set_000026 giảm 1 bộ đúng như phản biện (bố cục hơi khác), nhưng chỉ ở 1/33 test.
Hệ quả quan trọng (đã đo): solver giờ chỉ dùng ~10 % ngân sách thời gian (lớn nhất 9,9 s / 90 s). Thời gian không còn là nút thắt ở tập fast; chất lượng (hiệu suất ~69 %) mới là nút thắt.

**Quyết định:** `VERDICT: GIỮ` — lý do của bench: tổng n tăng 513 → 538, không có test xấu mới.

**Ý tưởng ứng viên:** _(suy luận; KHÔNG phải hướng đã chốt)_

| Ý tưởng | Bằng chứng ủng hộ | Tự tin |
|---|---|---|
| Dùng ~80 s còn thừa: tìm kỹ hơn (thêm độ cao y, thêm góc) hoặc chạy nhiều lần với thứ tự/tham số khác rồi giữ bố cục có n lớn nhất (multi-start) | Thời gian lớn nhất chỉ 9,9 s/90 s. Multi-start không thể làm giảm n so với lần chạy đầu nếu lần đầu dùng đúng cấu hình hiện tại | vừa |

---

## E001 – Baseline B0: xếp từng bộ bằng bottom-left, 4 góc xoay  [GIỮ]  2026-12-14 18:12 → 18:55 (43 phút, chưa tính stress/extra)  token ~132 k (cả phần đọc tài liệu + viết solver; token đầu phiên không đo)  commit 5ac0394 → (commit E001)

**Ý tưởng và giả thuyết:**
Yêu cầu của người dùng: một baseline đơn giản, trung lập để làm thước đo. Không có giả thuyết cải tiến; mục tiêu là solver luôn hợp lệ, luôn trả kết quả trước 2 phút, và cho ra con số gốc.

**Thay đổi cụ thể:** tạo `solver/solve.py` (Python + numpy + shapely).
- Một bộ = danh sách mảnh (đã nhân `quantity`), xếp theo diện tích giảm dần.
- Xếp từng bộ một lên tấm 6000×1500. Với mỗi mảnh: thử 4 góc (0/90/180/270°) × 12 độ cao y bắt đầu (chia đều 0…W−h). Với mỗi (góc, y): quét x từ 0 sang phải; gặp va chạm thì nhảy tới ngay sau hộp bao của mảnh đang va chạm, rồi chia đôi (bisection) để lùi lại sát nhất. Chọn vị trí có **mép phải nhỏ nhất** (hòa thì y thấp hơn). Sau đó "trượt" xuống rồi sang trái (chia đôi, sai số 0,25 mm), lặp 2 lần.
- Va chạm = khoảng cách < 1,001 mm, đo bằng `shapely.dwithin` (vector chính xác), lọc trước bằng hộp bao (numpy). Hình tròn lưu bằng tâm + bán kính nên khoảng cách tới tròn là chính xác (không xấp xỉ đa giác).
- Một mảnh không đặt được: bỏ bộ dở dang, dừng. Hạn giờ cứng 90 s: hết giờ thì chỉ giữ các bộ đã đủ. Ghi ngay một output rỗng hợp lệ lúc khởi động (phòng solver chết giữa chừng).
- Lỗi đã sửa trong lúc làm: vòng quét x bị đứng yên khi khoảng cách tới mảnh khác đúng bằng 1,001 (sai số làm tròn), nên đã thêm bước tiến tối thiểu 0,25 mm.
- Tham số: 16 độ cao y cho n nhỉnh hơn ở 1/3 file thử tay nhưng chậm gấp ~2 lần; chọn 12 để đa số test xong trước hạn 90 s.

**Kết quả và phân tích:**
`python bench.py --solver "python solver/solve.py"` (tập `fast`, 33 test, 1559 s).

| Chỉ số | Trước | Sau |
|---|---|---|
| Tổng n | — | 513 (TB 15,55/test) |
| Tổng WA | — | 100 182 176 mm² (hiệu suất TB ≈ 66,3 %) |
| Test hợp lệ | — | 33/33 |
| Thời gian TB / lớn nhất (s) | — | 45,8 / 90,6 |
| Test tệ đi | — | — |

Đã đo: 4/33 test chạm hạn 90 s (set_000070, 000335, 000423, 000881), tức là các test này bị cắt vì hết giờ chứ chưa xếp xong; các test còn lại dừng vì có mảnh không xếp được nữa. min_gap = 1,001 mm ở các file thử tay (khe đúng mục tiêu).
Suy đoán (chưa đo): hiệu suất ~66 % thấp xa mức SOTA (~85–90 % cho rập quần), nên chất lượng là nút thắt chính; thời gian là nút thắt phụ ở các bộ nhiều mảnh.

**Stress** (`--set stress --time-limit 120`, 8 test nặng nhất, 254 s): tổng n = 53, 8/8 hợp lệ, thời gian TB 30,4 s / lớn nhất 46,9 s. Các test "nặng" này lại xong nhanh vì mỗi bộ rất lớn nên chỉ xếp được 4–9 bộ. Đã lưu `bench/best_stress.json`.

**Extra** (`--set extra`, 45 test tự tạo, 516 s): **45/45 hợp lệ**, tổng n = 785 (không so sánh điểm giữa các ý tưởng trên tập này). Hình tròn, 256 đỉnh, đỉnh thẳng hàng, mảnh như kim đều chạy được. Đáng chú ý:
- `extra_015_tiny_huge_2`: n = 0. Hai mảnh 950×3897 và 1002×3114 không xếp chung được với 4 góc vuông: chồng dọc thì cao 1952 > 1500, đặt ngang thì dài 7011 > 6000. Chưa biết góc nghiêng tự do có xếp được không (chưa đo).
- 3 test chạm/gần hạn giờ: `extra_026_single_piece_0` (n = 443, 90,5 s; bộ 1 mảnh nên số mảnh rất lớn), `extra_023_one_type_40_0` (90,4 s), `extra_038_mirror_pairs_1` (76,9 s).

**Quyết định:** `VERDICT: GIỮ` (lý do của bench: chưa có best, đây là mốc cơ sở) cho cả fast, stress và extra. Đã lưu `bench/best_fast.json`, `best_stress.json`, `best_extra.json`.

**Quan sát từ hình bố cục** (`tools/plot_layout.py`, set_000000, n = 24): mảnh nhỏ của các bộ sau đều dồn vào lỗ ở ~1000 mm đầu bên trái; phần bên phải chỉ có mảnh lớn, phần lớn bị xoay dọc (tiêu chí "mép phải nhỏ nhất" ưu tiên mảnh hẹp theo x) thành các cột, giữa các mảnh lớn có khe 30–80 mm bỏ trống. Đây là quan sát bằng mắt, chưa đo.

**Ý tưởng ứng viên:** _(suy luận của agent trong phiên này; KHÔNG phải đáp án hay hướng đã chốt)_

| Ý tưởng | Bằng chứng ủng hộ | Tự tin |
|---|---|---|
| Bắt đầu quét x từ kết quả lần trước của cùng (loại mảnh, góc, y): vùng khả thi chỉ co lại khi tấm đầy thêm, nên vị trí trái nhất chỉ dịch phải → tăng tốc mà gần như không đổi bố cục | Profile set_000004: ~19 lần thử va chạm cho mỗi lần quét, phần lớn là đi qua vùng đã xếp kín; 4/33 test fast chạm hạn 90 s | vừa (tốc độ), thấp (n tăng chỉ ở các test hết giờ) |
| Dùng thời gian tiết kiệm để tăng độ phân giải tìm kiếm (thêm độ cao y, thêm góc) | Thử tay: 16 độ cao y cho n 25 thay vì 24 ở set_000000, nhưng chậm gấp 2 lần | thấp–vừa |

---

## E000 – Mẫu (đừng sửa số liệu; chép khối này khi tạo thí nghiệm mới)  [GIỮ|HOÀN TÁC|ĐANG CHẠY]  YYYY-MM-DD HH:MM → HH:MM (N phút)  token ~N k (hoặc "không rõ")  commit abc → def

> Cách dùng: mã E tăng dần (E001, E002…). Đặt mục mới nhất ngay dưới đường kẻ này.
> Tiêu đề: ghi **giờ bắt đầu và token đầu ngay khi tạo mục** (trạng thái `ĐANG CHẠY`). Khi bench in VERDICT, điền ngay giờ kết thúc, thời lượng, **token đã dùng cho thí nghiệm này** (token cuối − token đầu; không đọc được thì ghi "không rõ"), trạng thái và commit.
> Nếu hoàn tác, vẫn giữ mục này: nó là bằng chứng "đã thử rồi".

**Ý tưởng và giả thuyết:**
Nguồn ý tưởng (mục paper, kết quả E00x, quan sát từ test nào, ý của người dùng, hay một "ý tưởng ứng viên" của agent trước, nếu vậy nói vì sao bạn thấy nó hợp lý chứ không chỉ vì nó được đề xuất). Giả thuyết viết thành một câu có thể sai: "Nếu làm X thì Y tăng vì Z." Nêu rõ chỉ số dự kiến thay đổi.

**Thay đổi cụ thể:**
File/hàm đã sửa, tham số đã đổi, thuật toán mới làm gì và gắn vào chỗ nào của solver. Đủ để người khác dựng lại mà không cần đọc diff.

**Kết quả và phân tích:**
Lệnh đã chạy (vd `python bench.py --solver "python solver/solve.py"`, tập `fast`).

| Chỉ số | Trước | Sau |
|---|---|---|
| Tổng n | | |
| Test hợp lệ | | |
| Thời gian TB / lớn nhất (s) | | |
| Test tệ đi (nếu có) | | |

Vì sao ra kết quả đó: cải thiện ở loại test nào, tệ đi ở loại nào, giả thuyết đúng hay sai. Phân biệt cái đã đo với cái suy đoán.

**Quyết định:** _(chỉ sự thật đo được)_
Chép nguyên dòng `VERDICT:` của `bench.py`, rồi lý do dựa trên số đo. Nếu HOÀN TÁC: ghi nguyên nhân đã xác định được bằng số đo (nếu chưa xác định được thì ghi "chưa rõ", không đoán).

**Ý tưởng ứng viên:** _(suy luận của agent trong phiên này; KHÔNG phải đáp án hay hướng đã chốt; hãy suy nghĩ trước rồi validate hoặc so sánh xem có better alternatives không, đừng làm theo mù quáng)_

| Ý tưởng | Bằng chứng ủng hộ (số liệu / mục paper / quan sát) | Tự tin (thấp/vừa/cao) |
|---|---|---|
| | | |

Hướng bạn cho là **không nên thử lại** (kèm bằng chứng): …
