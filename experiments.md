# Nhật ký thí nghiệm (phiên 4: lai tile + tách chồng lấn, thay đổi cấu trúc giai đoạn 2)

> Agent: đọc **khối Tóm tắt**, rồi mục thí nghiệm gần nhất (phần "Ý tưởng tiếp"). Luật đo: `docs/PROTOCOL.md`. Verdict lấy từ dòng `VERDICT:` của `bench.py`, không tự diễn giải lại.
> Mục thí nghiệm theo **Mẫu** ở cuối file. Viết ngắn, số liệu lấy từ `experiments/S4_Exxx/result_*.json`.
> Phiên 3 (S3_E001–S3_E002, bản tốt nhất S3_E002): `research/session3_experiments.md`, tóm tắt `research/session3_findings.md`. Khối tóm tắt dưới đây chỉ liệt kê thư mục `experiments/S4_*` (`python tools/exp_summary.py --all` để xem cả các phiên trước).

## Tóm tắt

<!-- SUMMARY:START -->
Mốc hiện tại (lần GIỮ gần nhất mỗi tầng): dev: S4_E008, điểm 0.7938; val: S4_E007, điểm 0.8179

| Mã | Tên | Tầng · effort | Verdict | Điểm TB (n/n_ub) | Δ so với mốc [CI95] | Hợp lệ | Commit |
|---|---|---|---|---|---|---|---|
| S4_E001 | 1b cot tuan hoan | dev · 0.1 | GIỮ | 0.7891 | +0.0081 [+0.0014, +0.0170] | 40/40 | 3fed113 |
| S4_E001_hard | S4_E001 hard | hard · 1 | ĐẠT | 0.7616 | +0.0028 [-0.0007, +0.0069] | 81/81 | a31af5b (dirty) |
| S4_E001_time | S4_E001 time | slowest_hard · 1 | KHÔNG ÁP DỤNG | 0.7611 | — | 10/10 | a31af5b (dirty) |
| S4_E001_val | 1b val e1 | val · 1 | GIỮ | 0.8160 | +0.0072 [+0.0031, +0.0121] | 100/100 | 3579db4 |
| S4_E002 | restart rounds | val · 1 | HOÀN TÁC | 0.8124 | -0.0028 [-0.0063, -0.0003] | 33/33 | 26d9dcb (dirty) |
| S4_E006 | 4 luong song song | dev · 0.1 | GIỮ | 0.7951 | +0.0060 [+0.0010, +0.0136] | 40/40 | 92d7629 |
| S4_E006 | 4 luong song song | hard · 1 | ĐẠT | 0.7660 | +0.0044 [+0.0011, +0.0087] | 81/81 | 92d7629 (dirty) |
| S4_E006 | 4 luong song song | val · 1 | HOÀN TÁC | 0.8173 | +0.0013 [-0.0010, +0.0037] | 100/100 | 92d7629 (dirty) |
| S4_E007 | 2 luong song song | val · 1 | GIỮ | 0.8179 | +0.0019 [+0.0005, +0.0037] | 100/100 | 998f975 |
| S4_E008 | coop threads T=4 | dev · 0.1 | GIỮ | 0.7938 | +0.0047 [+0.0003, +0.0120] | 40/40 | 2685af4 |
<!-- SUMMARY:END -->

- **Bản tốt nhất hiện tại:** S4_E008 (tag `S4_E008`, mã `d4e1d62`; mặc định 2 luồng): dev e0.1 0,7938 (4 luồng) · val e1.0 0,8179 (S4_E007, 2 luồng, mã giai đoạn 2 khác E008 khi T>1) · hard e1.0 0,7660 (S4_E006, 4 luồng độc lập) · holdout chưa chạy. Giả lập máy mạnh (40 file, e1.0, 4 luồng hợp tác) 0,8194 so với 0,8118 một luồng. val/hard/giờ thật/holdout của bản chốt chỉ chạy một lần ở cuối phiên. Đã dùng 10/15 suất (S4_E009, S4_E010 HOÀN TÁC).
- **Điểm xuất phát phiên:** S3_E002 (tag `S3_E002`, mã `da14106`), dev e0.1 0,7809 · val e1.0 0,8088 · hard e1.0 0,7588 · holdout 0,8094 · giờ thật lớn nhất 72,3 s (M2 phiên 3). Không chạy lại val/hard/holdout cho S3_E002.
- **Mốc so sánh:** `bench/baseline/dev_e0.1.json`, `val_e1.json`, `hard_e1.json` = S4_E001 (M1 phiên 4; val/hard chạy 3 luồng).
- **Ngân sách thời gian:** test chậm nhất một mình 73,3 s, còn ~47 s trước 120 s. Chạy 3 luồng thì CPU mỗi test tăng ~35 % (val: 30/100 test chạm hạn 100 s), nên điểm val/hard 3 luồng có thể hơi thấp hơn khi chạy thật. Thay đổi làm tăng giờ chạy phải đo lại giờ thật `--jobs 1`.

### Các hướng đã thử

| Mã | Tên | Verdict | Điểm TB dev trước → sau | Ghi chú 1 dòng |
|---|---|---|---|---|
| S4_E001 | Giai đoạn 1b: nén cột tuần hoàn | GIỮ | 0,7809 → 0,7891 | val 0,8088 → 0,8160 (16/84/0), hard ĐẠT 0,7616; thắng ở test bộ to |
| S4_E002 | Khởi động lại nhiều vòng (seed) | HOÀN TÁC | — (dev không đo được; val e1.0) | val dừng sớm 0/28/5, −0,0028; vòng ngắn mất chuỗi dài của giai đoạn 2 |
| S4_E003 | Giai đoạn 1c: ô tuần hoàn tự do dựng bằng sparrow (thay 1b) | HOÀN TÁC (sàng lọc) | — (không chạy dev) | sàng lọc 2150 → 2143/2135/2136/2142; mật độ ô 0,79–0,80 nhưng ô không khớp tấm |
| S4_E004 | Giai đoạn 1c khớp tấm (một cột, k theo đích n+1) | HOÀN TÁC (sàng lọc) | — (không chạy dev) | sàng lọc 2150 → 2146 (5/9), trần kết hợp với 1b +8; đóng hướng sau 2/3 lượt |
| S4_E005 | Giai đoạn 2: gỡ k bộ phải rồi chèn k+1 | HOÀN TÁC (sàng lọc) | — (không chạy dev) | sàng lọc 2150 → 2144 (gỡ 10 %) / 2141 (20 %); mất ở test giai đoạn 2 vốn thắng |
| S4_E006 | 4 luồng độc lập, lấy tốt nhất | GIỮ dev / HOÀN TÁC val | 0,7891 → 0,7951 | sàng lọc 2169; val e1.0 +0,0013 (85/100 chạm hạn trên laptop 4 nhân); hard ĐẠT +0,0044 |
| S4_E007 | Mặc định 2 luồng (an toàn thời gian) | GIỮ (val) | — (chạy thẳng val) | val e1.0 0,8160 → 0,8179 (7/93/0), 5/100 chạm hạn |
| S4_E008 | Luồng hợp tác (giai đoạn 2 theo vòng trên bố cục tốt nhất chung) | GIỮ (dev) | 0,7891 → 0,7938 | sàng lọc 2164 (≈ E006); giả lập e1.0 4 luồng hạn 1000 s: 722 → 729 (+0,0076) |
| S4_E009 | Giai đoạn 1: khối 2–3 lần cặp 180° | HOÀN TÁC (sàng lọc) | — (không chạy dev) | sàng lọc 2150 → 2148 (7/6); chẩn đoán: khớp tấm ≈ 0 mất, lưới +0,3 %, mật độ khối +1,5 % bị 1b/giai đoạn 2 hấp thụ |

### Không nên thử lại

(phiên 4, đo được) khởi động lại nhiều vòng theo seed (S4_E002); ô tuần hoàn dựng từ ngẫu nhiên rồi nén, thay 1b hoặc chia ngân sách với 1b, kể cả bản khớp tấm (S4_E003, S4_E004); gỡ k bộ bên phải rồi chèn lại k+1 ở giai đoạn 2 (S4_E005); khối nhiều bộ từ cặp 180° ở giai đoạn 1 (S4_E009); dò lưới (ax, bx) kỹ hơn (chẩn đoán S4_E009: +0,3 % mật độ); xoay tinh cục bộ; thu cột kiểu sparrow; nhiều cột hơn; giai đoạn 2 dạng dải; ô 2D cho khối nhiều hàng (mục "Sàng lọc sau S4_E001").
(từ phiên 3, đo được) chỉ tăng ngân sách giai đoạn 2; thu dần dải kiểu sparrow; chỉnh tham số tách nhỏ (kiểm poles trước, 20 lượt, CD 1 mẫu, giữ mảnh dở của lấp rìa); 16 góc xoay đều toàn cục. Chi tiết: `research/session3_experiments.md` mục "Sàng lọc sau S3_E002".

### Hướng đáng thử tiếp

(suy luận, sau phiên 4) thay cấu trúc giai đoạn 1: tìm khối/lưới bằng tách chồng lấn trên ô tuần hoàn tự do (không cắt từ tile); sparrow thuần toàn tấm cho test n_ub nhỏ; gỡ bớt bộ rồi tách lại cho test bộ to (chưa thử).

## Bước 0 (chuẩn bị phiên 4)

Ngày 2026-12-16, nhánh `research/s4-hybrid` tạo từ `73e8ffa` (đầu nhánh phiên 3, mã solver = S3_E002). Mốc `val_e1.json` chuyển sang kết quả M2 của S3_E002 (khác S3_E001 đúng một test, `set_000616`, bị cắt ở M1 do chạy 4 luồng).

**Chẩn đoán đầu phiên (đo được, `set_000943`, effort 0.1, seed 1):**
- Giai đoạn 2 không tiến: tổng phạt kẹt ~57 000 từ lượt 2, còn 27–68 mảnh chồng. Thêm cả một bộ (~5 % diện tích tấm) một lúc là bước quá lớn cho tách kiểu sparrow (sparrow mỗi lần chỉ thu 0,1 %).
- Mật độ theo tiền tố x của bố cục: 78 % ở phần lưới (0–5000 mm), 74,2 % toàn tấm; muốn 16 bộ cần ~79 % toàn tấm ⇒ chỉ vá rìa không đủ, phải tăng mật độ chính khối lát.
- Ý tưởng S4_E001 (giai đoạn 1b, `solver/src/pblock.rs`): cắt từ bố cục tile một **cột cao đúng W, tuần hoàn theo x** với chu kỳ P = ax của lưới; thu P từng bước 1 % → 0,1 %, tách chồng lấn có tính ảnh ±P; mỗi lần thành công lát cột lên tấm, lấp rìa, `offer`. Bản đầu tuần hoàn cả theo y bị loại (khối tràn mép trên/dưới tấm). Thăm dò: `set_000943` 15 → **16** với ngân sách 1b = 4·10⁸ work (~18 s), cột 52 mảnh thu 8,4 %. Biến `PB_WORK` chỉ để sàng lọc.

## Mốc

### M1 phiên 4 (giữa phiên, S4_E001, mã `8ba61c6`, effort 1.0, seed 1)

| Tầng | Trước (S3_E002) | S4_E001 | Ghép cặp | Verdict |
|---|---|---|---|---|
| val (100 test, 3 luồng) | 0,8088 | **0,8160** (tổng n 1952 → 1969) | +0,0072, CI95 [+0,0031; +0,0121], 16/84/0 | GIỮ |
| hard (81 test, 3 luồng) | 0,7588 | **0,7616** (81/81 hợp lệ) | +0,0028, CI95 [−0,0007; +0,0069], 5/75/1, 0 xấu mới | ĐẠT |
| giờ thật `--jobs 1` (10 test chậm nhất của hard) | lớn nhất 72,3 s | **lớn nhất 73,3 s** (`extra_018`), TB 67,4 s | | báo cáo |

Giờ chạy mỗi test:
- val, 3 luồng: giờ thật TB 92,2 s · lớn nhất 100,1 s / CPU TB 92,1 s · lớn nhất 100,0 s; **30 test chạm hạn 100 s**.
- hard, 3 luồng: giờ thật TB 74,4 s · lớn nhất 100,0 s / CPU TB 74,1 s · lớn nhất 100,0 s; 3 test chạm hạn (`tile_005_all_distinct_1`, `extra_017`, `extra_018`).
- một luồng (10 test): giờ thật TB 67,4 s · lớn nhất 73,3 s / CPU TB 67,3 s · lớn nhất 73,0 s; 0 chạm hạn.

Ghi chú:
- Đo được: cùng một lượng việc, CPU mỗi test khi chạy 3 luồng cao hơn chạy một mình ~35 % (vd `extra_018`: 100 s bị cắt so với 73 s). Các test chạm hạn ở val/hard bị cắt, nên điểm 3 luồng là cận dưới của điểm chạy một mình (suy luận).
- Test giảm duy nhất ở hard: `extra_001_circles_only_1` 12 → 11 (47 s CPU, không chạm hạn). Nghi do giai đoạn 2 giờ chia nửa số lượt bắt đầu từ bố cục tile và 1b lấy bớt ngân sách (suy luận, chưa đo).
- Lần chạy hard đầu bị dừng ở 43/81 vì máy sắp ngủ; số trên là lần chạy lại đầy đủ. Bench ghi `git_dirty` vì `main.rs` đang có biến thể chưa commit, nhưng binary đo là bản build `8ba61c6` (không build lại).
- Holdout chưa chạy: chỉ chạy một lần cho bản tốt nhất ở mốc cuối phiên.

### Sàng lọc sau S4_E001 (không tốn suất, không phải verdict)

40 file official chưa thuộc manifest nào (`out/s4/screen.py`, seed chọn file 31), effort 0.1, mã nền `8ba61c6`. Tổng n trên 40 file; "3 seed" là tổng của seed 1–3.

| Biến thể | Tổng n | S4_E001 cùng điều kiện | Kết luận |
|---|---|---|---|
| 1b xét 6 khối, bỏ cột trùng, cột thứ 3+ dùng ngân sách dư (1 seed) | 716 | 718 | nhiễu |
| Xoay lệch nhỏ ±1,5/3° khi tách (1b + giai đoạn 2), 1 seed | 716 | 718 | nhiễu |
| Xoay lệch nhỏ: 0° / ±1,2° / ±2,4,6° (3 seed) | 2148 / 2146 / 2147 | — | bằng nhau ⇒ không có tín hiệu |
| 1b thu cột kiểu cắt sparrow (đường cắt x ngẫu nhiên) thay co đều, 3 seed | 2151 | 2150 | nhiễu; mức thu TB 3,4 % so với 3,3 % |
| Ghép nhiều loại cột chưa nén (knapsack theo bề rộng), ước lượng | 685 | tile + rìa 685 (cuối 718) | không có tiềm năng, không viết mã |
| Giai đoạn 2 kiểu dải sparrow (giãn dải ×(n+1)/n, chèn bộ, thu về L từng 1 %), 3 seed | 2129 | 2150 | kém hơn ở e0.1 |
| như trên, effort 1.0 (4 luồng, 1 seed) | 722 | 722 | 2 tăng / 2 giảm |

Phát hiện (đo được):
- **Nhiễu sàng lọc lớn:** cùng mã, đổi seed thì 18/40 file dao động n ↔ n+1; tổng 40 file dao động ±2–3. Lấy tốt nhất của 11 lần chạy cho mỗi file được 725 so với ~716 một lần. Sàng lọc cần ≥ 3 seed.
- **Ngân sách gần bão hòa:** S4_E001 effort 1.0 được 722 so với ~717 ở effort 0.1 (TB 3 seed): ngân sách ×10 chỉ thêm ~5 bộ/40 file. (Lưu ý: chạy 4 luồng, 32/40 test chạm hạn 100 s, nên số e1.0 là cận dưới.)
- Ở effort 0.1, giai đoạn 2 chạy TB 1,05 lượt; 1b góp +20 bộ, giai đoạn 2 +13 bộ trên lấp rìa (685 → 718).
- Cột lớn (vd `set_000782`: 156 mảnh, P = 2521 mm) không thu nổi 1 % kể cả với ngân sách 1b ×10 (đến 1,2·10⁹ chỉ thu 0,12 %).

- **Sau S4_E002 — ô 2D cho khối nhiều hàng (S4_E003 dự kiến, không chạy bench):** khi khối có ≥ 2 hàng trong W, 1b nén một ô (chỉ các mảnh của khối, ảnh theo cả hai vector lưới, thu luân phiên x/y) thay vì cả cột. Đo được: `set_000782` ô 26 mảnh thu 2,0 % diện tích (cột 156 mảnh: 0 %), `set_000263` 3,0 % (cột: 0–1 %), nhưng n không đổi; sàng lọc 3 seed 2142 so với 2150, 0 tốt hơn / 8 kém hơn (ô 2D chiếm suất của cột nhỏ vốn thu 8–12 %). Loại; bản vá `out/s4/e003_cell2d.patch` (git-ignored).

## Kết luận phiên

> **Tạm chốt, đã mở lại (2026-12-16, quyết định của người dùng):** còn 13 suất và một hướng có cơ sở (dùng sparrow dựng khung khối + lưới), nên phiên 4 tiếp tục từ `S4_E003` theo quy trình nhanh (sàng lọc → dev; thorough chỉ cuối phiên; xem CLAUDE.md "Phiên 4 mở lại"). Holdout chưa chạy, để cuối phiên. Phần dưới là tổng kết ở thời điểm tạm chốt; cập nhật lại khi kết thúc thật.

Ngày 2026-12-16. Dùng **2/15 suất** (S4_E001 GIỮ, S4_E002 HOÀN TÁC) cùng 7 biến thể sàng lọc không tốn suất. Phiên dừng theo PROTOCOL mục 8, vì hết ý tưởng có bằng chứng: mọi biến thể sau S4_E001 đều nằm trong nhiễu hoặc kém hơn. Người dùng chọn chốt phiên.

- **Bản tốt nhất (thay S3_E002): S4_E001** (tag `S4_E001`, mã `8ba61c6`, tương đương HEAD `36ae9cb` sau revert). Số đo seed 1, 3 luồng:

  | Tầng | Effort | S3_E002 | S4_E001 |
  |---|---|---|---|
  | dev | 0.1 | 0,7809 | 0,7891 |
  | val | 1.0 | 0,8088 | 0,8160 |
  | hard | 1.0 | 0,7588 | 0,7616 (ĐẠT) |
  | holdout | 1.0 | 0,8094 | chưa chạy (bắt đầu ở M2 rồi dừng theo yêu cầu người dùng ở ~40/100 test, không ghi và không xem kết quả; suất holdout của S4_E001 còn nguyên) |

  Giờ thật một mình lớn nhất: 72,3 s ở S3_E002, **73,3 s** ở S4_E001.
- **Cái gì có tác dụng (đo được):** giai đoạn 1b nén cột tuần hoàn cắt từ bố cục tile.
  - Thắng nằm ở test bộ to, đúng chỗ giai đoạn 2 của phiên 3 yếu: val 16/84/0, layout `set_000707` 35 bộ, `set_000943` 15 → 16.
  - Cột ít mảnh thu nhiều: 8–12 % với 40–52 mảnh, 28 % với 8 mảnh. Cột nhiều hàng/nhiều mảnh gần như không thu (156 mảnh: 0 %).
- **Cái gì không có tác dụng (đo được):**
  - Khởi động lại nhiều vòng theo seed (S4_E002, val e1.0 0/28/5).
  - Năm biến thể sàng lọc (40 file, 3 seed), ±2–3 bộ quanh 2150, chưa phân biệt được với nhiễu:
    - xoay tinh cục bộ ±1,2–6°;
    - thu cột kiểu sparrow;
    - nhiều cột hơn;
    - ước lượng knapsack cột;
    - giai đoạn 2 dạng dải.
  - Ô 2D cho khối nhiều hàng: −8 bộ.
- **Bão hòa ngân sách (đo được):** ngân sách ×10 (effort 0.1 → 1.0) chỉ thêm ~5 bộ trên 40 file. Ở effort 0.1, 18/40 file dao động n ↔ n+1 theo seed. Tốt nhất của 11 lần chạy là 725, so với 718 của một lần.
- **Suy luận:** giới hạn hiện nằm ở **cấu trúc khối lát của giai đoạn 1**, gồm khối 1 bộ, cặp 180° và lưới 2 vector; giai đoạn 1b và 2 chỉ vá quanh nó. Bước tăng tiếp cần một cách dựng bố cục khác hẳn: tìm khối/lưới từ đầu bằng tách chồng lấn trên ô tuần hoàn tự do, hoặc sparrow thuần trên toàn tấm cho test n_ub nhỏ. Cả hai là thay đổi lớn và chưa có bằng chứng.
- **Holdout:** bắt đầu ở M2 rồi dừng theo yêu cầu người dùng (mức tăng < 1 %, holdout không đổi quyết định). Không có kết quả, không ai xem điểm từng test. Phiên sau dùng suất holdout này cho bản tốt nhất lúc đó.
- **Bài học quy trình (người dùng nhận xét):** phiên chỉ có 2 thí nghiệm nhưng tốn thời gian như 10, vì ~3 giờ máy dồn vào đo thorough effort 1.0 (M1 giữa phiên, val S4_E002, holdout) cho mức tăng < 1 %. Phiên sau:
  - thorough chỉ một lần cuối phiên;
  - vòng chính là sàng lọc 40 file → dev;
  - chỉ lên val khi tăng rõ;
  - kiểm dòng `effort` trong log.

  Chi tiết: `research/session4_findings.md` mục "Bài học quy trình".
- Chi tiết: `research/session4_findings.md`.

---

### Chẩn đoán trần bằng sparrow (không tính suất)

Ngày 16/12/2026. Chẩn đoán ngoại tuyến, **không** tính suất thí nghiệm, không phải solver nộp, không đổi verdict. Mục đích: biết sparrow gốc (MIT, jagua-rs MPL-2.0) có đạt mật độ 0,85 trên hình mảnh của đề không, trước khi chọn hướng mới.

**Cách đo (đo được).** `out/ext/to_sparrow.py` đổi test thành instance dải rộng, cao 1500, k bộ (demand = quantity × k), xoay liên tục, không lật, `min_item_separation` 1,0005. Sparrow 0.3.0 (`-s 1 --workers 4`, hạt 1, 2 lượt song song trên máy 8 nhân, chạy nền; giờ thật 122–129 s cho lượt 2' và 1202–1225 s cho lượt 20', gồm cả giai đoạn nén). L* = chiều dài dải sparrow trả về; mật độ = k·A_bộ/(L*·1500). Đã đổi cả 12 lời giải về `placements` và chạy `checker/checker.py` (đặt L = ceil(L*)+1): cả 12 đều VALID, đủ k bộ. Khe nhỏ nhất 1,0001–1,0009 mm; **một lời giải (set_000207, 2') có khe 0,99969 mm**, checker vẫn cho VALID nhờ ε nhưng dưới 1 mm (sparrow dùng f32, nên cần biên lớn hơn 1,0005 khi dùng thật). Một lần, một hạt: sai khác nhỏ giữa các test chưa phân biệt được với nhiễu hạt.

| test | n_ub | n S4_E001 | k = ceil(0,85·n_ub) | L*@2' | L*@20' | mật độ@2' | mật độ@20' | đạt 0,85 (L* ≤ 6000)? | n ước lượng trên 6000 @2' / @20' |
|---|---|---|---|---|---|---|---|---|---|
| set_000968 | 10 | 7 | 9 | 6818 | 6676 | 0,7875 | 0,8042 | không / không | 7 / 8 |
| set_000362 | 11 | 8 | 10 | 6347 | 6078 | 0,7879 | 0,8229 | không / không | 9 / 9 |
| set_000405 | 16 | 12 | 14 | 6612 | 6335 | 0,7886 | 0,8230 | không / không | 12 / 13 |
| set_000207 | 24 | 18 | 21 | 6720 | 6552 | 0,7806 | 0,8006 | không / không | 18 / 19 |
| set_000250 | 42 | 32 | 36 | 6419 | 6164 | 0,8010 | 0,8342 | không / không | 33 / 35 |
| set_000284 | 28 | 22 | 24 | 6396 | 6275 | 0,7805 | 0,7956 | không / không | 22 / 22 |

(Ước lượng n = floor(9e6·mật độ/A_bộ) giả định mật độ đo ở k bộ giữ nguyên ở số bộ khác — **suy luận**, không đo.) Điểm n/n_ub nếu lấy ước lượng: @20' ≈ 0,807 TB 6 test (S4_E001 trên cùng 6 test: 0,746); @2' ≈ 0,765.

**Kết luận.** Không test nào đạt 0,85 ở cả 2' lẫn 20' (mật độ tốt nhất 0,834 ở set_000250@20'; còn lại 0,796–0,823; ở 2' chỉ 0,78–0,80). Sparrow thuần ở 20' hơn S4_E001 khoảng +0,06 điểm n/n_ub trên 6 test này, nhưng ở 2' (giới hạn của đề) chỉ hơn khoảng +0,02 (0,765 so với 0,746, trong nhiễu một hạt). Vậy trần thực tế của sparrow trên hình mảnh này ≈ 0,80–0,83, thấp hơn mục tiêu 0,85 và thấp hơn 78–93 % công bố ở phần thấp; muốn trên 0,85 cần cấu trúc tuần hoàn (tile) thắng được sparrow, không chỉ chạy sparrow lâu hơn. Mã và log: `out/ext/` (git-ignored).

### So sánh với sparrow 2 phút trên val (không tính suất)

Ngày 17/12/2026. Chẩn đoán ngoại tuyến, không tính suất, không sửa solver, không chạy val/hard/holdout. Cùng công cụ và cấu hình như mục trên (`out/ext/to_sparrow.py`; sparrow 0.3.0, dải cao 1500, xoay liên tục, không lật, khe 1,0005, `-s 1 --workers 4`, 120 s, chạy tuần tự một mình trên máy 8 nhân).

#### Phần A: 14 test val, k = n(S4_E007) + 1

**Chọn test.** Từ `experiments/S4_E007/result_val.json` (val, e1.0, 2 luồng, 0,8181): 5 test điểm 0,795–0,818 (khó: 870, 266, 718, 832, 864) + set_000185 (0,818, xếp vào "khó" vì < 0,82), 4 test 0,824–0,837 (trung bình: 332, 497, 716, 908), 4 test ≥ 0,857 (dễ: 230, 108, 034, 749). Trải n_ub từ 7 đến 43 trong từng nhóm; bỏ test < 0,75 theo yêu cầu. Gộp với 6 test dev khó đã đo ở mục trên (k = ceil(0,85·n_ub); không chạy lại), thành 20 test. L* ≤ 6000 nghĩa là sparrow xếp được n+1 bộ.

**Kết quả đo được:** chỉ **1/14** test val có L* ≤ 6000 ở k = n+1: set_000266 (L* = 5872, mật độ 0,8307; n mình 16, sparrow ≥ 17). Thử k = 18 cho set_000266: L* = 6150 (mật độ 0,8398), không đạt, nên sparrow 17 bộ, bằng n+1. set_000870 suýt đạt (L* = 6017). 13/14 test sparrow 2' **không** xếp nổi n+1 bộ. Cả 14 lời giải (và lượt k = 18) qua `checker/` đều VALID, khe nhỏ nhất 1,0001–1,0007 mm.

**Bảng gộp 20 test** (điểm = n/n_ub). "Mình" = S4_E007 val e1.0 2 luồng ~80 s thật; với 6 test dev, "mình" = S4_E001 dev e0.1, kèm cột mình e1.0 1 luồng chạy ở Phần B (S4_E008 binary, ~60 s). "Sparrow 2'" = floor(9e6·mật độ/A_bộ) với mật độ đo ở k bộ: **suy luận**, không đo ở n; với test val k = n+1 mà không đạt thì số này ≈ ≤ n.

| test | tập | n_ub | n mình (điểm) | n mình e1.0 1 luồng | k | L*@2' | mật độ | n sparrow ước (điểm) | sparrow − mình | nhóm |
|---|---|---|---|---|---|---|---|---|---|---|
| set_000968 | dev | 10 | 7 (0.700) | 7 (0.700) | 9 | 6818 | 0.7875 | 7 (0.700) | +0.000 | khó |
| set_000362 | dev | 11 | 8 (0.727) | 9 (0.818) | 10 | 6347 | 0.7879 | 9 (0.818) | +0.091 | khó |
| set_000405 | dev | 16 | 12 (0.750) | 13 (0.812) | 14 | 6612 | 0.7886 | 12 (0.750) | +0.000 | khó |
| set_000207 | dev | 24 | 18 (0.750) | 18 (0.750) | 21 | 6720 | 0.7806 | 18 (0.750) | +0.000 | khó |
| set_000250 | dev | 42 | 32 (0.762) | 34 (0.810) | 36 | 6419 | 0.8010 | 33 (0.786) | +0.024 | khó |
| set_000284 | dev | 28 | 22 (0.786) | 23 (0.821) | 24 | 6396 | 0.7805 | 22 (0.786) | +0.000 | khó |
| set_000870 | val | 39 | 31 (0.795) | — | 32 | 6017 | 0.8165 | 31 (0.795) | +0.000 | khó |
| set_000266 | val | 20 | 16 (0.800) | — | 17 | 5872 | 0.8307 | 17 (0.850) | +0.050 | khó |
| set_000718 | val | 15 | 12 (0.800) | — | 13 | 6326 | 0.7896 | 12 (0.800) | +0.000 | khó |
| set_000832 | val | 30 | 24 (0.800) | — | 25 | 6216 | 0.7973 | 24 (0.800) | +0.000 | khó |
| set_000864 | val | 10 | 8 (0.800) | — | 9 | 6192 | 0.8212 | 8 (0.800) | +0.000 | khó |
| set_000185 | val | 11 | 9 (0.818) | — | 10 | 6435 | 0.8016 | 9 (0.818) | +0.000 | khó |
| set_000332 | val | 17 | 14 (0.824) | — | 15 | 6313 | 0.7985 | 14 (0.824) | +0.000 | trung bình |
| set_000497 | val | 23 | 19 (0.826) | — | 20 | 6192 | 0.8214 | 19 (0.826) | +0.000 | trung bình |
| set_000716 | val | 35 | 29 (0.829) | — | 30 | 6270 | 0.8122 | 28 (0.800) | -0.029 | trung bình |
| set_000908 | val | 43 | 36 (0.837) | — | 37 | 6271 | 0.8168 | 35 (0.814) | -0.023 | trung bình |
| set_000108 | val | 14 | 12 (0.857) | — | 13 | 6515 | 0.8157 | 11 (0.786) | -0.071 | dễ |
| set_000230 | val | 7 | 6 (0.857) | — | 7 | 6628 | 0.8295 | 6 (0.857) | +0.000 | dễ |
| set_000749 | val | 42 | 36 (0.857) | — | 37 | 6430 | 0.8086 | 34 (0.810) | -0.048 | dễ |
| set_000034 | val | 22 | 19 (0.864) | — | 20 | 6356 | 0.8251 | 18 (0.818) | -0.045 | dễ |

**Trung bình theo nhóm (điểm n/n_ub, "mình" theo cột điểm trong bảng):**

| nhóm | số test | mình | sparrow 2' (ước) | chênh | mật độ sparrow TB |
|---|---|---|---|---|---|
| khó (< 0,82) | 12 | 0,7740 | 0,7877 | +0,0137 | 0,7986 |
| trung bình (0,82–0,85) | 4 | 0,8288 | 0,8159 | −0,0130 | 0,8122 |
| dễ (≥ 0,85) | 4 | 0,8588 | 0,8176 | −0,0411 | 0,8197 |
| cả 20 | 20 | 0,8019 | 0,7993 | −0,0026 | 0,8055 |

Nhóm khó nếu thay 6 test dev bằng mình e1.0 1 luồng: mình 0.7937 so với sparrow 0.7877 (chênh -0.0060), tức **hết lợi thế** của sparrow. Lưu ý công bằng: sparrow dùng 4 luồng × 120 s, mình 1–2 luồng, 60–100 s; một hạt mỗi test; khác biệt ±0,01 chưa phân biệt được với nhiễu.

**Nhận xét.** (1) Sparrow 2' ngang mình về trung bình (−0,003 trên 20 test); nó chỉ thắng rõ ở một test val (266) và ở set_000362 (dev). (2) Sparrow gần như phẳng: mật độ 0,79–0,83 bất kể test, nên thắng ở test mình yếu (nhóm khó, mình ~0,77) và thua ở test mình mạnh (nhóm dễ, mình 0,859 vs sparrow 0,818). (3) Chênh ở test dễ cho thấy khối lát tuần hoàn của mình đạt mật độ mà sparrow 2' không với tới; ở test khó mình chỉ cần thêm ~ +0,01–0,03.

#### Phần B: sparrow xếp thế nào trên 6 test khó

File: `experiments/diag_sparrow/` — `sparrow_<test>_{2m,20m}.json` (placements, set_id gán tạm theo thứ tự nên màu trong hình KHÔNG phải bộ), `mine_<test>.json` (`tile_solver.exe --effort 1.0 --seed 1 --threads 1`, giờ thật 54–72 s, n = 7, 9, 13, 18, 34, 23, đều VALID), hình `mine_*.png`, `sparrow_2m_*.png`, `sparrow_20m_*.png` (`tools/plot_layout.py`), số liệu `analysis.json` (`out/ext/analyze.py`, git-ignored; cửa sổ 300 mm × 1500 trượt bước 150 mm, shapely).

| chỉ số (TB 6 test) | mình | sparrow 2' | sparrow 20' |
|---|---|---|---|
| mảnh ở 0/90/180/270 (±1°) | 58 % | 20 % | 20 % |
| mảnh ở góc "lẻ" | 42 % | 80 % | 80 % |
| mảnh có đối tác 180° cùng loại (±2°) | 65 % | 51 % | 52 % |
| (mốc ngẫu nhiên đều, cùng số mảnh mỗi loại) | — | 18–43 % (TB 31 %) | cùng |
| số góc khác nhau (ô 2°) mỗi loại mảnh | 4,0 | 24,3 | 25,7 |
| mảnh lọt ≥ 50 % vào bao lồi mảnh lớn hơn khác, không chạm | 3,9 % | 3,2 % | 4,4 % |
| mật độ cửa sổ 300 mm: TB | 0,779 | 0,790 | 0,815 |
| mật độ cửa sổ: nhỏ nhất | 0,66 | 0,72 | 0,76 |
| độ lệch chuẩn mật độ cửa sổ | 0,040 | 0,025 | 0,020 |

(Số liệu từng test ở `analysis.json`; các trung bình này tôi tính từ đó. Ghi chú: "góc lẻ" của mình gồm 4 hướng theo hộp bao nhỏ nhất.)

**3 điều sparrow làm mà mình không làm** (đo được = từ bảng/hình; suy luận = giải thích):
1. **Không có đơn vị lặp.** Gần như mỗi mảnh có một góc riêng (24–26 góc khác nhau cho mỗi loại, so với 4 của mình) và các loại mảnh trộn lẫn khắp dải, không theo bộ (hình `sparrow_20m_968.png` so với `mine_968.png`: mình là n bản sao y hệt của một khối, mỗi bản trong bề ngang ~6000/n kèm khoảng trống đều ở rìa khối). Đo được. Suy luận: không bị ràng buộc "n bộ nguyên khối", sparrow không chịu lãng phí lượng tử ở rìa khối và ở cuối dải; ở set_000968 mình dùng 5925/6000 mm nhưng mật độ cửa sổ TB chỉ 0,709 (thấp nhất 0,583), sparrow 20' 0,807.
2. **Xoay liên tục thật sự, lệch nhẹ khỏi 4 trục.** 80 % mảnh ở góc lẻ, nhưng góc không đều: histogram ô 30° (set_000968 và 250 ở 20') dồn vào các ô quanh 0/90/180/270 (lệch ≤ 30°), rất ít ở hướng chéo 30–60°. Tức là sparrow chủ yếu "nghiêng vài độ đến vài chục độ" quanh hướng trục để vừa khe giữa các mảnh; mình chỉ có 8 hướng và cả khối dùng cùng một góc. Đo được (phân bố góc). Suy luận: đây là nguồn chính của mật độ cục bộ đều (độ lệch chuẩn 0,02 so với 0,04, mật độ nhỏ nhất 0,77 so với 0,66).
3. **Mảnh nhỏ lấp mọi khe, không riêng hõm lồi.** Hình cho thấy mảnh nhỏ nằm rải rác trong các kẽ giữa mảnh lớn (không phải lọt vào bao lồi: chỉ 3–5 % mảnh lọt ≥ 50 % vào bao lồi mảnh khác, ngang mình 4 %). Cơ chế tách chồng lấn cho phép chúng len vào các khe hở nhỏ; phần lớn gain ở 20' so với 2' (mật độ +0,026) có lẽ đến từ đây. Đo được (hình, tỉ lệ lọt hõm ≈ mình); gán nguyên nhân là suy luận.

Điều mình làm mà sparrow không: **tuần hoàn**. Khối lặp lát kín giúp ở test dễ (nhóm dễ mình hơn sparrow 2' +0,04, **suy luận** từ mật độ) và ở set_000405/250/284 mật độ cửa sổ TB của mình (0,807/0,825/0,799) ngang hoặc hơn sparrow 2' (0,788/0,804/0,785). Mật độ cửa sổ của mình dao động mạnh hơn (độ lệch chuẩn 0,04 so với 0,02; nhỏ nhất 0,66), tức chỗ yếu nằm ở một số vùng (rìa khối, đầu/cuối dải, test n_ub nhỏ), không phải toàn dải; đây là suy luận từ số đo, chưa xem từng vùng.

Kết luận ngắn: ở đúng ngân sách 2', mình ngang sparrow (−0,003 trên 20 test; hết lợi thế ở nhóm khó khi so với mình e1.0); 20' của sparrow (0,80–0,834) cũng chưa chạm 0,85. Muốn trên ~0,83 cần kết hợp: lõi tuần hoàn của mình + giải quyết rìa/vết nối bằng tách chồng lấn xoay liên tục (giai đoạn 2 đã làm một phần).

#### Phần C: chỗ mất mật độ của mình nằm ở đâu (17/12/2026, không tính suất)

Đo bằng `out/ext/waste.py` (git-ignored; số liệu `experiments/diag_sparrow/waste.json`) trên 6 bố cục khó: mình (e1.0, 1 luồng, tấm 6000) và sparrow 2'/20' (tấm đúng L*). "Trống" = tấm trừ các mảnh nở thêm 0,5 mm (nửa khe), tính trong đoạn x ≤ mảnh phải nhất. "Khe ≥ w" = phần diện tích trống còn lại sau phép mở hình thái (xói rồi nở) với bán kính w/2, tức nằm trong vùng trống rộng ít nhất w mm. Một lần chạy mỗi cấu hình, một hạt.

| test | n mình / sparrow 2' ước | % trống trong vùng dùng: mình / sp2' / sp20' | % phần trống nằm trong khe ≥ 50 mm: mình / sp2' / sp20' | trong khe ≥ 100 mm: mình / sp2' |
|---|---|---|---|---|
| 968 | 7 / 7 | 28,7 / 20,3 / 18,6 | 61 / 23 / 16 | 23 / 0 |
| 362 | 9 / 9 | 21,9 / 19,9 / 16,4 | 34 / 22 / 10 | 2 / 0 |
| 405 | 13 / 12 | 18,0 / 19,8 / 16,3 | 9 / 14 / 4 | 0 / 0 |
| 207 | 18 / 18 | 23,3 / 20,6 / 18,6 | 44 / 25 / 18 | 2 / 0 |
| 250 | 34 / 33 | 17,3 / 18,1 / 14,7 | 14 / 2 / 0 | 10 / 0 |
| 284 | 23 / 22 | 19,0 / 20,7 / 19,2 | 9 / 17 / 13 | 0 / 0 |

Đo được:
1. **Lỗ hổng rộng, không phải rìa.** Ở các test mình yếu (968, 362, 207) phần trống của mình dồn vào khe rộng: 61/34/44 % nằm trong khe ≥ 50 mm, so với 22–25 % của sparrow 2' và 10–18 % của sparrow 20'. Ở 968 còn 23 % phần trống nằm trong khe ≥ 100 mm (sparrow: 0 %). Đó là các khoảng trống lớn giữa các bản sao khối trong hình `mine_968.png`.
2. **Không phải đuôi dải.** Phần tấm trống sau mảnh phải nhất chỉ 0–2,4 % tấm (968: 1,2 %, 362: 2,4 %, 207: 0,6 %, còn lại 0).
3. **Không phải mép trên/dưới hay hai đầu.** Dải 100 mm sát mép trống 2,3–5,1 % tấm và hai đầu 300 mm trống 1,4–3,6 % tấm, mức ngang sparrow (2,6–4,1 % và 1,2–2,2 %). Ngoại lệ nhỏ: set_000250, hai đầu 3,6 % so với 1,6 %.
4. Ở các test mình ngang hoặc hơn sparrow 2' (405, 250, 284) phần trống của mình ngang sparrow và ít khe rộng hơn hoặc bằng; sparrow 20' vẫn trống ít hơn 2–4 điểm %.

Suy luận (chưa kiểm bằng thí nghiệm): ở test mình yếu, mất mật độ do **khe rộng bên trong khối/giữa các khối** mà giai đoạn 1b/2 chưa lấp được, vì mảnh còn lại không vừa chính các khe đó mà không phải dịch cả khối. Ở 968, khe ≥ 50 mm chiếm khoảng 17,5 % vùng dùng ≈ 1,7 bộ; nếu lấp được chỉ một nửa thì tăng ~1 bộ (so với thiếu 3 bộ tới n_ub). Hướng thử, nếu muốn dùng suất: lấp/đẩy các khe rộng (ví dụ phát hiện khe ≥ 50 mm rồi cho giai đoạn 2 xoay/dịch cục bộ các mảnh nhỏ vào đó, hoặc xếp lại khối ngay hai bên khe), thay vì chỉnh khung tile. Không phải "sửa rìa/đầu cuối dải".

## Thử sau khảo sát tài liệu (không tính suất): ứng viên B, nhiễu "đổi chỗ 2 mảnh lớn" giữa các lượt tách · bỏ ở sàng lọc

Nguồn: `research/literature_candidates.md` mục 2.B (quản lý quần thể của sparrow). Ứng viên A (nén dần n+1 theo chiều dài) không thử lại vì đã đo hai lần: phiên 3 "thu dần dải" 708 so với 712, phiên 4 "giai đoạn 2 dạng dải" 2129 so với 2150. Phần pool/khởi động lại của B trùng S4_E002 và S4_E008. Phần còn mới chỉ là phép nhiễu.

- **Giả thuyết:** trong giai đoạn 2 (`separate(3, 50)`), khi một lượt tách thất bại, bản cũ khôi phục bố cục tốt nhất rồi bắt đầu lượt sau từ đúng chỗ đó, chỉ khác trọng số GLS. Nếu trước lượt sau đổi tâm một mảnh đang chồng (chọn theo diện tích) với một mảnh khác loại có diện tích trong [0,5; 2] lần (giữ hướng, rồi dò cục bộ 25 mẫu cho mỗi mảnh), thì tô-pô bố cục thay đổi và có thể thoát cực tiểu, giúp tách được bộ n+1. Lý do có thể sai: cùng họ với khởi động lại (đã thua); nếu bồn hút lớn thì đổi 2 mảnh sẽ quay về đúng bồn cũ.
- **Dự đoán / điều kiện hủy:** +0 đến +5 bộ trên 40 file. Bỏ nếu < +10 (ngưỡng lên dev/val).
- **Đo** (sàng lọc 40 file, e0.1, cùng file chạy, bật bằng `SEP_SWAP=1`; mã nền S4_E008 `bdd7756`, mặc định 2 luồng, 7 tiến trình song song):

| Seed | Nền | B | Khác biệt |
|---|---|---|---|
| 1 | 721 | 721 | 0 |
| 2 | 719 | 718 | −1 (`set_000263` 22 → 21) |
| 3 | 721 | 720 | −1 (`set_000345` 23 → 22) |
| **Tổng** | **2161** | **2159** | **−2; 0 tăng / 2 giảm** |

Giờ chạy mỗi test (CPU, song song 7 tiến trình): lớn nhất 59,1–59,3 s ở cả hai bản. Smoke B: 8/8 hợp lệ qua checker, ĐẠT.

Kết luận: nằm trong nhiễu, không file nào tăng, nên bỏ. Mã đã gỡ (bản vá lưu ở `out/s4/b_swap.diff`, git-ignored). Đến đây mọi ứng viên có hạng trong `research/literature_candidates.md` đều đã được đo hoặc tài liệu tự xếp ≈ 0 (C, D, E). Kết luận "chạm trần ở 2 phút" của phiên 4 vẫn đứng.

## Đo bão hòa theo ngân sách: effort 2.0 (17/12/2026, không tính suất)

Câu hỏi: tăng tốc lõi (kiểm va chạm) hay dùng hết thời gian thừa có đáng không? Cả hai tương đương với tăng lượng việc. Đo: 40 file sàng lọc, bản S4_E008, 1 luồng, seed 1, hạn 1000 s (chỉ lượng việc giới hạn), jobs 4. Số thô `experiments/S4_E008/sim_e2_t1_deadline1000.json`.

| Ngân sách | Tổng bộ | Điểm TB | CPU TB · lớn nhất |
|---|---|---|---|
| effort 0.1 (3 seed TB) | ~717 | — | — |
| effort 1.0 (`base_e1_t1.json`, jobs 7, hạn 100 s) | 722 | 0,8118 | 99,1 · 100,0 s (phần lớn chạm hạn do 7 việc trên 4 nhân) |
| effort 2.0 | **726 (+4)** | **0,8152 (+0,0034)** | 288,6 · 360,7 s (jobs 4) |

4 file tăng 1 bộ (`set_000671`, `000674`, `000993`, `000996`), 0 file giảm. Kết luận (đo được): gấp đôi lượng việc (và bỏ giới hạn giờ) chỉ thêm 4 bộ / 40 file (+0,34 %). Nền e1.0 đã bị cắt giờ, nên +4 có thể đã gồm phần do bỏ giới hạn giờ. Effort 2.0 cũng không vừa 2 phút: test chậm nhất e1.0 chạy một mình mất 73 s, nên e2.0 sẽ khoảng 150 s (suy luận). Suy luận: tăng tốc lõi ×2 cho lợi ích cỡ này (+0,2–0,4 %); không đáng rủi ro sửa phần kiểm hợp lệ. Lợi ích của nhiều nhân (4 luồng hợp tác: +0,76 %) lớn gấp đôi lợi ích của gấp đôi lượng việc trên 1 luồng, vì các luồng thử nhiều hướng khác nhau cùng lúc.

## Thử sau S4_E010 (không tính suất): xếp tự do từ tấm trống (không tile) · bỏ trước sàng lọc

Giả thuyết (hướng phụ phiên 4): với n_ub nhỏ, giai đoạn 2 xếp từ tấm trống, thêm dần từng bộ bằng chèn và tách (kiểu sparrow), có thể vượt số bộ của tile. Lý do có thể sai: bộ tách của mình yếu hơn sparrow; sparrow 2' cũng chỉ ngang mình.

Đo (e0.1 và e0.5, seed 1, 1 luồng; n cuối của cách cũ so với n cao nhất xếp từ tấm trống, cùng ngân sách):

| Test | e0.1 cũ / trống | e0.5 cũ / trống |
|---|---|---|
| set_000968 (n_ub 10) | 7 / 7 | 7 / 7 |
| set_000362 | 8 / 8 | 9 / 9 |
| set_000350 (n_ub 12) | 9 / 9 | 9 / 9 |
| set_000791 (n_ub 8) | 6 / 6 | 6 / 6 |

Kết luận: hai cách độc lập (tile + tách, và tách từ tấm trống) dừng ở **cùng n** trên cả 4 test, ở cả hai mức ngân sách; sparrow 2' cũng ngang. Danh mục lời giải không thêm gì, nên không chạy sàng lọc; mã đã gỡ. Suy luận: với test n_ub nhỏ, n hiện tại có lẽ gần giới hạn của các phương pháp tách chồng lấn trong 2 phút; muốn tăng cần thêm thời gian hoặc luồng (sparrow 20' hơn 2–4 % trên test khó).

## S4_E010 · Giai đoạn 2: thêm hướng lệch trục (±d quanh 0/90/180/270°) như sparrow · HOÀN TÁC (loại ở sàng lọc)

- **Giả thuyết:** sparrow (chẩn đoán 17/12) dùng ~25 góc mỗi loại mảnh, 80 % lệch trục ≤ 30°, nên mật độ cục bộ đều hơn (vùng thưa nhất 0,76 so với 0,66 của mình). Cho giai đoạn 2 (chèn và tách) thêm 8·k hướng lệch trục thì tách được bộ n+1 nhiều hơn. Giai đoạn 1 và 1b giữ nguyên (Prob nhân bản, thêm form; chỉ số r cũ không đổi). Mẫu toàn tấm chọn hướng lệch trục với xác suất p, mẫu cục bộ giữ cách cũ.
- **Lý do có thể sai:** trong bố cục tile, khe trống có dạng của mảnh đặt theo trục; nhiều lựa chọn hơn thì cùng ngân sách mỗi lựa chọn được thử ít hơn. "Xoay tinh ±1,2–6°" (phiên 4) đã nằm trong nhiễu.
- **Dự đoán / điều kiện hủy:** sàng lọc ≥ 2156; hủy nếu ≤ 2152.
- **Thử nhanh (dev, e0.1, seed 1, 1 luồng; phạt chồng nhỏ nhất ở giai đoạn 2, 968/207/362):** cách cũ 116 k / 45,5 k / 1,5 k. Mọi hướng (p = 1), ±5/15/30°: 216 k / 81,5 k / 3,9 k (tệ hơn cả ba). p = 0,2, ±5/15/30°: 168 k / 75,5 k / 0,86 k. p = 0,2, ±3/8°: 153 k / 45,9 k / 0,98 k. Chỉ 362 tốt hơn.
- **Sàng lọc** (40 file, e0.1, 1 luồng, 3 seed; mã chưa commit trước khi chạy, diff ở `experiments/S4_E010/offaxis.diff`):

| Biến thể | Tổng n (nền 2150) | Lên/xuống | CPU lớn nhất |
|---|---|---|---|
| a1: ±5/15/30°, p = 0,2 | 2145 (−5) | 2/3 | 28,9 s |
| a2: ±3/8°, p = 0,2 | 2151 (+1) | 4/4 | 27,4 s |

- Giờ chạy mỗi test: CPU lớn nhất 27–29 s, 1 luồng, jobs 7 (giờ thật không ghi trong sàng lọc).
- **Verdict: HOÀN TÁC** (cả hai ≤ 2152). Không chạy dev. Dữ liệu `experiments/S4_E010/screen_*.json`.
- **Bài học:** lợi thế xoay tự do của sparrow không chuyển được sang bố cục tile. Thêm hướng chỉ làm loãng mẫu; ba lần thử xoay (±1,2–6°, ±3/8°, ±5–30°) đều trong nhiễu. Không nên thử lại hướng lệch trục trên nền tile.

## Thử trước S4_E010 (không tính suất): gỡ và xếp lại trong cửa sổ trống nhất · bỏ trước sàng lọc

Giả thuyết: phần trống nằm trong khe rộng ≥ 50 mm (chẩn đoán 17/12), nên ở giai đoạn 2 gỡ mọi mảnh có tâm trong cửa sổ ít dày nhất rồi chèn lại cùng bộ n+1, mẫu toàn tấm chỉ trong cửa sổ, sẽ tăng tỉ lệ tách được n+1. Lý do có thể sai: phần trống rải khắp tấm; xếp lại cục bộ bằng tách chồng lấn kém dày hơn lát tile. Biến thể gần với S4_E005 (gỡ k bộ bên phải), khác ở chỗ chọn cửa sổ theo độ trống.

Đo (dev, e0.1, seed 1, 1 luồng, mọi lần thử dùng cửa sổ; tổng phạt chồng lấn nhỏ nhất của giai đoạn 2, càng nhỏ càng gần n+1):

| Test | Cách cũ (toàn tấm) | Cửa sổ, gỡ, rộng chứa 2,5 bộ trống | Cửa sổ, không gỡ, 1 bộ |
|---|---|---|---|
| set_000968 | 116 k (30 mảnh chồng) | 210 k (79) | 318 k (59), rộng 1,5 bộ |
| set_000207 | 45,5 k (67) | 132 k (93) | 158 k (90) |
| set_000362 | 1,5 k (16) | 6,1 k (38) | 109 k (80) |

Cửa sổ rộng 2 bộ (theo diện tích bộ) còn tệ hơn: 372 k ở 968, vì cửa sổ không đủ diện tích chứa phần gỡ ra cộng bộ mới. Kết luận: mọi biến thể chồng lấn gấp 2–4 lần cách cũ trên cả 3 test, nên không chạy sàng lọc; mã đã gỡ. Phần trống của bố cục tile rải đều, chèn bộ n+1 cần dồn toàn tấm; cục bộ hóa (S4_E005 và lần này) đều thua. Đáng chú ý: set_000362 ở cách cũ chỉ còn 16 mảnh chồng, tổng phạt 1,5 k (gần đạt n+1).

## S4_E009 · Giai đoạn 1: khối 2–3 bộ dựng từ cặp 180° · HOÀN TÁC (loại ở sàng lọc)

| Ngày | Thời lượng | Commit (tag) | Tầng · effort · seed | Token |
|---|---|---|---|---|
| 2026-12-17 | ~1 giờ (chẩn đoán ~20 phút máy, sàng lọc ~6 phút) | `abb90ec` (`S4_E009`), hoàn tác bằng revert `27cd184` | chẩn đoán dev 40 test · 0.1 · seed 1 (1 luồng, chỉ giai đoạn 1); sàng lọc 40 file · 0.1 · seed 1–3 (`--threads 1`, jobs 7) | ~60 k |

**Chẩn đoán trước (đo được, dev 40 test, e0.1, seed 1, mã E008 + in gỡ lỗi, không commit; số thô `experiments/S4_E009/diag_fit_dev.json`)**
- **Khớp tấm gần như không mất gì:** n của bố cục lát ≈ floor(mật độ lưới × 6000·1500 / A_bộ) ở mọi test (tổng n cuối E008 815; tổng floor(ước lượng theo lưới đặc nhất) 816). Khối tốt nhất cao đúng 1500/k, hàng không đan nhau (by ≈ chiều cao khối + khe).
- **Lưới gần tối ưu:** dò chung ax ∈ [1; 1,5]·ax_min × 32 giá trị bx, mật độ ô TB 0,7781 → 0,7807 (+0,3 %).
- **Nút thắt là mật độ trong khối** (greedy đặt mảnh trong dải). Mật độ lưới TB theo loại khối: 1 bộ 0,726; cặp 180° (2 bộ) 0,776; khối 2/3/4 bộ thường (không cặp) 0,733/0,733/0,735 (greedy kém đi khi khối to); **khối 2/3 lần cặp (4/6 bộ) 0,788/0,793**. Tổng n bố cục lát (chưa lấp rìa) theo loại: cặp 755; cặp×2 741; cặp×3 734; gộp mọi loại 759 → 767.

**Giả thuyết**
- Thêm khối 2–3 lần cặp 180° vào ứng viên giai đoạn 1 nâng mật độ lưới ~+1,5 %, thêm bộ sau lấp rìa/1b/giai đoạn 2.
- Phản biện: khối to lượng tử hóa thô ở mép tấm (đơn lẻ kém hơn: 741 < 755); 1b và giai đoạn 2 có thể đã bù phần mật độ này; ứng viên mới ăn ngân sách giai đoạn 1 (bớt khởi động lại).
- Dự đoán và điều kiện hủy: sàng lọc (1 luồng, nền S4_E001 = 2150; T=1 của E008 trùng E001) ≥ 2160; hủy nếu ≤ 2152.

**Thay đổi**
- `solve` (`solver/src/main.rs`): thêm 2 loại khối mỗi h: m = 2, 3 lần bộ, mỗi mảnh là cặp 180° (`pair_vars`), thứ tự diện tích giảm dần trộn giữa các bộ; xử lý như khối cặp (vào danh sách khối cho 1b).

**Kết quả sàng lọc** (số thô `experiments/S4_E009/screen_s*.json`)

| Đo | Nền S4_E001 (T=1) | S4_E009 (T=1) | Δ | File tăng / giảm |
|---|---|---|---|---|
| Tổng n 3 seed | 2150 (718/716/716) | 2148 (717/714/717) | −2 | 7 / 6 |
| Giờ chạy mỗi test (jobs 7, 1 luồng) | | CPU lớn nhất 33,4 s | | |

Giảm: `set_000941` −3, `set_000645` −2; tăng +1 ở 7 file.

**Nhận xét**
- Mật độ khối tăng ở giai đoạn 1 (+8 bộ trên dev, chỉ đo giai đoạn 1) nhưng mất hết sau lấp rìa + 1b + giai đoạn 2: các bước sau đã bù phần này trên khối cặp đơn, và khối to lượng tử hóa thô hơn.
- (suy luận) Bốn lối vào cấu trúc lát đã đo: khớp tấm (≈ 0 mất), lưới (+0,3 %), khối nhiều bộ (bị hấp thụ), ô tuần hoàn bằng sparrow (E003/E004, kém). Cùng trần sparrow 0,80–0,83 (20 phút), khả năng cao giới hạn nằm ở mật độ cục bộ của hình mảnh, không còn ở cấu trúc lát.

**Quyết định**
- Loại ở sàng lọc. **HOÀN TÁC**, dùng 1 suất (9/15). Code ở tag `S4_E009`; nhánh đã revert về S4_E008.

**Ý tưởng tiếp**
- Không còn đề xuất cấu trúc lát có bằng chứng. Khuyến nghị chạy mốc cuối cho S4_E008 (val/hard/giờ thật/holdout e1.0 một lần, chốt số luồng theo máy chấm).

## S4_E008 · Luồng hợp tác: giai đoạn 2 theo vòng, mọi luồng cùng đánh vào bố cục tốt nhất · GIỮ (dev)

| Ngày | Thời lượng | Commit (tag) | Tầng · effort · seed | Token |
|---|---|---|---|---|
| 2026-12-17 | ~1,5 giờ (máy chạy đêm) | `d4e1d62` (`S4_E008`) | sàng lọc 40 file · 0.1 · seed 1–3 (4 luồng solver, jobs 2); giả lập máy mạnh e1.0 seed 1; dev · 0.1 · seed 1 (`THREADS=4`, jobs 7) | ~40 k |

**Giả thuyết**
- Nguồn: S4_E006 (T luồng độc lập, lấy tốt nhất) chỉ là best-of-k; người dùng đề xuất cho các luồng hợp tác.
- Giả thuyết: giai đoạn A: T luồng chạy tile + 1b với seed riêng, giữ bố cục tốt nhất. Giai đoạn B: giai đoạn 2 chạy theo vòng; mỗi vòng mọi luồng cùng thử chèn n+1 trên **cùng** bố cục tốt nhất (seed khác nhau), lời giải tốt nhất thành điểm xuất phát chung của vòng sau. Chuỗi n → n+1 → n+2 dài hơn so với mỗi luồng tự đi.
- Phản biện: ở e0.1 giai đoạn 2 chỉ chạy 1–2 lượt, nên hợp tác không khác độc lập; và chia ngân sách theo vòng có thể cắt mất chuỗi dài của một luồng may mắn.
- Dự đoán và điều kiện hủy: sàng lọc ≥ 2160, giả lập e1.0 ≥ +5 bộ so với 722 (1 luồng). Hủy nếu sàng lọc ≤ 2150.

**Thay đổi**
- `main.rs`: `run_a` (tile + 1b) chạy T luồng; `stage2_coop` chạy vòng, mỗi luồng một `attempt2` (thân vòng giai đoạn 2 cũ) trong `std::thread::scope`, ngân sách mỗi luồng `effort·WORK2_FULL`. T = 1 cho output trùng từng byte với S4_E001 (`set_000943` e0.1). Mặc định vẫn 2 luồng (E007).

**Kết quả** (số thô `experiments/S4_E008/screen_t4_s*.json`, `sim_e1_t4_deadline1000.json`, `base_e1_t1.json`)

| Đo | Nền | S4_E008 (4 luồng hợp tác) | Δ | File tăng / giảm |
|---|---|---|---|---|
| Sàng lọc 40 file e0.1, 3 seed (tổng n) | 2150 (S4_E001) · 2169 (S4_E006, 4 luồng độc lập) | 2164 (721/719/724) | +14 (so E006: −5, trong nhiễu) | 12 / 0 |
| Giả lập máy mạnh: 40 file e1.0 seed 1, hạn 1000 s | 722 (1 luồng), điểm TB 0,8118 | 729, điểm TB 0,8194 | +7 (+0,0076) | 7 / 0 |
| dev e0.1 (verdict) | 0,7891 (S4_E001) | **0,7938** | +0,0047 [+0,0003, +0,0120] | 4 / 36 / 0, 0 xấu mới |
| Giờ chạy mỗi test (dev, jobs 7 × 4 luồng) | | giờ thật TB 73,4 · lớn nhất 92,0 s / CPU TB 101,2 · lớn nhất 115,9 s; 0 chạm hạn | | |
| Giờ chạy giả lập e1.0 (jobs 2 × 4 luồng) | | CPU lớn nhất 772 s (tổng 4 luồng) | | |

Dev: `VERDICT: GIỮ` ("không test nào giảm, 4 test tăng; khoảng tin cậy còn chạm 0"). Tăng ở `set_000362` +0,091, `set_000250` +0,048, `set_000961` +0,048, `set_000260` +0,032.

![S4_E008 trên set_000943 (dev, e0.1, seed 1, 4 luồng): 16 bộ / n_ub 20 (S4_E001: 16)](experiments/S4_E008/layout_set_000943.png)

![S4_E008 trên set_000362 (đổi nhiều nhất trên dev, +0,091): 9 bộ / n_ub 11 (S4_E001: 8)](experiments/S4_E008/layout_set_000362.png)

**Nhận xét**
- (đo được) Ở e0.1 hợp tác ≈ độc lập (2164 so với 2169, trong nhiễu ±3): dev +0,0047 so với +0,0060 của E006. Lợi ích chủ yếu vẫn là best-of-k ở giai đoạn A.
- (đo được) Ở e1.0 với đủ giờ, 4 luồng hợp tác thêm 7 bộ / 40 file (+0,8 điểm %), 0 file giảm. Đây là mức tăng lớn nhất của phiên 4 sau E001, nhưng vẫn là cỡ +1 %.
- (suy luận) Trên máy ≥ 8 nhân (mỗi luồng một nhân, không chậm đi), giờ thật mỗi test ≈ bản 1 luồng (52–75 s), nên kết quả giả lập là điều đạt được trong hạn. Cộng vào val 0,8179 (E007) ước ~0,82–0,825; **chưa tới 0,83**. Trên laptop 4 nhân phải dùng 2 luồng (E007) để an toàn thời gian.

**Quyết định**
- dev **GIỮ** (dùng 1 suất, 8/15). Chưa chạy val/hard (thorough chỉ ở cuối phiên). Mốc dev cập nhật thành S4_E008 (4 luồng). Mặc định nộp vẫn 2 luồng; số luồng cho máy chấm cần chốt (đề xuất: tự chọn ≈ số nhân vật lý, tối đa 4) và đo giờ thật `--jobs 1` các test chậm nhất trên máy đó.

**Ý tưởng tiếp**
- Đa luồng đã cho phần lớn những gì nó có thể cho (+0,5–1 %). Muốn 0,83+ vẫn cần thay cấu trúc lát (khối/lưới) — nút thắt chung của E001–E008.

## S4_E007 · Mặc định 2 luồng thay 4 (an toàn thời gian) · GIỮ (val, đo ngoài quy trình)

| Ngày | Thời lượng | Commit (tag) | Tầng · effort · seed | Token |
|---|---|---|---|---|
| 2026-12-17 | ~2,3 giờ máy | `c8e9450` (`S4_E007`), kết quả `2685af4` | val · 1.0 · seed 1 · jobs 1 | ~10 k |

- Thay đổi: `THREADS` mặc định 4 → 2. Lý do: E006 trên laptop 4 nhân vật lý làm 85/100 test val chạm hạn 100 s; một mình `set_000863` e1.0 mất 52,0 / 64,3 / 75,3 s với 1 / 2 / 3 luồng, ≥ 100 s với 4.
- Kết quả val e1.0: 0,8160 → **0,8179** (+0,0019, CI95 [+0,0005, +0,0037]), 7 / 93 / 0. Giờ chạy mỗi test (jobs 1, 2 luồng): giờ thật TB 78,9 · lớn nhất 100,0 s / CPU TB 156,5 · lớn nhất 199,9 s; **5/100 chạm hạn**. Verdict script: GIỮ.
- Lỗi quy trình (người dùng nhắc): chạy thẳng val, bỏ sàng lọc và dev; hard bị hủy giữa chừng (không có kết quả). Val này dùng thay cho sàng lọc; mốc val là S4_E007.

## S4_E006 · Đa luồng: T luồng độc lập (tile → 1b → giai đoạn 2), lấy tốt nhất · GIỮ dev, HOÀN TÁC val

| Ngày | Thời lượng | Commit (tag) | Tầng · effort · seed | Token |
|---|---|---|---|---|
| 2026-12-16/17 | ~5 giờ máy (đêm) | `92d7629` (`S4_E006`), kết quả `d921b8c` | sàng lọc e0.1 seed 1–3; dev · 0.1 · seed 1 (jobs 2); val, hard · 1.0 · seed 1 (jobs 1) | ~30 k |

- Thay đổi: `--threads` / `THREADS` (mặc định 4); luồng k > 0 dùng seed suy ra từ `--seed`; ghi file chỉ khi n tăng (khóa toàn cục); cuối cùng chọn n lớn nhất.
- Sàng lọc: 2150 → **2169** (+19), 14 tăng / 0 giảm (số thô `experiments/S4_E006/screen_t4_s*.json`).
- dev e0.1: 0,7891 → 0,7951 (+0,0060 [+0,0010, +0,0136]), 6 / 34 / 0, **GIỮ**. Giờ chạy (jobs 2 × 4 luồng): giờ thật TB 24,8 · lớn nhất 29,8 s / CPU TB 95,0 · lớn nhất 114,8 s.
- val e1.0: 0,8173 (+0,0013 [−0,0010, +0,0037]), 8 / 91 / 1, **HOÀN TÁC**. Giờ thật TB 99,4 · lớn nhất 100,1 s / CPU TB 393 · lớn nhất 400 s; **85/100 chạm hạn** (4 luồng trên 4 nhân vật lý, mỗi luồng chậm ~2×).
- hard e1.0: 0,7660 (+0,0044 [+0,0011, +0,0087]), 7 / 74 / 0, ĐẠT; giờ thật TB 85,6 · lớn nhất 101,6 s; 21/81 chạm hạn.
- Kết luận: đa luồng có ích nhưng phải để mỗi luồng có nhân riêng → E007 (2 luồng), E008 (hợp tác). Mốc dev/hard trả về S4_E001 (commit `998f975`) vì val HOÀN TÁC.

## S4_E005 · Giai đoạn 2: gỡ k bộ bên phải rồi chèn lại k+1 bộ · HOÀN TÁC (loại ở sàng lọc)

| Ngày | Thời lượng | Commit (tag) | Tầng · effort · seed | Token |
|---|---|---|---|---|
| 2026-12-16 | ~30 phút (sàng lọc ~15 phút máy) | `78baf67` (`S4_E005`), hoàn tác bằng revert `187e66e` | sàng lọc 40 file · 0.1 · seed 1–3 (7 luồng) | ~15 k |

**Giả thuyết**
- Nguồn ý tưởng: ứng viên 3 của `research/session4_findings.md` ("gỡ k bộ rồi tách lại", chưa thử) và chẩn đoán đầu phiên 4: nhét nguyên 1 bộ vào bố cục đã chặt là bước quá lớn với tách chồng lấn.
- Giả thuyết: ở mỗi lượt giai đoạn 2, giữ (n − k) bộ bên trái rồi chèn k + 1 bộ, để vùng phải của tấm được xếp lại từ đầu. Tách sẽ dễ hơn so với ép thêm một bộ vào bố cục chặt.
- Phản biện: bố cục lát bên phải vốn đã chặt. Gỡ ra rồi xếp lại ngẫu nhiên có thể kém hơn lưới tile, và tốn ngân sách tách nhiều mảnh hơn.
- Dự đoán và điều kiện hủy: sàng lọc ≥ 2160. Hủy nếu ≤ 2150.

**Thay đổi**
- `stage2` (`solver/src/main.rs`): k = max(1, round(0,1·n)); mỗi loại giữ (n − k)·q mảnh trái nhất, rồi chèn đủ cho n + 1 bộ. Biến `S2_REM` chỉ để sàng lọc.

**Kết quả sàng lọc** (nền S4_E001 = 2150; số thô `experiments/S4_E005/screen_*.json`)

| Biến thể | Tổng n 3 seed | Δ | File tăng / giảm |
|---|---|---|---|
| gỡ 10 % số bộ (mặc định) | 2144 | −6 | 1 / 5 |
| gỡ 20 % số bộ | 2141 | −9 | 2 / 6 |
| Giờ chạy mỗi test, CPU lớn nhất (7 luồng) | 31–42 s | | nền ~40 s cùng điều kiện máy |

Thử nhanh trên `set_000943`, `set_000216`, `set_000707` (seed 1): gỡ 0 / 10 % / 20 % đều cho cùng n (16 / 10 / 35). Giai đoạn 2 ở effort 0.1 chỉ chạy 1 lượt và không tăng n ở test bộ to, dù có gỡ hay không.

**Nhận xét**
- ↓ `set_000782` −2/−3, `set_000263` −2/−3, `set_000345` −1/−2 (n_ub 27–35): đây là test mà giai đoạn 2 vốn chèn thêm được bộ vào bố cục chặt. Gỡ vùng phải làm mất lợi thế của lưới tile ở đó.
- → Xếp lại từ đầu một vùng của tấm kém lưới tile ở e0.1, cùng hiện tượng như S4_E003/E004: tách chồng lấn kiểu sparrow mạnh khi xuất phát gần lời giải, yếu khi phải dựng lại.

**Quyết định**
- Loại ở sàng lọc. Tính là **HOÀN TÁC**, dùng 1 suất (5/15). Code ở tag `S4_E005`, nhánh đã revert về S4_E001.

**Ý tưởng tiếp**
- Không còn ứng viên có bằng chứng. Ba thí nghiệm liền (E003–E005, hai hướng) cùng chỉ ra: mọi cách **dựng lại** bố cục bằng sparrow ở e0.1 đều thua lưới tile. Ứng viên "sparrow thuần toàn tấm" thuộc cùng loại, và đã có bằng chứng âm từ biến thể giai đoạn 2 dạng dải (2129).

### S4_E004 · Giai đoạn 1c khớp tấm: một cột, k chọn theo đích n+1 (thay 1b) · HOÀN TÁC (loại ở sàng lọc)

| Ngày | Thời lượng | Commit (tag) | Tầng · effort · seed | Token |
|---|---|---|---|---|
| 2026-12-16 | ~30 phút (sàng lọc ~8 phút máy) | `c9cc7de` (`S4_E004`), hoàn tác bằng revert `7441631` | sàng lọc 40 file · 0.1 · seed 1–3 (7 luồng) | ~20 k |

**Giả thuyết**
- Nguồn ý tưởng: chẩn đoán S4_E003. Ô dựng từ đầu đạt mật độ 0,79–0,80 nhưng không khớp tấm; ngân sách lại chia cho 2 cấu hình.
- Giả thuyết: nếu chỉ dùng **một** cột cao W, chọn số bộ k sao cho mật độ cần để đạt n+1 bộ bằng các cột lát là thấp nhất (bề rộng đích (L − phần lấn)/⌈(n+1)/k⌉), rồi dồn toàn bộ ngân sách nén về đích đó, thì ô sẽ chạm được n+1 ở test bộ to.
- Phản biện: mật độ cần (~0,82 ở `set_000943`) có thể vượt mức xuất phát ngẫu nhiên đạt được ở e0.1, trong khi 1b đã xuất phát từ cột tile gần đích.
- Dự đoán và điều kiện hủy: sàng lọc ≥ 2160. Hủy nếu ≤ 2150. Nền riêng lượt 2/3.

**Thay đổi** (trên mã S4_E003, một thứ: cách chọn cấu hình 1c)
- `stage1c`: cấu hình mặc định `fit` (chọn k ∈ 1..6 theo mật độ đích thấp nhất, chỉ cột). Bước nén đầu 3 % (thay 1 %). Bỏ qua lát + lấp rìa khi bề rộng còn > 1,08 × đích.

**Kết quả sàng lọc** (nền S4_E001 = 2150; số thô `experiments/S4_E004/screen_*.json`)

| Chỉ số | S4_E001 | S4_E004 | Δ |
|---|---|---|---|
| Tổng n 3 seed (718/716/716 → 716/715/715) | 2150 | 2146 | −4 |
| File tăng / giảm (cộng 3 seed) | | 5 / 9 | |
| Tốt nhất từng file của hai bản (trần nếu chọn đúng bản cho từng file) | | 2158 | +8 |
| Giờ chạy mỗi test, CPU lớn nhất (7 luồng, máy bận như ở S4_E003) | 40,2 | 39,5 | |

`set_000943` (seed 1): cột 1 bộ nén về 363 mm, mật độ 0,817, được **16** bộ (E003: 15; S4_E001: 16).

**Nhận xét**
- ↑ `set_000492` +2, `set_000674` +2, `set_000296` +2, `set_000112` +1, `set_000489` +1: test có n_ub 17–33 mà 1b không thắng.
- ↓ `set_000176` −2, `set_000216` −2, `set_000840` −2 và 6 file −1: những test mà 1b (cột cắt từ tile) đang thắng.
- → Khớp tấm sửa được lỗi của E003 (từ −7 lên −4) và bổ sung cho 1b ở vài file. Nhưng ngay cả khi chọn đúng bản cho từng file, trần chỉ là +8/40 file, dưới ngưỡng ~10 để lên dev. Chạy cả hai thì phải chia ngân sách, và `both` ở E003 đã cho thấy chia ngân sách làm mất phần của 1b.

**Quyết định**
- Loại ở sàng lọc (2146 < 2150). Tính là **HOÀN TÁC**, dùng 1 suất (4/15). Code ở tag `S4_E004`, nhánh đã revert về S4_E001.
- **Đóng hướng "dựng khung bằng sparrow" sau 2/3 lượt (luật 5b):** không còn ý tưởng có bằng chứng cho lượt 3. Trần của cách kết hợp với 1b là +8, còn "chèn thêm bộ vào cột" ở cùng bề rộng đòi mật độ tăng 1/k (≥ 25 %), không khả thi. Giữ suất cho hướng khác.

**Ý tưởng tiếp**
- (suy luận) Phần thắng của E004 nằm ở test mà cột tile có k bất lợi. Có thể chọn **k của cột 1b** theo đích khớp tấm thay vì theo số mảnh ít nhất, khởi tạo từ tile thay vì ngẫu nhiên. Đây là thay đổi nhỏ trên 1b, không phải nền riêng.
- Các hướng còn lại của phiên: sparrow thuần toàn tấm cho n_ub nhỏ; gỡ k bộ rồi tách lại.

### S4_E003 · Giai đoạn 1c: ô tuần hoàn tự do dựng bằng sparrow (thay 1b) · HOÀN TÁC (loại ở sàng lọc)

| Ngày | Thời lượng | Commit (tag) | Tầng · effort · seed | Token |
|---|---|---|---|---|
| 2026-12-16 | ~1 giờ (sàng lọc ~25 phút máy) | `eb408df` (`S4_E003`), hoàn tác bằng revert `91729a0` | sàng lọc 40 file · 0.1 · seed 1–3 (7 luồng) | ~60 k |

**Giả thuyết**
- Nguồn ý tưởng: "Hướng tiếp" của `research/session4_findings.md`: vá quanh khung tile đã bão hòa; dùng sparrow để **dựng** khung (khối + lưới), tile chỉ để lát.
- Giả thuyết: một ô tuần hoàn chứa k bộ, đặt ngẫu nhiên rồi tách chồng lấn và nén từ đầu, không bị gò vào khối 1 bộ/cặp 180° của tile, nên đạt mật độ cao hơn và thêm bộ ở test bộ to (n_ub ≤ 20).
- Phản biện: từ trạng thái ngẫu nhiên, ngân sách e0.1 có thể không đủ để vượt mật độ ~78 % của tile. Lưới 2D còn mất mảnh ở mép trên/dưới tấm, giống biến thể "ô 2D" đã loại.
- Dự đoán và điều kiện hủy: sàng lọc 3 seed 2160–2170 (nền 2150). Hủy ở sàng lọc nếu ≤ 2150 hoặc không có file tăng ổn định. Đây là nền riêng (luật 5b): lượt 1/3.

**Thay đổi** (đúng một thứ: giai đoạn 1c thay 1b, cùng ngân sách √effort × 4·10⁸ work)
- `solver/src/cell.rs` (mới): ô có lưới a = (ax, 0), b = (bx, by), mỗi mảnh có ảnh i·a + j·b. Có hai kiểu:
  - **cột** cao đúng W, y chặn trong tấm (`cK`);
  - **ô 2D** tuần hoàn cả hai chiều (`pK`).

  Phạt poles, GLS, lấy mẫu + coordinate descent như `pblock.rs`. Phép nén là biến đổi tuyến tính cả mặt phẳng (co x / co y luân phiên, 1 % → 0,1 %).
- `solver/src/main.rs`, `stage1c`:
  - Mỗi cấu hình (mặc định `c1,c2`) đặt k bộ ngẫu nhiên vào ô có mật độ 0,55 và tách chồng lấn; hỏng thì nở ô 5 %.
  - Sau đó nén ô. Mỗi bước thành công: lát lên tấm, lấp rìa, `offer`.
  - Biến `CELL_MODE` (1b/both) và `CELL_CFG` chỉ để sàng lọc.

**Kết quả sàng lọc** (40 file official chưa dùng, `out/s4/screen.py`, effort 0.1; nền S4_E001 = 718 + 716 + 716 = 2150; số thô `experiments/S4_E003/screen_*.json`)

| Biến thể (1c thay 1b, trừ dòng cuối) | Tổng n 3 seed | Δ | File tăng / giảm |
|---|---|---|---|
| cột 1 bộ + cột 2 bộ (`c1,c2`, mặc định) | 2143 | −7 | 3 / 8 |
| ô 2D 1 bộ + ô 2D 2 bộ (`p1,p2`) | 2135 | −15 | 0 / 10 |
| cột 2 bộ + ô 2D 1 bộ (`c2,p1`) | 2136 | −14 | 0 / 9 |
| 1b giữ nguyên + 1c `c1,c2` nửa ngân sách mỗi bên (`both`) | 2142 | −8 | 1 / 7 |
| kiểm tra: mã mới với `CELL_MODE=1b` (seed 1) | 718 | 0 | 0 / 0 (trùng S4_E001) |
| Giờ chạy mỗi test, CPU lớn nhất (7 luồng; máy đang bận: lượt kiểm tra 1b cũng 40,2 s) | 30–38 s | | nền chạy cùng lúc 40,2 s |

Chẩn đoán trên `set_000943` (seed 1, effort 0.1, `SEP_DEBUG`; S4_E001 được 16):

| Cấu hình | Ô cuối | Mật độ ô | n |
|---|---|---|---|
| ô 2D 1 bộ | 900 × 626 | 0,790 | 15 |
| cột 2 bộ | rộng 744 | 0,798 | 15 (pool 411 mảnh, thiếu vài % để đủ 8 cột) |
| cột 3 bộ | rộng 1173 | 0,759 | 15 |

**Nhận xét**
- ⚠ Dựng từ đầu **có** đạt mật độ ô ngang hoặc hơn tile (0,79–0,80 so với ~0,78), nhưng **không đổi được thành bộ trên tấm**:
  - Ô 2D cao 626 mm thì tấm 1500 chỉ chứa 2 hàng, hụt ~250 mm.
  - Cột 2 bộ dừng ở 744 mm, trong khi cần ≤ ~720 mm để lát đủ 8 cột. 1b xuất phát từ cột tile đã gần đích nên với tới được.
- ↓ Giảm tập trung ở test bộ to/vừa: `set_000216` (n_ub 12) −3, `set_000176` −2, `set_000840` −2, `set_000645` −2. Đây chính là nơi 1b thắng.
- ⚠ Khi giữ 1b và chia nửa ngân sách cho 1c (`both`) vẫn −8: 1c không bổ sung gì, chỉ lấy mất ngân sách của 1b.
- → Mật độ ô không phải nút thắt. Nút thắt là **khớp kích thước ô với tấm** (W/m, L/c), thứ mà tile và 1b có sẵn nhờ xuất phát từ bố cục đã lát.

**Quyết định**
- Không chạy bench: loại ở sàng lọc theo điều kiện hủy đã ghi (cả 4 biến thể đều < 2150, không file nào tăng ổn định). Tính là **HOÀN TÁC**, dùng 1 suất (3/15), nền riêng lượt 1/3 (luật 5b).
- Code giữ ở tag `S4_E003`, nhánh đã revert về S4_E001.

**Ý tưởng tiếp**
- (nền riêng lượt 2) Ép ô **khớp tấm** ngay từ đầu: cột rộng L/c (c nguyên) với số bộ k cố định, nén đến khi ô đạt đúng L/c − khe thay vì nén vô hướng; ô 2D cao W/m. Nhận nếu tăng ≥ ~10 bộ/40 file.
- Hoặc khởi tạo ô từ cột tile (như 1b) nhưng **thêm 1 bộ** vào cột rồi tách (k → k+1 ở cùng bề rộng): biến "chèn bộ" của giai đoạn 2 thành bài toán nhỏ trên ô tuần hoàn.
- Nếu cả hai không đạt thì bỏ hướng "dựng khung bằng sparrow" (luật 5b).

### S4_E002 · Khởi động lại nhiều vòng (chia ngân sách 1b + giai đoạn 2 theo seed) · HOÀN TÁC

| Ngày | Thời lượng | Commit (tag) | Tầng · effort · seed | Token |
|---|---|---|---|---|
| 2026-12-16 | ~2 giờ (kể cả 1 lần val chạy nhầm effort 0.3, bỏ) | `26d9dcb` (`S4_E002`), hoàn tác bằng revert | val · 1.0 · 1 (3 luồng) | ~40 k |

**Giả thuyết**
- Nguồn ý tưởng: sàng lọc sau S4_E001 (mục trên): ngân sách ×10 chỉ thêm ~5 bộ/40 file, còn đổi seed thì 18/40 file dao động n ↔ n+1; tốt nhất của 3 lần chạy effort 0.1 (721) ≈ 1 lần effort 1.0 (722).
- Giả thuyết: ở effort 1.0, chia ngân sách 1b + giai đoạn 2 thành k vòng độc lập (mỗi vòng ngân sách của effort 0.1, seed khác, đều xuất phát từ bố cục tile), giữ kết quả tốt nhất, sẽ hơn một lần chạy dài.
- Phản biện: lần chạy dài cho giai đoạn 2 nối tiếp n+1, n+2 từ bố cục tốt nhất và nhiều lượt luân phiên; vòng ngắn mất chuỗi này. Sàng lọc e1.0 chạy 4 luồng, 32/40 test chạm hạn nên con số 722 có thể thấp hơn thật.
- Dự đoán và điều kiện hủy: +0,003–0,005 trên val (suy luận); hủy nếu cận trên CI < 0 hoặc có test xấu mới. **Dev không đo được** (effort 0.1 ⇒ 1 vòng ⇒ đầu ra trùng byte S4_E001, kiểm trên 4 file và smoke 8/8 bằng), nên verdict lấy từ val effort 1.0 theo quyết định của người dùng.

**Thay đổi** (đúng một thứ)
- `solver/src/main.rs`: vòng lặp k = ⌊ngân sách(effort) / ngân sách(0.1)⌋ vòng (effort 1.0: 6 vòng, mỗi vòng 1b 1,37·10⁸ + giai đoạn 2 1,30·10⁸ work); `Best.written` để chỉ ghi file khi vượt tốt nhất toàn cục.

**Kết quả** (`experiments/S4_E002/result_val.json`, dừng sớm ở 33/100 test)

| Chỉ số | Mốc trước (S4_E001, val e1.0) | Sau | Δ |
|---|---|---|---|
| Điểm TB n/n_ub (có trọng số), 33 test | — | 0,8124 | −0,0028 ghép cặp |
| Ghép cặp: tăng / bằng / giảm | | 0 / 28 / 5 | CI95 [−0,0063; −0,0003] |
| Hợp lệ | | 33/33 | |
| Giờ chạy mỗi test, s (3 luồng) | 92,2 · 100,1 / 92,1 · 100,0 | 93,1 · 100,1 / 92,8 · 100,0 | 14/33 test chạm hạn (S4_E001: 12 trên cùng 33 test) |
| Giờ thật một mình (2 test chậm nhất) | 73,0 / 71,2 | 79,1 / 80,7 | +6–9 s (dựng lại cột/poles mỗi vòng) |

**Nhận xét**
- ↓ `set_000192` 11 → 10, `set_000201` 18 → 17, `set_000429` 26 → 25, `set_000421` 30 → 29, `set_000501` 32 → 31. Ba test (`501`, `201`, `421`) là test S4_E001 đã thắng trên val: phần thắng của S4_E001 đến từ chuỗi dài của giai đoạn 2 (nối tiếp n+1 từ bố cục tốt nhất), vòng ngắn mất nó.
- → Dao động theo seed ở effort 0.1 không chuyển thành lợi ích ở effort 1.0: một lần chạy dài đã "ăn" được phần may rủi đó. Sàng lọc 1 seed × 4 luồng ở e1.0 (722) không đủ tin để làm mốc.

**Quyết định**
- `VERDICT: HOÀN TÁC` (lý do do bench in ra: dừng sớm: cận trên khoảng tin cậy < 0 hoặc nhiều test xấu mới, 33/100 test đã chạy).
- Hoàn tác (`git revert`); mốc `val_e1.json` vẫn là S4_E001.

**Ý tưởng tiếp**
- Hướng "tận dụng ngân sách" (1b, giai đoạn 2, seed) coi như cạn: 6 biến thể sàng lọc + S4_E002 đều không vượt nhiễu. Tăng tiếp cần đổi điểm xuất phát (giai đoạn 1); thử đầu (ô 2D, mục dưới) không đạt.

### S4_E001 · Giai đoạn 1b: nén cột tuần hoàn cắt từ bố cục tile · GIỮ (dev)

| Ngày | Thời lượng | Commit (tag) | Tầng · effort · seed | Token |
|---|---|---|---|---|
| 2026-12-16 | ~3 giờ (gồm sàng lọc) | `8ba61c6` (`S4_E001`) | dev · 0.1 · 1 | ~150 k |

**Giả thuyết**
- Nguồn ý tưởng: chẩn đoán đầu phiên (mục "Bước 0"): ở `set_000943` giai đoạn 2 kẹt (bước nhảy 1 bộ ≈ 5 % tấm quá lớn), phần lưới chỉ đặc 78 % trong khi cần ~79 % toàn tấm. Sparrow (mục 2.1 `nesting_sota_2026.md`) chỉ thu từng 0,1 %; áp cách đó vào **ô lặp** của lưới thì lợi ích được nhân theo số lần lặp trên tấm.
- Giả thuyết: nén chu kỳ P của một cột cao W tuần hoàn theo x (cắt từ bố cục tile) bằng tách chồng lấn kiểu sparrow sẽ tăng mật độ phần lưới đủ để thêm 1 bộ ở các test bộ to (n_ub ≤ 40).
- Phản biện: khối greedy + lưới 180° có thể đã gần tối ưu cho xếp tuần hoàn; mép trái/phải tấm và lấp rìa có thể ăn hết phần lợi; ở effort thấp ngân sách 1b có thể không đủ một bước.
- Dự đoán và điều kiện hủy: dev +0,005…+0,01, 0 test giảm; hủy nếu có test xấu mới, CI cắt 0 hoặc giờ thật một mình > 100 s.

**Thay đổi** (một thứ: thêm giai đoạn 1b; hai chỉnh đi kèm để nó không gây hại, đều đo trên sàng lọc)
- `solver/src/pblock.rs` (mới): cột = các mảnh của bố cục tile (lưới bất biến theo (ax, 0)) có mép trái trong [x0, x0 + ax); y bị chặn trong [0, W], mỗi mảnh có ảnh ở x + kP. Phạt cặp poles, GLS, mẫu toàn cột + quanh chỗ cũ, coordinate descent: dùng lại hàm phạt của `sep.rs` (tách thành `pole_pen`, hành vi không đổi). Thu P theo bước s = 1 % (hai lần hỏng liên tiếp thì s/2, dừng khi s < 0,1 %); mỗi lần tách xong: lát cột lên tấm (8 độ dịch), lấp rìa, `offer`.
- `main.rs`: giai đoạn 1b chạy sau tile, ngân sách riêng √effort × 4·10⁸ work (tuyến tính thì dev chỉ có 4·10⁷, sàng lọc: không đổi gì); chọn 2 cột **ít mảnh nhất** trong 4 khối đầu (cột 240 mảnh ăn nửa ngân sách mà chỉ thu 3,9 %, cột 40 mảnh thu 12 %). Giai đoạn 2 xen kẽ điểm xuất phát: lần chẵn từ bố cục tile, lần lẻ từ bố cục tốt nhất, mỗi lần đếm n riêng (bố cục 1b đã nén chặt nên giai đoạn 2 khó chen; `set_000395` từng giảm 31 → 30).
- Bản đầu tuần hoàn cả theo y bị loại trước khi commit: khối tràn mép trên/dưới tấm, lát lại mất mảnh (`set_000943` không tăng dù ô lưới thu 9–10 %).

**Sàng lọc trước khi tốn suất** (40 file official không thuộc tầng nào, seed 31; effort 0.1, seed 1; không phải verdict)

| Biến thể | Tổng n | Tăng / giảm so với S3_E002 | Điểm TB n/n_ub |
|---|---|---|---|
| S3_E002 (1b tắt) | 712 | — | 0,8001 |
| 1b 4·10⁷ (tuyến tính, effort 0.1) | 712 | 0 / 0 | 0,8001 |
| 1b 4·10⁸, giai đoạn 2 chỉ từ bố cục tốt nhất | 716 | 5 / 1 | 0,8052 |
| 1b 4·10⁸, xen kẽ điểm xuất phát, 2 cột theo khóa | 717 | 5 / 0 | 0,8059 |
| 1b 4·10⁸, 2 cột ít mảnh nhất | **720** | **8 / 0** | **0,8093** |
| 1b 4·10⁸, 1 cột ít mảnh nhất | 719 | 6 / 0 | 0,8092 |
| 1b 1,26·10⁸ (= √0.1 × 4·10⁸), 2 cột ít mảnh nhất | 718 | 6 / 0 | 0,8073 |

**Kết quả** (`experiments/S4_E001/result_dev.json`)

| Chỉ số | Mốc trước (S3_E001 = S3_E002) | Sau | Δ |
|---|---|---|---|
| Điểm TB n/n_ub (có trọng số) | 0,7809 | **0,7891** | +0,0081 |
| Ghép cặp: tăng / bằng / giảm | | 7 / 33 / 0 | CI95 [+0,0014; +0,0170] |
| Tổng n | 802 | 810 | +8 |
| Hợp lệ | 40/40 | 40/40 | 0 xấu mới |
| Giờ chạy mỗi test, s (giờ thật TB · lớn nhất / CPU TB · lớn nhất; 7 luồng) | 11,7 · 16,0 / 11,4 · 15,6 | 23,3 · 34,3 / 21,9 · 26,5 | 1b thêm 1,26·10⁸ work ở effort 0.1 |

Giờ thật một mình ở effort 1.0, đo trước khi commit: `extra_017_many_vertices_0` 76,4 s (S3_E002: 72,3 s); 1b dừng sớm sau 1,27·10⁸ work vì cột 8 mảnh đã hội tụ (P thu 28 %, n 2 → 3 ngay ở 1b).

**Nhận xét**
- ↑ `set_000943` 15 → 16 (trọng số 87, n_ub 20): đúng test chẩn đoán. Các test tăng khác: `set_000711` 26 → 27, `set_000284` 21 → 22, `set_000136` 27 → 28, `set_000638` 17 → 18, `set_000707` 33 → 35, `set_000678` 33 → 34. Tất cả có n_ub 20–43: lần đầu từ phiên 2 test bộ to/vừa tăng được.
- ↓ không có.
- ⚠ Cận dưới CI (+0,0014) dưới noise_margin 0,002; GIỮ theo nhánh (b) (0 giảm, 7 tăng). Dev CPU gấp đôi (ngân sách 1b ở effort 0.1 lớn so với tile).
- → Nén ô lặp là đòn bẩy đúng cho test bộ to; mốc giữa phiên (val e1.0, hard, giờ thật) bắt buộc vì thêm giai đoạn lặp mới.

**Quyết định**
- `VERDICT: GIỮ` (lý do bench in: không test nào giảm, 7 test tăng (≥ 3); khoảng tin cậy còn chạm 0 [+0,0014, +0,0170]).
- Giữ; mốc `dev_e0.1.json` chuyển sang S4_E001. Val/hard/giờ thật: mục "Mốc" (M1 phiên 4).

![S4_E001 trên set_000943 (dev, e0.1, seed 1): 16 bộ (S3_E002: 15), phủ 79,1 %; 8 cột lặp từ cột đã nén](experiments/S4_E001/layout_set_000943.png)

![S4_E001 trên set_000707 (đổi nhiều nhất trên dev, +0,050): 35 bộ (S3_E002: 33), phủ 87,0 %](experiments/S4_E001/layout_set_000707.png)

**Ý tưởng tiếp**
- Cột ít mảnh hội tụ nhanh rồi dừng sớm (`extra_017`: dùng 1,27·10⁸ trên 4·10⁸): dùng phần còn lại cho nhiều cột hơn (khối 3–4) hoặc cột từ khối kiểu khung (loại 2), thay vì bỏ phí.
- Xoay liên tục cục bộ trong cột (ứng viên 1): ô lặp nhỏ nên rẻ hơn nhiều so với cả tấm.
- Sau khi nén cột, nén tiếp cả tấm (mép phải + rìa) theo bước nhỏ thay vì chèn nguyên bộ n+1.

## Mẫu một mục thí nghiệm (sao chép, điền, đặt mục mới nhất lên trên cùng, ngay dưới đường kẻ này)

### S4_E000 · Tên ngắn của thay đổi · GIỮ / HOÀN TÁC

| Ngày | Thời lượng | Commit (tag) | Tầng · effort · seed | Token |
|---|---|---|---|---|
| 2026-12-15 | 40 phút | `abc1234` (`S4_E000`) | dev · 0.1 · 1 | ~8 k |

**Giả thuyết**
- Nguồn ý tưởng: _(mục nào, bằng chứng nào)_
- Giả thuyết: _(một câu, có thể kiểm bằng số)_
- Phản biện: _(vì sao có thể sai)_
- Dự đoán và điều kiện hủy: _(vd: dự đoán điểm TB +0,02; hủy nếu có test xấu mới hoặc CI cắt 0)_

**Thay đổi** (đúng một thứ)
- `solver/src/...`: _(đổi gì, vì sao chỉ đổi thứ này)_

**Kết quả** (`experiments/S4_E000/result_dev.json`)

| Chỉ số | Mốc trước | Sau | Δ |
|---|---|---|---|
| Điểm TB n/n_ub (có trọng số) | | | |
| Ghép cặp: tăng / bằng / giảm | | | CI95 [ , ] |
| Hợp lệ | | | |
| Giờ chạy mỗi test, s (giờ thật TB · lớn nhất / CPU TB · lớn nhất; số luồng) | | | |

_(Hình bố cục chỉ cho thí nghiệm GIỮ: `set_000943` và test đổi n nhiều nhất.)_

**Nhận xét** (gộp chung, chỉ nêu test đáng chú ý)
- ↑ `set_xxxxxx`: _(tăng nhiều nhất, vì sao)_
- ↓ `set_yyyyyy`: _(giảm, nghi do đâu)_
- ⚠ _(test đặc biệt: bị cắt giờ, máy ngủ, ca biên...)_
- → _(tóm một dòng)_

**Quyết định**
- `VERDICT: ...` (lý do do bench in ra: _..._)
- _(một dòng: giữ hay hoàn tác, và vì sao)_

**Ý tưởng tiếp**
- _(một đến ba gạch đầu dòng, kèm bằng chứng từ kết quả trên)_
