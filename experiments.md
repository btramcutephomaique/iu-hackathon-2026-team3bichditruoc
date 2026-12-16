# Nhật ký thí nghiệm (phiên 4: lai tile + tách chồng lấn, thay đổi cấu trúc giai đoạn 2)

> Agent: đọc **khối Tóm tắt**, rồi mục thí nghiệm gần nhất (phần "Ý tưởng tiếp"). Luật đo: `docs/PROTOCOL.md`. Verdict lấy từ dòng `VERDICT:` của `bench.py`, không tự diễn giải lại.
> Mục thí nghiệm theo **Mẫu** ở cuối file. Viết ngắn, số liệu lấy từ `experiments/S4_Exxx/result_*.json`.
> Phiên 3 (S3_E001–S3_E002, bản tốt nhất S3_E002): `research/session3_experiments.md`, tóm tắt `research/session3_findings.md`. Khối tóm tắt dưới đây chỉ liệt kê thư mục `experiments/S4_*` (`python tools/exp_summary.py --all` để xem cả các phiên trước).

## Tóm tắt

<!-- SUMMARY:START -->
Mốc hiện tại (lần GIỮ gần nhất mỗi tầng): dev: S4_E001, điểm 0.7891; val: S4_E001_val, điểm 0.8160

| Mã | Tên | Tầng · effort | Verdict | Điểm TB (n/n_ub) | Δ so với mốc [CI95] | Hợp lệ | Commit |
|---|---|---|---|---|---|---|---|
| S4_E001 | 1b cot tuan hoan | dev · 0.1 | GIỮ | 0.7891 | +0.0081 [+0.0014, +0.0170] | 40/40 | 3fed113 |
| S4_E001_hard | S4_E001 hard | hard · 1 | ĐẠT | 0.7616 | +0.0028 [-0.0007, +0.0069] | 81/81 | a31af5b (dirty) |
| S4_E001_time | S4_E001 time | slowest_hard · 1 | KHÔNG ÁP DỤNG | 0.7611 | — | 10/10 | a31af5b (dirty) |
| S4_E001_val | 1b val e1 | val · 1 | GIỮ | 0.8160 | +0.0072 [+0.0031, +0.0121] | 100/100 | 3579db4 |
<!-- SUMMARY:END -->

- **Bản tốt nhất hiện tại:** S4_E001 (tag `S4_E001`, mã `8ba61c6`): dev e0.1 0,7891 · val e1.0 0,8160 (3 luồng, GIỮ) · hard e1.0 0,7616 (ĐẠT) · giờ thật lớn nhất một mình 73,3 s (`extra_018_many_vertices_1`) · holdout: chưa chạy (chỉ chạy một lần ở mốc cuối phiên). Số đo seed 1, M1 phiên 4.
- **Điểm xuất phát phiên:** S3_E002 (tag `S3_E002`, mã `da14106`), dev e0.1 0,7809 · val e1.0 0,8088 · hard e1.0 0,7588 · holdout 0,8094 · giờ thật lớn nhất 72,3 s (M2 phiên 3). Không chạy lại val/hard/holdout cho S3_E002.
- **Mốc so sánh:** `bench/baseline/dev_e0.1.json`, `val_e1.json`, `hard_e1.json` = S4_E001 (M1 phiên 4; val/hard chạy 3 luồng).
- **Ngân sách thời gian:** test chậm nhất một mình 73,3 s, còn ~47 s trước 120 s. Chạy 3 luồng thì CPU mỗi test tăng ~35 % (val: 30/100 test chạm hạn 100 s), nên điểm val/hard 3 luồng có thể hơi thấp hơn khi chạy thật. Thay đổi làm tăng giờ chạy phải đo lại giờ thật `--jobs 1`.

### Các hướng đã thử

| Mã | Tên | Verdict | Điểm TB dev trước → sau | Ghi chú 1 dòng |
|---|---|---|---|---|
| S4_E001 | Giai đoạn 1b: nén cột tuần hoàn | GIỮ | 0,7809 → 0,7891 | val 0,8088 → 0,8160 (16/84/0), hard ĐẠT 0,7616; thắng ở test bộ to |

### Không nên thử lại

(từ phiên 3, đo được) chỉ tăng ngân sách giai đoạn 2; thu dần dải kiểu sparrow; chỉnh tham số tách nhỏ (kiểm poles trước, 20 lượt, CD 1 mẫu, giữ mảnh dở của lấp rìa); 16 góc xoay đều toàn cục. Chi tiết: `research/session3_experiments.md` mục "Sàng lọc sau S3_E002".

### Hướng đáng thử tiếp

(từ phiên 3, suy luận) xoay liên tục cục bộ cho mảnh đang chồng; gỡ bớt bộ rồi tách lại cho test bộ to; điểm xuất phát khác tile cho test n_ub nhỏ; đưa ràng buộc trong-tấm vào hàm phạt.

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

## Kết luận phiên

_(điền cuối phiên)_

---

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
