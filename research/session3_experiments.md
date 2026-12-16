# Nhật ký thí nghiệm (phiên 3: lai tile + tối ưu chồng lấn kiểu sparrow)

> Agent: đọc **khối Tóm tắt**, rồi mục thí nghiệm gần nhất (phần "Ý tưởng tiếp"). Luật đo: `docs/PROTOCOL.md`. Verdict lấy từ dòng `VERDICT:` của `bench.py`, không tự diễn giải lại.
> Mục thí nghiệm theo **Mẫu** ở cuối file. Viết ngắn, số liệu lấy từ `experiments/S3_Exxx/result_*.json`.
> Phiên 2 (E001–E012, bản tốt nhất E010): `research/session2_experiments.md`, tóm tắt `research/session2_findings.md`. Khối tóm tắt dưới đây chỉ liệt kê thư mục `experiments/S3_*` (`python tools/exp_summary.py --all` để xem cả phiên 2).

## Tóm tắt

<!-- SUMMARY:START -->
Mốc hiện tại (lần GIỮ gần nhất mỗi tầng): dev: S3_E001, điểm 0.7809; val: S3_E001_val, điểm 0.8079

| Mã | Tên | Tầng · effort | Verdict | Điểm TB (n/n_ub) | Δ so với mốc [CI95] | Hợp lệ | Commit |
|---|---|---|---|---|---|---|---|
| S3_E001 | giai doan 2 tach chong lan kieu sparrow | dev · 0.1 | GIỮ | 0.7809 | +0.0161 [+0.0072, +0.0264] | 40/40 | bb8c63b (dirty) |
| S3_E001_hard | M1 phien 3: hard | hard · 1 | ĐẠT | 0.7588 | +0.0473 [+0.0302, +0.0668] | 81/81 | 66d4a0f (dirty) |
| S3_E001_time | M1 phien 3: gio that | last_slowest · 1 | KHÔNG ÁP DỤNG | 0.6263 | — | 10/10 | 66d4a0f (dirty) |
| S3_E001_val | M1 phien 3: val | val · 1 | GIỮ | 0.8079 | +0.0223 [+0.0159, +0.0287] | 100/100 | 4815777 |
| S3_E002 | sua chen manh ngoai tam | dev · 0.1 | HOÀN TÁC | 0.7809 | +0.0000 [+0.0000, +0.0000] | 40/40 | da14106 (dirty) |
| S3_E002_hard | M2 cuoi phien 3: hard | hard · 1 | ĐẠT | 0.7588 | +0.0000 [+0.0000, +0.0000] | 81/81 | a2506ee (dirty) |
| S3_E002_holdout | M2 cuoi phien 3: holdout | holdout · 1 | KHÔNG ÁP DỤNG | 0.8094 | — | 100/100 | a2506ee (dirty) |
| S3_E002_time | M2 cuoi phien 3: gio that | last_slowest · 1 | KHÔNG ÁP DỤNG | 0.7402 | — | 10/10 | a2506ee (dirty) |
| S3_E002_val | M2 cuoi phien 3: val | val · 1 | HOÀN TÁC | 0.8088 | +0.0008 [+0.0000, +0.0026] | 100/100 | a2506ee |
<!-- SUMMARY:END -->

- **Bản tốt nhất phiên 2:** E010 (tag `E010`), dev e0.1 0,7648 · dev e1.0 0,7777 · val e1.0 0,7856 · hard e1.0 0,7115 (ĐẠT) · holdout 0,7729 · giờ thật lớn nhất một mình 38,1 s.
- **Bản tốt nhất phiên 3 (và chính thức mới):** S3_E002 (tag `S3_E002`, `da14106`) = S3_E001 + sửa lỗi; dev e0.1 **0,7809** · val e1.0 **0,8088** (M2) · hard **0,7588** (ĐẠT) · holdout **0,8094** · giờ thật lớn nhất một mình **72,3 s**.
- **Mốc so sánh:** `bench/baseline/dev_e0.1.json`, `val_e1.json` = S3_E001 (S3_E002 cho cùng điểm, trừ một test val bị cắt ở M1); `hard_e1.json` = S3_E002 (M2).
- **Mốc đã chạy trong phiên 3:** M1 sau S3_E001: val e1.0 **0,8079** (GIỮ, +0,0223); hard ĐẠT **0,7588**; giờ thật một mình: 9/10 test ≤ 85,2 s, 1 test chạm hạn 100 s do lỗi (sửa ở S3_E002). M2 cuối phiên (S3_E002): val **0,8088**, hard ĐẠT 0,7588, giờ thật lớn nhất 72,3 s, holdout 0,8094.

### Các hướng đã thử

| Mã | Tên | Verdict | Điểm TB dev trước → sau | Ghi chú 1 dòng |
|---|---|---|---|---|
| S3_E001 | Giai đoạn 2 tách chồng lấn kiểu sparrow | **GIỮ** | 0,7648 → **0,7809** | 16 tăng / 0 giảm; bộ to chưa tăng ở effort 0.1 |
| S3_E002 | Sửa lỗi chèn mảnh ra ngoài tấm | HOÀN TÁC, nhận (an toàn thời gian) | 0,7809 → 0,7809 | tiny_huge 100 s → 34 s |

### Không nên thử lại

- Thu dần dải kiểu sparrow (đặt bộ n+1 bằng greedy trên dải dài rồi thu): 708 so với 712 trên 40 file, dừng thiếu 1,25 % chiều dài ở `set_000074`.
- Chỉnh nhỏ tham số tách (kiểm poles trước, 20 lượt thay 50, CD 1 mẫu, giữ mảnh dở của lấp rìa): đều nằm trong ±2 bộ trên 40 file.
- Thêm 16 góc xoay đều toàn cục cho giai đoạn 2: 213 → 209 trên `tune`.
- Chỉ tăng ngân sách giai đoạn 2: gấp 5 lần chỉ thêm 7 bộ / 40 file (+27 → +34), lại tốn giờ.

### Hướng đáng thử tiếp

(suy luận, chưa đo)
1. Xoay liên tục cục bộ (±1–5° quanh hướng hiện tại) cho mảnh đang chồng: tập 8 hướng cố định có thể là thứ chặn mật độ.
2. Bỏ bớt k bộ rồi tách lại cả n+1 từ bố cục kém đặc hơn, cho test bộ to (n_ub ≤ 20) nơi giai đoạn 2 gần như không tăng.
3. Điểm xuất phát khác tile (sparrow thuần từ greedy) cho test có n_ub nhỏ.
4. Phạt trong-tấm trong hàm mục tiêu thay vì chỉ kẹp vị trí (bài học từ lỗi S3_E002).

## Bước 0 (chuẩn bị phiên 3)

Ngày 2026-12-15, nhánh `research/s3-hybrid` tạo từ `8a4e635` (đầu nhánh phiên 2, mã solver = E010).

**Thiết kế giai đoạn 2** (`solver/src/sep.rs`, tự viết theo mô tả trong bài sparrow, không tải/chép mã sparrow hay jagua-rs):
- Điểm xuất phát: bố cục tốt nhất của tile (danh sách đầy đủ trước khi cắt còn n bộ, mỗi loại giữ tối đa (n+1)·q mảnh, trái trước). Thêm từng mảnh còn thiếu của bộ n+1 (to trước) vào chỗ phạt nhỏ nhất trong 200 mẫu + coordinate descent, cho phép chồng.
- Phạt một cặp: 0 nếu kernel chính xác `separated` (khe g = GAP = 1,0005 mm) nói tách; ngược lại = xấp xỉ độ xuyên sâu bằng **poles** (tối đa 12 hình tròn nội tiếp không chồng nhau mỗi loại), có đuôi suy giảm ε = 1 % kích thước, sàn ε, nhân √(√A_bao lồi,a · √A_bao lồi,b).
- Mỗi lượt: mọi mảnh đang chồng (thứ tự ngẫu nhiên theo seed) dời tới mẫu có phạt có trọng số nhỏ nhất (50 mẫu toàn tấm + 25 quanh chỗ cũ, 8 hướng xoay sẵn có, coordinate descent trên 3 mẫu tốt nhất). GLS: cặp còn chồng ×(1,2 … 2,0), cặp hết chồng ×0,95 về 1. Dừng một lần "tách" sau 3 lần × 50 lượt không cải thiện (mỗi lần quay về trạng thái tốt nhất).
- Hết chồng = mọi cặp cách ≥ 1,0005 mm theo kernel chính xác ⇒ `offer` kiểm lại toàn bộ ở GAP_CHECK = 1,0002 mm, ghi file, rồi thêm bộ n+2 từ chính trạng thái đó. Thất bại thì làm lại từ bố cục tốt nhất với seed khác cho tới hết ngân sách.
- **Ngân sách riêng:** giai đoạn 1 giữ nguyên ngân sách E010 (effort × 7·10⁸ work, không bị cắt); giai đoạn 2 thêm effort × `WORK2_FULL` = effort × 1,2·10⁹ work. Lượng việc giai đoạn 2 cộng thêm na·nb/512 mỗi lần kiểm tra chính xác (vòng lọc cạnh trong kernel không được đếm, làm test 256 đỉnh chậm gấp 2–3 lần mỗi work).
- **Hiệu chỉnh (đo, chạy một mình, commit làm việc trước S3_E001):** sau khi tính thêm na·nb/512: 0,019–0,031 µs/work trên 4 test (`extra_017_many_vertices_0`, `set_000943`, `set_000678`, `extra_036_needles_2`) ⇒ giai đoạn 2 ở effort 1.0 ≈ 23–37 s; cộng tile (tối đa 38,1 s) ⇒ dự kiến ≤ ~75 s một mình. Trước khi tính thêm, test 256 đỉnh chạy 0,074 µs/work và chạm hạn 100 s.
- **Thăm dò (đo, effort 1.0 cho giai đoạn 1, ngân sách giai đoạn 2 1,2·10⁹ trước khi sửa cách đếm, seed 1):** `extra_036_needles_2` 22 → 37 bộ (n_ub 62); `extra_017_many_vertices_0` 2 → 3 (n_ub 4); `set_000678` 33 → 33; `extra_026_single_piece_0` 1648 → 1648. Với ngân sách 10⁹ từ tile effort 0.1, `set_000943` 15 → 16 (checker: VALID, khe nhỏ nhất 1,000501 mm, phủ 79,1 %), cần ~7,8·10⁸ work giai đoạn 2.

**Luật 5b: vì sao bản đầu có thể yếu, và thí nghiệm nào dự kiến khắc phục**
- (1) Ở effort 0.1 (dev) giai đoạn 2 chỉ có 1,2·10⁸ work (~3–4 s), trong khi `set_000943` cần ~7,8·10⁸ ⇒ dev có thể không thấy lợi ích. Đây là rủi ro "ý tưởng chỉ có lợi khi chạy lâu" của PROTOCOL mục 3; vì thêm giai đoạn lặp mới nên mốc giữa phiên (val e1.0 + hard + giờ thật) là bắt buộc ngay sau S3_E001 và VERDICT của val e1.0 (so E010) cũng được ghi. Nếu dev e0.1 và val e1.0 cho verdict trái nhau thì báo người dùng, không tự chọn.
- (2) Tách hội tụ chậm và dao động mạnh (log `set_000943`: tổng phạt dao động 10³–10⁴ khi còn 2–6 mảnh chồng); lần thử đầu thường thất bại. Dự kiến khắc phục: tăng hiệu quả mỗi work (đánh giá rẻ hơn, chọn chỗ chèn bộ mới thông minh hơn, ví dụ chèn vào vùng trống lớn nhất), hoặc thêm góc xoay liên tục cho mảnh đang chồng.
- (3) Test gần đặc (n/n_ub > 0,9, ví dụ `extra_026`) gần như không thể thêm bộ; ngân sách ở đó chỉ tốn giờ (không hại điểm).

## Mốc

### M1 (phiên 3) · giữa phiên, sau S3_E001 (thêm giai đoạn lặp mới) · mã `bb8c63b`

File chạy là bản build của `bb8c63b` (commit kết quả `4815777` / `66d4a0f`). `git_dirty` của hard/giờ thật = true chỉ vì file kết quả val chưa commit và mã nháp S3_E002 (thu dải) đang sửa trong cây, chưa build vào `solver/target`.

| Tầng | Effort | Jobs | Điểm TB có trọng số | Tổng n | Hợp lệ | Giờ thật TB · lớn nhất | CPU TB · lớn nhất | Chạm hạn | So với mốc E010 |
|---|---|---|---|---|---|---|---|---|---|
| val (`experiments/S3_E001_val`) | 1.0 | 4 | **0,8079** | 1951 (E010: 1896) | 100/100 | 94,2 · 100,3 s | 93,3 · 100,0 s | **47** (song song) | **+0,0223**, CI95 [+0,0159; +0,0287], 51/49/0 → **VERDICT: GIỮ** |
| hard (`experiments/S3_E001_hard`) | 1.0 | 4 | **0,7588 (ĐẠT)** | 2607 (E010: 2521) | 81/81 | 79,5 · 100,0 s | 78,5 · 100,0 s | 10 (song song) | +0,0473, CI95 [+0,0302; +0,0668], 31/50/0 |
| 10 test chậm nhất của hard (`experiments/S3_E001_time`) | 1.0 | **1** | — | 167 | 10/10 | 68,8 · **100,0 s** | 68,1 · 98,5 s | **1** (một mình) | M3 phiên 2: lớn nhất 38,1 s |

- Không có dấu hiệu máy ngủ (giờ thật ≈ CPU ở mọi test).
- **Chạm hạn khi chạy song song (47/100 val, 10/81 hard):** 4 luồng làm mỗi tiến trình chậm ~1,3–1,5 lần, tile + giai đoạn 2 vượt 100 s. Kết quả các test đó bị cắt (vẫn hợp lệ) và phụ thuộc tải máy, nên điểm val/hard ở trên là **cận dưới hơi bi quan** của bản nộp (suy luận: chạy một mình thì giai đoạn 2 có đủ ngân sách).
- **Chạy một mình:** 9/10 test chậm nhất trong 55–85 s (lớn nhất `extra_017_many_vertices_0` 85,2 s, so với 38,1 s của E010). `extra_015_tiny_huge_2` **chạm hạn 100 s kể cả khi chạy một mình**: lỗi thật (mảnh cao > 1500 mm ở hướng 0° được chèn ra ngoài tấm với phạt 0, vòng tách báo thành công, kiểm tra cuối thất bại, lặp lại tới hạn). n = 0 giống E010 (n_ub 1), nên không mất điểm ở đây, nhưng lỗi có thể làm hỏng giai đoạn 2 ở mọi test có mảnh dài hơn 1500 mm ở hướng gốc. Sửa ở S3_E002.
- Nhóm trên hard (so M3 phiên 2): needles 0,347 → **0,558**, concave 0,452 → 0,501, many_vertices 0,556 → 0,639, circles_only 0,571 → 0,643, tiny_huge 0,625 → 0,625.
- Mốc `val_e1.json`, `hard_e1.json` chuyển sang S3_E001.

### M2 (phiên 3) · cuối phiên, bản S3_E002 · mã `da14106` (chạy ở commit `a2506ee`, chỉ khác tài liệu)

Effort 1.0, seed 1. Chạy **3 luồng** (M1 chạy 4 luồng, làm 47 test val chạm hạn).

| Tầng | Effort | Jobs | Điểm TB có trọng số | Tổng n | Hợp lệ | Giờ chạy mỗi test, s (giờ thật TB · lớn nhất / CPU TB · lớn nhất; N luồng) | Chạm hạn | So với mốc S3_E001 |
|---|---|---|---|---|---|---|---|---|
| val (`experiments/S3_E002_val`) | 1.0 | 3 | **0,8088** | 1952 (M1: 1951; E010: 1896) | 100/100 | 73,5 · 100,0 / 73,3 · 98,3; 3 luồng | 2 (`set_000201`, `set_000979`, song song) | +0,0008, CI95 [+0,0000; +0,0026], 1/99/0 → VERDICT HOÀN TÁC (không tăng; không kém hơn ⇒ hợp luật 5b) |
| hard (`experiments/S3_E002_hard`) | 1.0 | 3 | **0,7588 (ĐẠT)** | 2607 | 81/81 | 58,0 · 98,9 / 58,0 · 98,9; 3 luồng | 0 | +0,0000, 0/81/0 |
| 10 test chậm nhất của hard (`experiments/S3_E002_time`) | 1.0 | **1** | — | 1768 | 10/10 | 55,5 · **72,3** / 55,5 · 72,3; 1 luồng | 0 | M1: lớn nhất 100,0 s (lỗi tiny_huge); E010: 38,1 s |
| holdout (`experiments/S3_E002_holdout`, **chạy một lần**, `--confirm-holdout`) | 1.0 | 3 | **0,8094** | 2104 | 100/100 | 70,2 · 88,8 / 70,1 · 88,6; 3 luồng | 0 | E010 (M3 phiên 2): 0,7729 |

- Không có dấu hiệu máy ngủ: giờ thật / CPU ≤ 1,02 ở mọi test.
- Test tăng duy nhất trên val (`set_000616`, +0,048) là test M1 bị cắt vì chạm hạn khi chạy 4 luồng; sửa lỗi không đổi điểm ở đâu khác (đo được, dev 0/40/0 và hard 0/81/0).
- **Giờ thật chạy một mình:** lớn nhất **72,3 s** (`extra_017_many_vertices_0`), mọi test còn lại 50–60 s; còn ~48 s trước giới hạn 120 s. Danh sách 10 test chậm nhất lấy từ lượt hard này nên khác M1 (`extra_015_tiny_huge_2` không còn trong danh sách sau khi sửa lỗi; ở S3_E002 đo riêng 34,4 s).
- Chạy song song 3 luồng vẫn có test gần 100 s (CPU lớn nhất 98,3 s trên val): bench effort 1.0 nên giữ ≤ 3 luồng; số liệu dùng để nộp là số chạy một mình.

## Sàng lọc sau S3_E002 (không phải thí nghiệm, không dùng suất)

Để không tốn suất thí nghiệm cho ý thiếu bằng chứng, các biến thể được bật bằng biến môi trường trong một bản build riêng (`out/target_dbg`, mã không commit; bản lưu ở scratchpad) và chạy trên **40 file official không thuộc tầng nào** (chọn ngẫu nhiên seed 31 trong 738 file chưa dùng; danh sách ở scratchpad, không thêm manifest, không chạy lại `make_manifests.py`), effort 0.1, seed 1. Thước đo: tổng n (tile riêng được 685).

| Biến thể | Tổng n · bộ thêm so với tile (gs2 = 1,2·10⁸ work) | Ở gs2 = 6·10⁸ |
|---|---|---|
| Bản hiện tại (S3_E002) | 712 · +27 | 719 · +34 |
| Thu dần dải kiểu sparrow (đặt bộ n+1 bằng greedy trên dải dài, thu 12 mm/bước) | 708 · +23 | — |
| Kiểm poles trước, bỏ kiểm tra chính xác khi poles đã chồng | 713 · +28 | 719 · +34 |
| Lần tách ngắn hơn (20 lượt không cải thiện thay vì 50) | 710 · +25 | — |
| Lấp rìa giữ cả mảnh đã đặt của bộ dở (giai đoạn 2 chèn ít mảnh hơn) | 713 · +28 | 719 · +34 |

Trước đó, trên tập `tune` (12 file, effort 0.1): CD trên 1 mẫu thay vì 3: 213 → 212; thêm 16 góc xoay đều: 213 → 209; thu dải: 213 → 211. Với ngân sách tương đương effort 1.0, thu dải và bản hiện tại cho cùng n trên `set_000074`, `set_000503`, `set_000447`, `set_000735`; thu dải dừng ở 6075 mm trên `set_000074` (thiếu 1,25 % chiều dài).

**Kết luận sàng lọc (đo được):** mọi biến thể nằm trong ±2 bộ trên 40 test, không phân biệt được với nhiễu. Tăng ngân sách giai đoạn 2 gấp 5 lần chỉ thêm 7 bộ (+27 → +34): giai đoạn 2 chạm giới hạn mật độ của cách tách hiện tại, không phải giới hạn tốc độ. Không còn ý tưởng có bằng chứng ⇒ dừng phiên theo PROTOCOL mục 8 và chạy mốc cuối phiên.

## Kết luận phiên

Ngày 2026-12-15 → 16. Dùng **2/15** suất thí nghiệm. Dừng theo PROTOCOL mục 8 (hết ý tưởng có bằng chứng), không phải vì hết ngân sách hay 5 lần HOÀN TÁC.

- **Hướng lai có lợi thật (đo được):** giai đoạn 2 tách chồng lấn kiểu sparrow trên nền tile E010 tăng mọi tầng so với E010: dev e0.1 0,7648 → 0,7809; val e1.0 0,7856 → 0,8088; hard 0,7115 → 0,7588; holdout 0,7729 → 0,8094. Không test nào giảm trên dev/val/hard (giai đoạn 2 chỉ nhận bố cục có nhiều bộ hơn).
- **Lợi ích dồn vào nhóm yếu của tile:** needles 0,347 → 0,558; many_vertices 0,556 → 0,639; circles_only 0,571 → 0,643; concave 0,452 → 0,501. Test bộ to (n_ub ≤ 20) gần như không đổi.
- **Cái giá là thời gian:** giờ thật lớn nhất một mình 38,1 s → 72,3 s (vẫn dưới 120 s, còn ~48 s). Chạy song song 4 luồng làm nhiều test chạm hạn 100 s; bench effort 1.0 nên ≤ 3 luồng.
- **Một lỗi thật đã sửa (S3_E002):** chèn mảnh dài hơn 1500 mm ở hướng không vừa tấm, làm giai đoạn 2 lặp tới hạn. Nhận theo luật 5b (dev 0/40/0, val không kém hơn, hard 0/81/0).
- **Trần hiện tại (đo được):** ngân sách giai đoạn 2 gấp 5 chỉ thêm ~1 bộ / 6 test; năm biến thể đều trong nhiễu. Bước tiếp cần thay đổi về cấu trúc (xoay liên tục, gỡ bộ rồi tách lại, điểm xuất phát khác), không phải chỉnh tham số.
- **Bản nộp đề xuất:** S3_E002 (`da14106`), với `--deadline-s` thật. Chưa merge vào `main` (theo luật nhánh).

---

### S3_E002 · Sửa lỗi chèn mảnh ra ngoài tấm ở giai đoạn 2 (an toàn thời gian) · VERDICT HOÀN TÁC, nhận theo luật không-kém-hơn

| Ngày | Thời lượng | Commit (tag) | Tầng · effort · seed | Token |
|---|---|---|---|---|
| 2026-12-15 | 20 phút | `da14106` (`S3_E002`) | dev · 0.1 · 1 | ~10 k |

**Giả thuyết**
- Nguồn: M1 phiên 3, `extra_015_tiny_huge_2` chạm hạn 100 s khi chạy một mình. Log: `insert` đặt mảnh mới ở hướng 0; mảnh cao 3896 mm nằm ngoài tấm, không chạm gì nên phạt 0 và không bao giờ được dời; vòng tách báo hết chồng, `offer` thất bại, giai đoạn 2 lặp lại tới hạn.
- Giả thuyết: chèn ở hướng vừa tấm và dừng giai đoạn 2 khi kiểm tra cuối thất bại sẽ hết chạm hạn, không đổi n trên dev.
- Phản biện: có thể còn đường khác dẫn tới vòng lặp ít tốn work.
- Dự đoán và điều kiện hủy: dev Δ = 0 (không test dev nào có mảnh > 1500 mm ở hướng gốc); hủy nếu có test giảm hoặc xấu mới.

**Thay đổi** (đúng một thứ: chỗ chèn tạm và điều kiện dừng)
- `solver/src/sep.rs` `insert`: đặt tạm ở hướng đầu tiên vừa tấm; không hướng nào vừa thì trả false. `solver/src/main.rs`: false hoặc `offer` không tăng n sau khi tách thành công ⇒ dừng giai đoạn 2.

**Kết quả** (`experiments/S3_E002/result_dev.json`)

| Chỉ số | Mốc trước (S3_E001) | Sau | Δ |
|---|---|---|---|
| Điểm TB n/n_ub (có trọng số) | 0,7809 | 0,7809 | 0 |
| Ghép cặp: tăng / bằng / giảm | | 0 / 40 / 0, 0 xấu mới | CI95 [0; 0] |
| Hợp lệ | 40/40 | 40/40 | |
| Giờ chạy mỗi test, s (giờ thật TB · lớn nhất / CPU TB · lớn nhất; 7 luồng) | 11,7 · 16,0 / 11,4 · 15,6 | 13,8 · 19,2 / 12,9 · 17,4 | cùng lượng việc; chênh do tải máy |
| `extra_015_tiny_huge_2`, effort 1.0, một mình | 100,0 s (chạm hạn), n = 0 | **34,4 s**, n = 0 | hết chạm hạn |

**Quyết định**
- `VERDICT: HOÀN TÁC` (lý do do bench in ra: độ lệch trung bình +0,0000 không dương).
- **Nhận** theo luật cho thay đổi chỉ nhằm an toàn thời gian (PROTOCOL 5b, người dùng chốt 15/12/2026): cận dưới CI95 0 ≥ −0,002, không test xấu mới. Mốc `dev_e0.1` không đổi (bench không ghi đè), vẫn là kết quả của S3_E001 (giống hệt từng test).

**Ý tưởng tiếp**
- Thu dần dải kiểu sparrow (mã nháp đã viết, xem "Ý tưởng tiếp" của S3_E001).

### S3_E001 · Giai đoạn 2: tách chồng lấn kiểu sparrow trên nền tile E010 · GIỮ (dev và val e1.0)

| Ngày | Thời lượng | Commit (tag) | Tầng · effort · seed | Token |
|---|---|---|---|---|
| 2026-12-15 | ~2 giờ (viết + đo) | `bb8c63b` (`S3_E001`) | dev · 0.1 · 1 | ~60 k |

**Giả thuyết**
- Nguồn ý tưởng: sparrow (nesting_sota_2026.md mục 2.1): tách chồng lấn + GLS đạt 89–92 % trên strip packing; tile E010 chỉ phủ ~77 % (val).
- Giả thuyết: thêm giai đoạn 2 (mô tả ở "Bước 0") lên trên tile, với ngân sách riêng, tăng n trên một phần test mà không làm test nào giảm.
- Phản biện: ở effort 0.1, giai đoạn 2 chỉ có 1,2·10⁸ work (~3–4 s), trong khi thăm dò `set_000943` cần ~7,8·10⁸ để thêm một bộ ⇒ dev có thể không thấy gì.
- Dự đoán và điều kiện hủy: dev +0,005…+0,015, 0 giảm (tile giữ nguyên ngân sách, nên không thể giảm trừ khi chạm hạn); hủy nếu có test xấu mới (lỗi khe) hoặc có test giảm n.

**Thay đổi** (đúng một thứ: thêm giai đoạn 2; tile không đổi)
- `solver/src/sep.rs` (mới): poles, phạt cặp, lấy mẫu + coordinate descent, GLS, vòng tách.
- `solver/src/main.rs`: `stage2()` sau tile, ngân sách riêng effort × 1,2·10⁹ work; `Best` giữ danh sách mảnh đầy đủ làm điểm xuất phát.

**Kết quả** (`experiments/S3_E001/result_dev.json`)

| Chỉ số | Mốc trước (E010) | Sau (S3_E001) | Δ |
|---|---|---|---|
| Điểm TB n/n_ub (có trọng số) | 0,7648 | **0,7809** | **+0,0161** |
| Ghép cặp: tăng / bằng / giảm | | 16 / 24 / 0, 0 xấu mới | CI95 [+0,0072; +0,0264] |
| Tổng n | 784 | 802 | +18 |
| Hợp lệ | 40/40 | 40/40 | |
| Giờ chạy mỗi test, s (giờ thật TB · lớn nhất / CPU TB · lớn nhất; 7 luồng) | 4,0 · 6,3 / 3,5 · 5,6 | 11,7 · 16,0 / 11,4 · 15,6 | tốn thêm ~8 s CPU mỗi test ở effort 0.1 |

So sánh thêm: E010 ở effort 1.0 trên dev được 0,7777; S3_E001 ở effort 0.1 đã vượt mức đó (đo được, cùng seed 1).

**Nhận xét**
- ↑ `set_000753` 20 → 22 (n_ub 27), `set_000158` 26 → 28 (n_ub 34), `set_000664` 12 → 13, `set_000061` 12 → 13: thêm được bộ chủ yếu ở test có n_ub lớn (bộ nhỏ, mỗi bộ chỉ ~3 % tấm).
- = Các test trọng số lớn có bộ to (`set_000943` n_ub 20, `set_000876` 15, `set_000968` 10, `set_000139` 16) không đổi ở effort 0.1: mỗi bộ thêm là bước nhảy 5–10 % diện tích tấm, quá lớn cho 1,2·10⁸ work.
- ⚠ `git_dirty` = true chỉ vì `bench/baseline/smoke_e0.1.json` bị lần chạy smoke ghi đè trước đó (mốc smoke cũ là E001 của phiên 2); mã solver đã commit. Smoke: ĐẠT 8/8.
- ⚠ Hồ sơ trên `set_000943`: coordinate descent tốn ~67 % lượng việc giai đoạn 2.
- → Giai đoạn 2 là lợi ích lớn nhất kể từ E010; còn yếu ở bộ to.

**Quyết định**
- `VERDICT: GIỮ` (lý do do bench in ra: cận dưới khoảng tin cậy +0,0072 > ngưỡng 0,0020). Mốc `dev_e0.1` chuyển sang S3_E001.
- Thêm giai đoạn lặp mới ⇒ mốc giữa phiên M1: val e1.0 **VERDICT: GIỮ** (0,7856 → 0,8079), hard ĐẠT (0,7115 → 0,7588); dev và val cùng GIỮ nên không có xung đột verdict. Chi tiết và lỗi chạm hạn ở mục "Mốc".

**Hình** (vẽ cuối phiên bằng bản S3_E002, cùng số với S3_E001; effort 0.1, seed 1; checker VALID, khe nhỏ nhất 1,000501 mm):

![S3_E002 trên set_000753 (đổi nhiều nhất trên dev, +0,074): 22 bộ (E010: 20), phủ 80,2 %](experiments/S3_E001/layout_set_000753.png)

![S3_E002 trên set_000943: 15 bộ như E010 ở effort 0.1 (cần ngân sách giai đoạn 2 lớn hơn mới lên 16)](experiments/S3_E001/layout_set_000943.png)

**Ý tưởng tiếp**
- Thu dần dải (kiểu sparrow strip): đặt bộ n+1 bên phải tấm trên dải dài hơn, rồi thu từng bước nhỏ về 6000 mm; bằng chứng: lần thử thất bại kết thúc với 100+ mảnh chồng khi chèn cả bộ một lần (tune `set_000447`, `set_000503`, `set_000074`).
- Đã thử nhanh trên tập tune (không dùng để quyết định): CD trên 1 mẫu thay vì 3 (213 → 212 bộ) và 16 góc xoay đều (213 → 209): không có tín hiệu.

## Mẫu một mục thí nghiệm (sao chép, điền, đặt mục mới nhất lên trên cùng, ngay dưới đường kẻ này)

### S3_E000 · Tên ngắn của thay đổi · GIỮ / HOÀN TÁC

| Ngày | Thời lượng | Commit (tag) | Tầng · effort · seed | Token |
|---|---|---|---|---|
| 2026-12-15 | 40 phút | `abc1234` (`S3_E000`) | dev · 0.1 · 1 | ~8 k |

**Giả thuyết**
- Nguồn ý tưởng: _(mục nào, bằng chứng nào)_
- Giả thuyết: _(một câu, có thể kiểm bằng số)_
- Phản biện: _(vì sao có thể sai)_
- Dự đoán và điều kiện hủy: _(vd: dự đoán điểm TB +0,02; hủy nếu có test xấu mới hoặc CI cắt 0)_

**Thay đổi** (đúng một thứ)
- `solver/src/...`: _(đổi gì, vì sao chỉ đổi thứ này)_

**Kết quả** (`experiments/S3_E000/result_dev.json`)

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
