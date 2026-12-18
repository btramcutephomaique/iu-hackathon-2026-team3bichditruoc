# Phân tích block_solver v2 (anh Bình, nhánh `experiment/periodic-block-compression-v2`) và đề xuất cải tiến

Ngày 18/12/2026. Chỉ đọc mã và số đo có sẵn; **không chạy solver/bench** (bench S6_E001 đang đo giờ thật). Phân biệt: **[đo]** = số lấy từ file kết quả có sẵn; **[suy luận]** = đọc mã, chưa kiểm.

Trạng thái bench S6_E001 lúc viết: `out/s6_e001_s1.log` mới có dòng đầu (chưa test nào xong), `experiments/S6_E001/` chưa tồn tại. Phần "số đo S6" để trống, bổ sung sau.

## 0. v2 khác gì bản đã đo ở phiên 5?

[đo, diff] v2 (`D:\HIU_v2\solver`, commit `72eb573`) **cùng thuật toán** với `solver_cpp/` (b9c0bdd): `engine.hpp`, `sparrow.hpp`, `geom.hpp` giống hệt; `main.cpp` chỉ được tách thành `seed_solver.hpp`; `block_solver.cpp` chỉ đổi 2 dòng include/ghi file. Khác biệt duy nhất đáng kể: **v2 gốc dùng `std::rename`** ([block_solver.cpp:151](../../HIU_v2/solver/block_solver.cpp), [seed_solver.hpp:~187](../../HIU_v2/solver/seed_solver.hpp)). Bản vá (`out/v2src/atomic_write.hpp`) giống `solver_cpp/`.

⇒ Kỳ vọng S6_E001 ≈ S5_E004 (dev e1.0, 4 luồng, seed 1: **0,8189**, tổng 826 bộ, so S4_E008 0,8102 / 821 bộ; CI [−0,0001, +0,0195]). Nếu S6_E001 lệch xa, nguyên nhân là nhiễu giờ thật/đua luồng, không phải mã. Đây cũng là một phép đo độ lệch giữa lần chạy.

## 1. Pipeline (đã đọc)

| Bước | Mã | Ghi chú |
|---|---|---|
| Hạn giờ | `T_end = deadline_s·min(1,effort)` ([block_solver.cpp:59](../../HIU_v2/solver/block_solver.cpp)) | đồng hồ thật, mặc định 100 s |
| n_ub | `(L+1)(W+1)/set_area` (:84) | cận diện tích, không đạt được |
| Luồng 0: legacy | :483–510, giới hạn lượng việc `leg=0,04·1,8e9`, ≤ T_end/2 | cho n khởi điểm (4–5 s trong P003) |
| Pha khối (`frac=0,4` T_end) | :511–534; mỗi luồng 2 khối, cỡ m theo `pref={2,4,3,2,4,3,1,2}` | `optimize_block` :284: Engine tuần hoàn x, chu kỳ P, co 2 %→0,1 % + `separate`; xen kẽ cặp 180° |
| Lát khối | `offer_tiles` :347 (60 pha) | **nguồn n chính**, xem 2.1 |
| Pha n+1 (60 % còn lại) | :536–574; mọi luồng cùng đích `goal=best+1` | init từ khối (co/giãn x, :359) 75 %, từ lời giải n 25 %; 70 % lần sau khởi từ `near` (≤4 bố cục gần khả thi, :402–409) + hoán 0–3 mảnh lớn |
| Tách chồng lấn | `Engine::separate` (engine.hpp:511): GLS trọng số, 150 mẫu toàn cục+cục bộ, `descend`, 720 bậc góc/họ (0,5°) | lõi kiểu sparrow, cực AVX2 (`pole_loss` :187) |
| Kiểm cuối | `valid()` :111 bằng đa giác **gốc**, GAP_CHECK 1,0002; ghi với GAP 1,0005 | an toàn khe tốt (min_gap đo được ≥ 1,0005) |

## 2. Điểm yếu cụ thể

### 2.1 Hiệu năng / giải thuật

1. **[đo, P003] Phần lớn bộ đến từ pha khối, không phải pha tách n+1.** `ablation.json`/`ablation_seeds.json` (26 lượt, deadline 50 s): `t_best` trung vị = **20–40 % giờ**, 0/26 lượt có lần cải thiện cuối sau 80 % giờ; 11/26 lượt có kết quả cuối là "lát khối" (mốc đúng 10,0 s/20,0 s = cuối vòng khối), 7 là legacy, chỉ ~8 là "tách". Tức 60 % giờ (pha n+1) hiếm khi thêm bộ. Mã khớp: pha khối kết thúc ở 0,4·T_end (:511).
2. **[đo] Luồng gần như vô ích.** P003 hướng 6: 1 luồng 216 vs 4 luồng 218 bộ (12 file). Mã: 4 luồng cùng đích `best+1`, cùng `pool`, cùng `near` (:539–573); `Stop` còn hủy lượt khi luồng khác đạt `goal` (engine.hpp:42). Hệ quả: **máy chấm nhiều nhân sẽ ít giúp**; đa dạng cấu trúc mới giúp.
3. **[suy luận] Đa dạng khối phụ thuộc số luồng.** Mỗi luồng chỉ làm 2 khối; với 4 luồng ra m = 2,4,4,3,3,1,2,2 (8 khối); 1 luồng chỉ m = 2 và 4; 2 luồng m ∈ {2,4,4,3}. Kết quả nhạy với `hardware_concurrency` (:587), mặc định lấy hết, trên máy chấm không biết.
4. **[suy luận] Chọn khối theo `P/m` thuần (:547), bỏ qua ước số.** n+1 có thể không chia hết cho m; `init_from_block` (:359) lấy `goal/m+3` chu kỳ rồi cắt, phần lẻ để `separate` vá. Không ưu tiên khối có `m | goal`.
5. **[đo, dev S5_E004 vs S4_E008] Thua rải rác ở test bộ nhiều (n_ub 17–43)**: set_000004 (−1), 000638, 000869, 000400, 000352, 000678 (mỗi cái −1). Thắng ở test bộ vừa (000791 +1 trên n_ub=8 → +0,125, 000139, 000900, 000753, 000253, 000158, 000000, 000136, 000746, 000707, 000250 …). Oracle max(ta, block) chỉ 0,8218, cao hơn block một mình 0,003: **kết hợp không còn đáng**.
6. **[đo] Test n_ub nhỏ có đòn bẩy lớn:** 13/40 test dev có n_ub ≤ 16; 1 bộ = 0,06–0,14 điểm. Block 100 s hòa S4_E008 ở 12/13 (chỉ 000791 +1, 000139 +1) → trần có thể do giải thuật (khối tuần hoàn x với m ≤ 4 là cấu trúc "dải"), không do giờ.
7. `legacy` (:483) làm luồng 0 mất ~4–5 s và phụ thuộc lượng việc cố định, nhưng ở e1.0 kết quả cuối ít khi là legacy ([đo] 7/26 ở 50 s, hầu hết bị khối vượt sau). Không phải nút thắt.
8. `brick` (gạch so le, :415) tắt mặc định; P003 hướng 3: không lần nào vượt. Đừng mở lại.

### 2.2 Phương sai giữa seed

- **[đo, P003 `ablation_seeds`]** 5 file × 2–3 seed: khoảng (max−min) TB **0,4 bộ/file** (000447: 31/30/31, 000735: 15/14/14, còn lại bằng nhau).
- **[đo]** Tổng 40 file: P003 (macOS i5 2 nhân) **832** bộ, S5_E004 (Windows, cùng 40 file, cùng mã) **826**: chênh 6 bộ giữa hai máy/lượt (0,7 %).
- **[suy luận]** Solver **không tái lập theo seed**: tranh luồng + hạn giờ thật + `Stop` hủy theo luồng khác. Seed 1 và seed 2 của S6_E001 vì vậy là hai mẫu độc lập của cùng cấu hình; dùng làm thước nhiễu. Nhiễu cỡ ±3–6 bộ/40 file (±0,004–0,007 điểm TB). **Mọi cải tiến < ~+6 bộ/40 file không phân biệt được với nhiễu nếu chỉ chạy một lần.**

### 2.3 Bền vững (sustainability)

| # | Rủi ro | Mã | Mức |
|---|---|---|---|
| S1 | `std::rename` không ghi đè trên Windows ⇒ **n = 0 trên mọi test** (đã gặp). Máy chấm là Windows ⇒ mất hết | block_solver.cpp:151, seed_solver.hpp ghi file | **nghiêm trọng**, đã có vá |
| S2 | `-march=native` (Makefile) + nhánh `__AVX2__` (engine.hpp:13,189). Chép exe sang CPU không có AVX2/FMA ⇒ lỗi lệnh bất hợp pháp (thậm chí trước dòng ghi file rỗng :601) ⇒ n=0. Biên dịch trên máy chấm thì ổn, nhưng không biết có cho biên dịch không | Makefile; engine.hpp | cao |
| S3 | Số luồng = `hardware_concurrency()` (:587), không tính hạn mức cgroup/affinity: container 2 CPU báo 64 luồng ⇒ 64 luồng chia 2 CPU, mỗi khối nhận 1/32 CPU, pha khối (40 s) có thể không xong khối nào ⇒ chỉ còn legacy. [suy luận, chưa đo] | :587 | cao nếu máy chấm là container |
| S4 | Hạn giờ: `Stop::operator()` chỉ kiểm đồng hồ mỗi 16 lần gọi (engine.hpp:51); P003 đo lớn nhất 103,2 s; luồng 0 còn chạy legacy với hạn riêng. Không có "người gác" cứng: một vòng dài (vd `best_pair` 36×9×… `too_close`, hoặc `valid()` O(n²) ở máy chậm) có thể vượt. Biên 120−100 = 20 s, ổn trên laptop, mỏng trên máy chậm gấp 3–4 | engine.hpp:42; seed_solver | trung bình |
| S5 | Hòa thì thắng theo thời gian, v2 luôn dùng đủ 100 s (S5_E004: 100,1 s ở 40/40 test). [đo] 23/40 test dev hòa n với S4_E008. Nếu nhóm khác cũng hòa n, v2 thua ở tiêu chí phụ | :536 (vòng chỉ dừng khi hết giờ hoặc `goal>n_ub`) | trung bình, phụ thuộc cách BTC xếp hạng |
| S6 | `cpu_s` báo bằng `clock()` (Windows = giờ thật), `deadline_hit` ghi cứng false (:610): bench không phát hiện máy ngủ; không có `t_best` trong STATS | :610 | thấp (chỉ đo) |
| S7 | Khe: GAP 1,0005 khi tách, kiểm bằng đa giác gốc ở 1,0002; `min_gap` đo được ≥ 1,0005 ở 40/40 | seed_solver.hpp:21–22, block_solver.cpp:111 | tốt |
| S8 | Ca extra/hard: `use_blk` chỉ khi `n_ub>=3 && min_period()<L/2` (:516); ca bộ khổng lồ (n_ub 1–2) chỉ có legacy + n+1. Có `if best*per_set>2500 return` (:535) bỏ pha n+1 khi quá nhiều mảnh. P003 mới chạy `hard` ở **effort 0,1** (81/81 hợp lệ), chưa e1.0; chưa đo `extra` ở giờ thật | :516, :535 | cần đo |

## 3. Đề xuất, xếp theo (kỳ vọng ÷ rủi ro)

Quy ước đo: sàng lọc 40 file dev ở giờ rút gọn (xem 4), rồi dev e1.0 một lần cho ứng viên còn lại. Mọi mục dưới đều **không trùng** "Không nên thử lại" (không khởi động lại theo seed như S4_E002; không ô 2D nhiều hàng; không gạch so le; không combo hai solver; không chỉ tăng giờ/tốc độ).

### Nhóm A: vận hành, không đổi điểm kỳ vọng nhưng bắt buộc

**A1. Ghi file nguyên tử cho Windows.** Dùng `out/v2src/atomic_write.hpp`. Rủi ro: không. Đo: đã đo (n>0).

**A2. Người gác cứng + giờ an toàn.** Luồng gác: tại `T_end+6 s` (không phụ thuộc đồng hồ vòng lặp) `std::_Exit(0)` sau khi file đã ghi nguyên tử. Giả thuyết: loại hẳn rủi ro vượt 120 s. Có thể sai: `_Exit` giữa lúc đang `write` (đã ghi qua tmp + MoveFileEx nên file cũ vẫn hợp lệ; đã kiểm bằng thiết kế). Dự đoán: 0 thay đổi n; giờ lớn nhất ≤ T_end+6. Đo: chạy 3 file ở `--deadline-s 20` rồi cố ý chèn `sleep` giả lập; cần máy rảnh.

**A3. Số luồng an toàn.** `threads = clamp(hardware_concurrency, 1, 8)` và tôn trọng `--threads`; đề xuất thêm kiểm affinity (`GetProcessAffinityMask`/`sched_getaffinity`). Giả thuyết: tránh S3. Có thể sai: nếu máy chấm thật sự nhiều nhân thì cắt ở 8 mất chút (nhưng mục 2.1.2 nói luồng 5–8 gần như không thêm). Đo: chạy 4 file với `start /affinity 1` (1 nhân) và 2 nhân, so n với 4 nhân; **để sau khi bench xong**.

**A4. Bản dựng không phụ thuộc CPU.** Biên dịch `pole_loss` bản AVX2 bằng `__attribute__((target("avx2")))` + chọn lúc chạy (`__builtin_cpu_supports("avx2")`), phần còn lại `-O3` chung (không `-march=native`), kèm nhánh vô hướng đã có. Giả thuyết: chạy được trên mọi x86-64. Có thể sai: bản vô hướng chậm hơn (chưa đo, ước ~1,3–2× ở `pole_loss`) ⇒ giảm n. Đo: build `-O3 -mno-avx2` và so với native trên 40 file ở e0,25: đo hệ số mất, không cần thắng.

**A5. Ghi `t_best`, `n`, số luồng, giờ CPU thật (GetProcessTimes) vào dòng STATS.** Không đổi giải thuật, nhưng cho `bench.py` dữ liệu để thiết kế A... (B1 dưới đây) và phát hiện máy ngủ.

### Nhóm B: chọn lại cách dùng giờ (kỳ vọng nhỏ–vừa, rủi ro thấp)

**B1. Dừng sớm có điều kiện (xử lý hòa).** Dừng khi `clk > 0,5·T_end` và không có cải thiện n trong max(0,25·T_end, 2×t_best)... hoặc `n==n_ub`. Giả thuyết: mất ≤ 1 bộ/40 file nhưng giờ TB từ 100 s xuống ~60–70 s ⇒ thắng các lần hòa n. Có thể sai: đo trong P003 cho thấy 0/26 lượt cải thiện cuối sau 80 % giờ ở deadline 50 s, nhưng ở 100 s với 4 luồng chưa có dữ liệu `t_best`; một cú nhảy muộn (vd 000735: 15 ở 38 s trên deadline 50 s) sẽ mất. Dự đoán: tổng n −0…−2/40, giờ TB −30…−40 %. Đo: cần A5 (hoặc `--set log=1`) trên 40 file dev e1.0 một lần để lấy phân bố `t_best` thật, rồi chọn ngưỡng sao cho 0 mất trên 40 file; **giá trị chỉ có nếu BTC thật sự xét thời gian khi hòa** (đề: có; mức ưu tiên so với n thấp hơn).

**B2. Đổi tỷ lệ giờ khối : tách (`--set frac=...`).** Dữ liệu 2.1.1 cho thấy khối là nguồn n chính còn pha tách hiếm đóng góp: tăng `frac` 0,4→0,6–0,7 và/hoặc tăng số vòng khối/luồng (`rounds=2`→3–4, :519) để có thêm khối đa dạng. Giả thuyết: thêm 1–3 bộ/40 file. Có thể sai: pha tách là thứ cứu các file mà khối không đủ (000791 +1 từ "tách"); giảm nó có thể mất các bộ đó. Dự đoán: +0…+4 bộ/40; dự đoán yếu vì phương sai 3–6 bộ. Đo: `--set frac=0.6` không cần sửa mã, sàng lọc.

**B3. Ưu tiên khối có `m | goal` (hoặc `goal mod m` nhỏ) khi chọn `pool[j]`** (:547–566). Giả thuyết: giảm phần lẻ phải vá bằng tách. Có thể sai: P/m nhỏ nhất vẫn quan trọng hơn ước số. Dự đoán +0…+2 bộ/40. Rẻ (sửa một khóa sắp xếp).

### Nhóm C: giải thuật (kỳ vọng lớn hơn nhưng rủi ro cao, chỉ sau A/B)

**C1. Khối được chọn theo n thực, không theo P/m.** Với mỗi khối trong `pool`, đã có `offer_tiles` (n thực sau 60 pha). Nâng cấp: dùng n thực làm tiêu chí chính + "dư tại hai đầu" (L − n·P/m) để chọn khối và hướng `init_from_block`. Giả thuyết: khối có P/m lớn hơn chút nhưng chia khít L tốt hơn khối "chặt nhất". Có thể sai: thu P/m luôn tốt hơn. Dự đoán +0…+3 bộ/40.

**C2. Chuyên biệt hóa test n_ub ≤ 16 (13/40 dev; đòn bẩy 0,06–0,14 điểm/bộ).** Với n_ub nhỏ, dành 1–2 luồng cho cấu trúc ngoài "dải x tuần hoàn": khởi tạo `n+1` không tuần hoàn (đặt mảnh lớn bằng cặp 180° + `separate` toàn tấm nhiều strike hơn), vì khối m ≤ 4 chiếm 1/3 tấm. Giả thuyết: thêm +1 bộ ở 2–4/13 file nhỏ ⇒ +0,3…+0,5 điểm % TB. Có thể sai: S4 đã thấy tile của ta (cấu trúc tự do) hòa block ở test này, tức trần có thể là thật chứ không phải do cấu trúc. Dự đoán: +0…+3 bộ trên 13 file nhỏ. Đo: sàng lọc trên 13 file nhỏ của dev + 13 file nhỏ khác của val (n_ub ≤ 16), 3 lượt. Chi phí cao nhất.

**C3. Nâng đa dạng khi kẹt (không phải khởi động lại theo seed).** Khi `S.near` không có phần tử mới sau X s, một luồng dựng khối mới (m, seed khác) và nạp vào `pool` thay vì tiếp tục xáo `near` (:551–562). Khác S4_E002 ở chỗ giữ chuỗi `best+1` và chỉ bổ sung khối. Rủi ro: gần với "khởi động lại nhiều vòng theo seed" ở mức ý; nếu 3 lượt đo đều hòa, bỏ.

### Không nên làm (đã đóng bởi dữ liệu có sẵn)

Thêm luồng để tăng n (2.1.2); gạch so le (P003 h.3); ô 2D / nhiều hàng; nén dải; cặp 180° bắt buộc (P003 2b: mật độ khối +0,005 nhưng n bằng nhau); combo với S4_E008 (oracle chỉ +0,003); nâng ngân sách x2 (+0,34 %).

## 4. Cách đo nên dùng (nhiễu quyết định thiết kế)

- Nhiễu ±3–6 bộ/40 file ⇒ mỗi cấu hình ở 40 file cần **≥ 3 lượt** để thấy +6; nếu muốn thấy +2 bộ cần ~8 lượt (suy luận từ độ lệch 0,4 bộ/file và ±6 giữa hai máy).
- Solver bị chặn theo giờ thật ⇒ không thể song song hóa bench mà giữ nguyên chế độ 4 luồng. Đề xuất proxy: **`--effort 0.25` (T_end = 25 s), `--threads 4`, `--jobs 1`**, 40 file = 17 phút/lượt; kiểm proxy bằng tương quan n từng file với S5_E004 (e1.0) trước khi tin. Lưu ý S5: e0.1 (10 s) đã được chứng minh không đại diện cho block_solver. Phương án rẻ hơn khi chỉ cần A/B so cấu hình: 2 luồng, `--jobs 2`, effort 0.25.
- Công tắc `--set` cho phép thử B2 (`frac`), `mmax`, `elite`, `pat`, `ng`, `nl`, `pair` mà không sửa mã.
- Theo CLAUDE.md: sàng lọc → dev e1.0 → val/hard e1.0 một lần cuối.

## 5. Số đo S6_E001 (bổ sung sau)

_(chưa có lúc viết: `out/s6_e001_s1.log` chỉ có dòng đầu; `experiments/S6_E001/result_dev.json` chưa tồn tại)_

## 6. Thứ tự đề xuất

1. A1, A2, A3, A5 (an toàn nộp bài), không cần đo điểm; A4 đo hệ số mất.
2. B2 (`frac`, không sửa mã) và B3 (một dòng) sàng lọc cùng lúc với đo seed của S6.
3. B1 sau khi có `t_best` thật (A5).
4. C1, C2 nếu A/B không đủ; C3 cuối.

Giả thiết lớn nhất cần kiểm trước khi đầu tư: **pha n+1 (60 % giờ) hiếm thêm bộ** (2.1.1). Số liệu từ P003 ở 50 s/12–14 lượt, trên macOS; cần xác nhận ở e1.0 trên máy này bằng `t_best` (A5).
