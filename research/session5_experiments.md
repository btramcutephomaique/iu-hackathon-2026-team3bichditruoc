# Nhật ký thí nghiệm (phiên 5: hướng và tài nguyên chờ người dùng chốt)

> Agent: đọc **khối Tóm tắt**, rồi mục thí nghiệm gần nhất (phần "Ý tưởng tiếp"). Luật đo: `docs/PROTOCOL.md`. Verdict lấy từ dòng `VERDICT:` của `bench.py`, không tự diễn giải lại.
> Mục thí nghiệm theo **Mẫu** ở cuối file. Viết ngắn, số liệu lấy từ `experiments/S5_Exxx/result_*.json`.
> Phiên 4 (S4_E001–S4_E010, bản tốt nhất S4_E008): `research/session4_experiments.md`, tóm tắt `research/session4_findings.md`. Khối tóm tắt dưới đây chỉ liệt kê thư mục `experiments/S5_*` (`python tools/exp_summary.py --all` để xem cả các phiên trước).

## Tóm tắt

<!-- SUMMARY:START -->
Mốc hiện tại (lần GIỮ gần nhất mỗi tầng): dev: S5_E003_ref, điểm 0.8102

| Mã | Tên | Tầng · effort | Verdict | Điểm TB (n/n_ub) | Δ so với mốc [CI95] | Hợp lệ | Commit |
|---|---|---|---|---|---|---|---|
| S5_E001 | combo song song tile+block, 2+2 luong | dev · 0.1 | HOÀN TÁC | 0.7935 | -0.0003 [-0.0019, +0.0009] | 40/40 | 1775529 (dirty) |
| S5_E002 | tile 4 luong roi block_solver --init tu bo cuc cua ta | dev · 0.1 | HOÀN TÁC | 0.7963 | +0.0026 [+0.0000, +0.0071] | 40/40 | f044d90 |
| S5_E003 | tile 50 s roi block_solver --init 50 s, 4 luong | dev · 1 | HOÀN TÁC | 0.8175 | +0.0073 [+0.0016, +0.0156] | 40/40 | fc01421 (dirty) |
| S5_E003_ref | S4_E008 mot minh 4 luong, 100 s | dev · 1 | GIỮ | 0.8102 | — | 40/40 | fc01421 |
| S5_E004 | block_solver mot minh 4 luong 100 s | dev · 1 | HOÀN TÁC | 0.8189 | +0.0087 [-0.0001, +0.0195] | 40/40 | 18884f3 |
<!-- SUMMARY:END -->

- **Bản tốt nhất chính thức (điểm xuất phát):** S4_E008 (tag `S4_E008`, luồng hợp tác, mặc định 2 luồng). dev e0.1 0,7938 · val e1.0 0,8179 (S4_E007, 2 luồng) · hard e1.0 0,7660 (S4_E006) · **holdout chưa chạy** (suất holdout còn nguyên) · giờ thật lớn nhất một mình 73,3 s (S4_E001; bản 2 luồng chưa đo lại một mình).
- **Mốc so sánh:** `bench/baseline/dev_e0.1.json` = S4_E008; `val_e1.json` = S4_E007; `hard_e1.json` = S4_E001.
- **Ngân sách thời gian:** 2 phút mỗi test. Trên laptop 4 nhân, 2 luồng có 5/100 test val chạm hạn 100 s. Số luồng phải chốt theo máy dùng để chấm.

### Các hướng đã thử

| Mã | Tên | Verdict | Điểm TB dev trước → sau | Ghi chú 1 dòng |
|---|---|---|---|---|
| S5_E001 | Combo tile 2 luồng + block 2 luồng, lấy n lớn hơn | HOÀN TÁC | 0,7938 → 0,7935 | so với ta 4 luồng; e0.1 thiệt block_solver (10 s) |
| S5_E002 | Tile rồi block_solver `--init` | HOÀN TÁC | 0,7938 → 0,7963 | e0.1: block chỉ 10 s |
| S5_E003 | Tile 50 s + block `--init` 50 s (e1.0) | HOÀN TÁC | 0,8102 → 0,8175 | cận dưới CI 0,0016 < 0,002 |
| S5_E004 | block_solver một mình 100 s (e1.0) | HOÀN TÁC | 0,8102 → 0,8189 | 11 tăng / 6 giảm; CI chạm 0 |

### Không nên thử lại

(phiên 5, đo được) kết hợp hai solver trong một lần chạy: song song chia luồng (S5_E001), nối tiếp với `--init` từ bố cục của ta (S5_E002, S5_E003; `--init` không thêm bộ nào so với block_solver tự chạy); đánh giá block_solver ở e0.1 (10 s, không đại diện).
(phiên 4, đo được) khởi động lại nhiều vòng theo seed (S4_E002); ô tuần hoàn dựng từ ngẫu nhiên rồi nén, thay 1b hoặc chia ngân sách với 1b, kể cả bản khớp tấm (S4_E003, S4_E004); gỡ k bộ bên phải rồi chèn lại k+1 ở giai đoạn 2 (S4_E005); khối nhiều bộ từ cặp 180° ở giai đoạn 1 (S4_E009); dò lưới (ax, bx) kỹ hơn (chẩn đoán S4_E009: +0,3 % mật độ); xoay tinh cục bộ; thu cột kiểu sparrow; nhiều cột hơn; giai đoạn 2 dạng dải; ô 2D cho khối nhiều hàng (mục "Sàng lọc sau S4_E001").
(phiên 4 sau E009, đo được, không tính suất) hướng lệch trục ở giai đoạn 2 (S4_E010); gỡ và xếp lại trong cửa sổ trống nhất; xếp từ tấm trống bằng tách (cùng n với tile); nhiễu đổi chỗ 2 mảnh lớn giữa các lượt tách (2159 so với 2161); nén dần n+1 theo chiều dải (đã đo 2 lần: 708/712, 2129/2150); tăng ngân sách hoặc tăng tốc lõi (effort 2.0: +4 bộ/40 file).
(từ phiên 3, đo được) chỉ tăng ngân sách giai đoạn 2; thu dần dải kiểu sparrow; chỉnh tham số tách nhỏ (kiểm poles trước, 20 lượt, CD 1 mẫu, giữ mảnh dở của lấp rìa); 16 góc xoay đều toàn cục. Chi tiết: `research/session3_experiments.md` mục "Sàng lọc sau S3_E002".

### Hướng đáng thử tiếp

(cuối phiên 5) (1) chọn bản nộp giữa S4_E008 và block_solver bằng số đo chắc hơn: val e1.0 4 luồng cả hai, hoặc thêm seed (dev đang trong khoảng nhiễu); (2) chọn solver theo đặc trưng test (oracle dev 0,8218, cần bộ phân loại không học trên dev); (3) máy chấm nhiều nhân hơn: ta đang bị cắt ở 100 s với 4 luồng/4 nhân. Mục (1)–(2) thuộc hướng combo đã hết suất, cần người dùng mở lại.

## Bước 0 (chuẩn bị phiên 5)

Ngày 2026-12-17, nhánh `research/s5` tạo từ `63f63c6` (đóng phiên 4; mã solver = S4_E008). Hướng nghiên cứu và tài nguyên mới (máy, nhân, mã đồng đội…) chờ người dùng nêu.

## Mốc

_(chưa có)_

## Kết luận phiên

Phiên 5 (17–18/12/2026), hướng: kết hợp solver của anh Nguyễn Gia Bình (`solver_cpp/`, block_solver C++) với S4_E008. 4 thí nghiệm, **0 GIỮ**. Bản tốt nhất chính thức **vẫn là S4_E008**. Holdout, val, hard không chạy vì phiên không có bản mới (PROTOCOL 6); suất holdout còn nguyên.

| Mã | Cấu hình | Tầng | Điểm | Δ [CI95] | T/B/G |
|---|---|---|---|---|---|
| S5_E001 | song song 2+2 luồng | dev e0.1 | 0,7935 | −0,0003 [−0,0019, +0,0009] | 1/38/1 |
| S5_E002 | ta rồi block `--init` | dev e0.1 | 0,7963 | +0,0026 [+0,0000, +0,0071] | 2/38/0 |
| S5_E003 | ta 50 s + block `--init` 50 s | dev e1.0 | 0,8175 | +0,0073 [+0,0016, +0,0156] | 9/30/1 |
| S5_E004 | block một mình 100 s | dev e1.0 | 0,8189 | +0,0087 [−0,0001, +0,0195] | 11/23/6 |

Mốc dev e1.0 (`dev_e1`, S4_E008 4 luồng 100 s): 0,8102.

- (đo được) Ở giờ thật 100 s, 4 luồng, block_solver ngang hoặc nhỉnh hơn ta (+0,9 điểm %, chưa qua ngưỡng nhiễu), thắng ở test bộ vừa và thua rải rác. Dev e0.1 (10 s) không đo được thế mạnh của nó.
- (đo được) `--init` từ bố cục của ta không thêm gì: các test combo E003 thắng đều là test block_solver một mình cũng thắng.
- (đo được) Ta 4 luồng trên laptop 4 nhân chạm hạn 100 s ở 39/40 test: ta bị cắt ở giờ thật.
- (suy luận, đọc mã) Các ý chính của block_solver (khối tuần hoàn bằng tách, init n+1 co giãn x, khởi động lại từ bố cục gần khả thi, mảnh nhỏ cuối) trùng phần lớn với ý ta đã thử ở phiên 3–4.
- Nếu phải nộp: hai bản trong khoảng nhiễu của nhau ở dev; quyết định cần thêm số (val e1.0 cả hai hoặc seed 2), chưa làm.

Chi tiết và hướng còn lại: `research/session5_findings.md`.

---

### S5_E004 · block_solver (anh Bình) một mình 100 s, 4 luồng, so với ta một mình 100 s · HOÀN TÁC

| Ngày | Thời lượng | Commit (tag) | Tầng · effort · seed | Token |
|---|---|---|---|---|
| 2026-12-18 | ~70 phút máy (lần đầu bị ngắt vì hết pin/hết gói, chạy lại từ đầu) | `18884f3` (`S5_E004`) | smoke e0.1; dev · **1.0** · 1 · jobs 1 (mốc `dev_e1`) | ~15 k |

**Giả thuyết**
- Nguồn ý tưởng: S5_E003 (block_solver nửa giờ đã thắng 9 test bộ vừa); người dùng: "lấy base code của anh kia".
- Giả thuyết: block_solver một mình 100 s, 4 luồng cho nhiều bộ hơn ta một mình 100 s.
- Phản biện: block_solver bỏ khối khi m·per_set > 160 và bỏ n+1 khi best·per_set > 2500, nên có thể thua ở test bộ nhỏ (n_ub lớn), chỗ tile mạnh.
- Dự đoán và điều kiện hủy: 0,812–0,818; hủy (đóng phiên) nếu HOÀN TÁC.

**Thay đổi**
- Không sửa mã. `out/block_solver.exe` build lại từ `solver_cpp/` ở HEAD (mã b9c0bdd + `atomic_write.hpp`, không có `--init`). Lệnh: `--solver "out/block_solver.exe --threads 4"`, hạn mặc định 100 s.

**Kết quả** (`experiments/S5_E004/result_dev.json`)

| Chỉ số | Mốc: S4_E008 4 luồng 100 s | Sau: block_solver 4 luồng 100 s | Δ |
|---|---|---|---|
| Điểm TB n/n_ub (có trọng số) | 0,8102 | 0,8189 | +0,0087 |
| Tổng n | 821 | 826 | +5 |
| Ghép cặp: tăng / bằng / giảm | | 11 / 23 / 6 | CI95 [−0,0001, +0,0195] |
| Hợp lệ | 40/40 | 40/40 | 0 xấu mới |
| Nhóm đuôi tệ nhất | `max log_reflex` 0,800 | `max types` 0,765 | |
| Giờ chạy mỗi test, s (giờ thật TB · lớn nhất / CPU TB · lớn nhất; 4 luồng) | 100,0 · 100,0 / 357,1 · 392,9 | 100,1 · 100,1 / (block_solver báo `clock()` = giờ thật trên Windows, không phải CPU) | |

smoke e0.1 (jobs 7): ĐẠT 8/8 (điểm 0,7570, thấp hơn combo 0,7824 vì 10 s không đủ cho block_solver).
`VERDICT: HOÀN TÁC` ("chưa đủ bằng chứng: +0,0087, [−0,0001, +0,0195], 11 tăng / 6 giảm").

**Nhận xét**
- ↑ `set_000791` 6→7, `set_000139` 13→14, `set_000900` 16→17, `set_000753` 22→23, `set_000253`, `set_000158`, `set_000000`, `set_000136`, `set_000746`, `set_000707`, `set_000250` (+1). Đủ cả 9 test combo E003 thắng: phần thắng của E003 là do block_solver tự làm, không phải do `--init` (đo được, so từng test).
- ↓ `set_000004` 14→13, `set_000638` 18→17, `set_000869` 24→23, `set_000400` 30→29, `set_000352` 35→34, `set_000678` 35→34. Giảm rải rác ở n_ub 17–43, không chỉ ở test bộ nhỏ.
- → Trần "chọn bên tốt hơn mỗi test" (oracle ta / block_solver, không đạt được nếu không biết trước): 0,8218. Combo E003 (0,8175) và block_solver một mình (0,8189) đều nằm dưới trần này và cả hai đều sát ngưỡng nhiễu.
- ⚠ `cpu_s` của block_solver không dùng được (đo `clock()`); `deadline_hits` luôn 0 (STATS ghi cứng).

**Quyết định**
- HOÀN TÁC theo verdict. Không có mã để revert. Bản tốt nhất chính thức vẫn S4_E008. 4 HOÀN TÁC liên tiếp (E001–E004) → dừng phiên theo chỉ dẫn người dùng.

**Ý tưởng tiếp**
- Xem "Kết luận phiên".

---

### S5_E003 · Nối tiếp chia giờ thật: tile 50 s rồi block_solver `--init` 50 s (4 luồng), so với tile một mình 100 s · HOÀN TÁC

| Ngày | Thời lượng | Commit (tag) | Tầng · effort · seed | Token |
|---|---|---|---|---|
| 2026-12-18 | ~2,5 giờ máy | `fc01421` (`S5_E003`) | smoke e0.1; dev · **1.0** · 1 · jobs 1 (mốc mới `dev_e1` = S5_E003_ref) | ~25 k |

**Giả thuyết**
- Nguồn ý tưởng: S5_E001/E002 (dev e0.1 không đo được thế mạnh giờ thật của block_solver); đối chứng 100 s 10 file (block_solver ≥ ta ở cả 10).
- Giả thuyết: ở ngân sách thật (100 s, 4 luồng), ta 50 s + block_solver `--init` 50 s cho nhiều bộ hơn ta 100 s.
- Phản biện: ta mất nửa giờ (giai đoạn 2 cần chuỗi dài, S4_E002); block_solver chỉ còn 50 s.
- Dự đoán và điều kiện hủy: ≥ +0,005 dev e1.0, ≥ 5 test tăng; hủy nếu ≥ 2 test giảm.

**Thay đổi** (đúng một thứ so với S5_E002: chia giờ thật thay vì effort)
- `solver_combo/combo.py`: `--split 0.5`: ta `--deadline-s 50`, block_solver `--deadline-s (100 − đã dùng − 2)` với `--init`; khởi động block_solver ngay khi ta xong, chấm bố cục của ta trong lúc đó. Áp lại mã `--init` của S5_E002.
- Mốc mới: chạy S4_E008 một mình `--threads 4` dev e1.0 `--jobs 1` (`experiments/S5_E003_ref`), thành `bench/baseline/dev_e1.json`.

**Kết quả** (`experiments/S5_E003/result_dev.json`, `experiments/S5_E003_ref/result_dev.json`)

| Chỉ số | Mốc: S4_E008 4 luồng 100 s | Sau: combo 50 + 50 s | Δ |
|---|---|---|---|
| Điểm TB n/n_ub (có trọng số) | 0,8102 | 0,8175 | +0,0073 |
| Tổng n | 821 | 829 | +8 |
| Ghép cặp: tăng / bằng / giảm | | 9 / 30 / 1 | CI95 [+0,0016, +0,0156] |
| Hợp lệ | 40/40 | 40/40 | 0 xấu mới |
| Nhóm đuôi tệ nhất | `max log_reflex` 0,800 | `max max_piece_frac` 0,791 (từ 0,814) | |
| Giờ chạy mỗi test, s (giờ thật TB · lớn nhất / CPU TB · lớn nhất; 4 luồng) | 100,0 · 100,0 / 357,1 · 392,9 (39/40 chạm hạn) | 99,9 · 101,5 / 242,9 · 248,0 | |

`VERDICT: HOÀN TÁC` ("chưa đủ bằng chứng: +0,0073, [+0,0016, +0,0156], 9 tăng / 1 giảm"): cận dưới CI 0,0016 < `noise_margin` 0,002, và có 1 test giảm nên không dùng được nhánh (b).

**Nhận xét**
- ↑ `set_000791` 6 → 7 (n_ub 8, trọng số 13), `set_000139` 13 → 14 (trọng số 43), `set_000158`, `set_000136`, `set_000253`, `set_000746`, `set_000250`, `set_000000`, `set_000707` mỗi test +1. Bench không lưu bên nào thắng (n_us/n_bn), nên chưa tách được phần do `--init` với phần block_solver tự làm.
- ↓ `set_000678` 35 → 34 (n_ub 43, trọng số 1): test bộ nhỏ, chỗ tile mạnh, ta mất nửa giờ.
- ⚠ Mốc A: ta 4 luồng trên laptop 4 nhân chạm hạn 100 s ở 39/40 test (CPU 357 s/test), tức ta bị cắt. Đây là điều kiện nộp thật trên máy này.
- → (đo được) Ở 100 s, chia nửa giờ cho block_solver hơn ta chạy một mình khoảng +1 % (+8 bộ / 40 test), gần ngưỡng nhưng chưa qua `noise_margin`. (suy luận) block_solver mạnh hơn ta trên mỗi giây ở test bộ vừa (n_ub 8–40).

**Quyết định**
- HOÀN TÁC theo verdict; mã revert, tag `S5_E003` giữ mã. Bản tốt nhất chính thức vẫn S4_E008. Hướng "kết hợp hai solver" đã dùng hết 3/3 suất mà chưa GIỮ → **bỏ hướng** (PROTOCOL 5b).

**Ý tưởng tiếp**
- (theo người dùng) đọc kỹ mã hai bên tìm cải tiến thử nhanh, nền của anh Bình hoặc của ta; không có thì dừng phiên. Ứng viên rẻ nhất: đo block_solver một mình 100 s 4 luồng trên dev e1.0 so với mốc `dev_e1` (không cần sửa mã, ~70 phút).

---

### S5_E002 · Tile (4 luồng) rồi block_solver `--init` từ bố cục của ta (điểm xuất phát tách n+1) · HOÀN TÁC

| Ngày | Thời lượng | Commit (tag) | Tầng · effort · seed | Token |
|---|---|---|---|---|
| 2026-12-18 | ~50 phút | `S5_E002` | smoke, dev · 0.1 · 1 · jobs 1 | ~30 k |

**Giả thuyết**
- Nguồn ý tưởng: `docs/KICKSTART_S5.md` mục 2 ý 2; S5_E001: chia 2+2 luồng ≈ dồn 4 luồng cho ta, nên thử nối tiếp thay vì song song.
- Giả thuyết: chạy solver của ta đủ 4 luồng (giống mốc), rồi block_solver 4 luồng lấy bố cục n của ta làm điểm xuất phát cho một nửa số lượt tách n+1; hai solver rơi vào hai vùng khác nhau nên n+1 dễ hơn.
- Phản biện: bố cục tile của ta đã gần chặt, tách n+1 từ đó có thể kẹt như giai đoạn 2 của ta; ở e0.1 block_solver chỉ có 10 s.
- Dự đoán và điều kiện hủy: dev ≥ 3 test tăng, 0 giảm (≥ +0,004); hủy nếu có test giảm hoặc xấu mới.

**Thay đổi** (đúng một thứ: bố cục của ta làm điểm xuất phát n+1 của block_solver)
- `solver_cpp/block_solver.cpp`: `--init FILE` đọc bố cục (piece_id + đỉnh/tâm), tìm góc bằng Procrustes, quy về lưới 0,5° gần nhất trong hai họ góc (0 và góc min-bbox), đặt trùng trọng tâm đỉnh. Lệch do làm tròn góc đo được ≤ 0,16 mm (`set_000260`). Vòng n+1: `goal = max(best, n_ext) + 1`; khi `goal = n_ext + 1`, nửa số lượt (theo `(id + k) & 1`) tách từ bố cục ngoài.
- `solver_combo/combo.py` `--mode seq` (mặc định): tile_solver `--threads 4`, xong thì block_solver `--threads 4 --init <bố cục của ta>`; chấm cả hai bằng checker, giữ n lớn hơn.

**Kết quả** (`experiments/S5_E002/result_dev.json`; smoke ĐẠT 8/8)

| Chỉ số | Mốc trước (S4_E008, 4 luồng) | Sau | Δ |
|---|---|---|---|
| Điểm TB n/n_ub (có trọng số) | 0,7938 | 0,7963 | +0,0026 |
| Ghép cặp: tăng / bằng / giảm | | 2 / 38 / 0 | CI95 [+0,0000, +0,0071] |
| Hợp lệ | 40/40 | 40/40 | 0 xấu mới |
| Nhóm đuôi tệ nhất | | `max max_piece_frac` 0,791 (không đổi) | |
| Giờ chạy mỗi test, s (giờ thật TB · lớn nhất / CPU TB · lớn nhất; 4 luồng, nối tiếp) | 73,4 · 92,0 / 101,2 · 115,9 (jobs 7) | 36,2 · 48,9 / 90,9 · 131,6 (jobs 1) | |

`VERDICT: HOÀN TÁC` ("chưa đủ bằng chứng: +0,0026, [+0,0000, +0,0071], 2 tăng / 0 giảm").

**Nhận xét**
- ↑ `set_000297` 16 → 17 và `set_000136` 28 → 29, cả hai do block_solver. Kiểm thêm 1 lần chạy không `--init` (`COMBO_NOINIT=1`): `000136` vẫn 29 (block_solver tự làm được), `000297` chỉ 16. Vậy chỉ 1 test có dấu hiệu là nhờ `--init`, và block_solver không tất định nên đây vẫn chưa chắc.
- So với S5_E001 (song song 2+2): `000260` lấy lại 26 (ta đủ 4 luồng); `000746` mất 30 → 29 (block_solver 4 luồng lần này không ra 30; không tất định).
- ⚠ Ở e0.1 block_solver chỉ có 10 s đồng hồ, còn phần của ta tính theo lượng việc (~20–25 s 4 luồng). Chế độ này thiệt cho block_solver. Thế mạnh đo được của anh (đối chứng 100 s: +5 bộ / 10 file) nằm ở ngân sách giờ thật dài; dev e0.1 không đo được điều đó.
- → (đo được) Ở e0.1, bố cục của ta làm điểm xuất phát chỉ thêm nhiều nhất 1 bộ / 40 test so với block_solver tự chạy. (suy luận) Phần thắng thật của block_solver phải đo ở 100 s.

**Quyết định**
- HOÀN TÁC theo verdict: mã quay về S5_E001 (`git revert`); tag `S5_E002` giữ mã `--init`. Bản tốt nhất chính thức vẫn S4_E008. Hướng "kết hợp hai solver" đã dùng 2/3 suất (PROTOCOL 5b).

**Ý tưởng tiếp**
- Thí nghiệm thứ 3 của hướng phải đo được thế mạnh giờ thật của block_solver: so ở ngân sách 100 s (sàng lọc 40 file, `--jobs 1`; ~70 phút mỗi cấu hình), ví dụ ta cắt còn ~50 s rồi block_solver `--init` ~50 s, so với ta chạy một mình 100 s.

---

### S5_E001 · Combo: chạy song song tile_solver (2 luồng) và block_solver (2 luồng), lấy bố cục hợp lệ n lớn hơn · HOÀN TÁC

| Ngày | Thời lượng | Commit (tag) | Tầng · effort · seed | Token |
|---|---|---|---|---|
| 2026-12-17 | ~40 phút | `1775529` (`S5_E001`) | smoke, dev · 0.1 · 1 · jobs 1 | ~25 k |

**Giả thuyết**
- Nguồn ý tưởng: `docs/KICKSTART_S5.md` mục 2 ý 1; đối chứng 10 file (block_solver 223 bộ, S4_E008 218, không file nào kém).
- Giả thuyết: chạy song song hai solver (mỗi bên một nửa số luồng) rồi lấy bố cục hợp lệ có n lớn hơn cho n ≥ max(hai bên) trên từng test.
- Phản biện: hai bên tranh nhân/bộ đệm; block_solver dừng theo đồng hồ thật nên chạy chung yếu đi; máy chấm có thể ít nhân. Ở dev e0.1 phần của ta tất định theo lượng việc nên combo ≥ S4_E008 gần như chắc chắn: dev không đo được rủi ro tranh nhân, phải đo thêm ở 100 s.
- Dự đoán và điều kiện hủy: dev e0.1 +0,01 trở lên, 0 test giảm; hủy nếu có test xấu mới. Ở 100 s (10 file đối chứng), combo 2+2 luồng ≥ 223 bộ; nếu combo 1+1 luồng < 223 thì ghi rõ cần ≥ 4 nhân.

**Thay đổi** (đúng một thứ)
- `solver_combo/combo.py` (mới): ghi sẵn file rỗng; chạy hai solver song song, mỗi bên `--threads` = tổng/2 (mặc định 4 → 2 + 2); bên nào xong thì chấm `checker.check_solution(strict=True)`, nếu hợp lệ và n lớn hơn thì thay file đích bằng `os.replace`. Solver Rust (S4_E008) và `block_solver` (Bước 0) giữ nguyên.

**Kết quả** (`experiments/S5_E001/result_dev.json`; smoke ĐẠT 8/8, +1 bộ ở `extra_023_one_type_40_0`)

| Chỉ số | Mốc trước (S4_E008, **4 luồng**, jobs 7) | Sau (combo 2 + 2 luồng, jobs 1) | Δ |
|---|---|---|---|
| Điểm TB n/n_ub (có trọng số) | 0,7938 | 0,7935 | −0,0003 |
| Ghép cặp: tăng / bằng / giảm | | 1 / 38 / 1 | CI95 [−0,0019, +0,0009] |
| Hợp lệ | 40/40 | 40/40 | 0 xấu mới |
| Nhóm đuôi tệ nhất | | `max max_piece_frac` 0,791 | |
| Giờ chạy mỗi test, s (giờ thật TB · lớn nhất / CPU TB · lớn nhất; 4 luồng tổng) | 73,4 · 92,0 / 101,2 · 115,9 (jobs 7, tranh nhân) | 19,2 · 22,3 / 42,9 · 46,7 | |

`VERDICT: HOÀN TÁC` ("độ lệch trung bình −0,0003 không dương"). Kết quả ghi khi cây git bẩn (chỉ `bench/baseline/smoke_e0.1.json` do smoke ghi mốc), mã solver = commit `1775529`.

**Nhận xét**
- ↑ `set_000746` 29 → 30: block_solver thắng.
- ↓ `set_000260` 26 → 25: không phải lỗi wrapper. Mốc dev là S4_E008 **4 luồng**; trong combo phần của ta chỉ 2 luồng (work 6,3·10⁸ so với 1,27·10⁹; chạy riêng 2 luồng cũng ra 25, đo lại 3 lần với các cờ khác nhau, cùng work).
- ⚠ Ở e0.1 block_solver chỉ có 10 s đồng hồ (hạn × effort), còn phần của ta tính theo lượng việc: dev e0.1 thiệt cho anh Bình. Đối chứng 100 s trên 10 file (Bước chuẩn bị) cho block_solver 2 luồng ≥ ta 2 luồng ở cả 10 file.
- → (đo được) Cùng tổng 4 luồng, ở e0.1, chia 2 + 2 cho hai solver ≈ dồn 4 luồng cho solver của ta (−0,0003, trong nhiễu). (suy luận) Ở 100 s, kết quả có thể khác vì block_solver mạnh lên theo giờ thật; chưa đo.

**Quyết định**
- HOÀN TÁC theo verdict: bản tốt nhất chính thức vẫn S4_E008. `solver_combo/combo.py` không phải bản nộp; giữ trong cây làm công cụ đo (không ảnh hưởng solver nào).

**Ý tưởng tiếp**
- Đo giờ thật 100 s trên 10 file đối chứng: combo 2 + 2 và 1 + 1 luồng (~35 phút, chờ người dùng đồng ý) để biết combo có ≥ max(hai bên) khi tranh nhân thật không.
- S5_E002 (KICKSTART ý 2): bố cục của ta làm điểm xuất phát n+1 cho block_solver.

---

## Mẫu một mục thí nghiệm (sao chép, điền, đặt mục mới nhất lên trên cùng, ngay dưới đường kẻ này)

### S5_E000 · Tên ngắn của thay đổi · GIỮ / HOÀN TÁC

| Ngày | Thời lượng | Commit (tag) | Tầng · effort · seed | Token |
|---|---|---|---|---|
| 2026-12-15 | 40 phút | `abc1234` (`S5_E000`) | dev · 0.1 · 1 | ~8 k |

**Giả thuyết**
- Nguồn ý tưởng: _(mục nào, bằng chứng nào)_
- Giả thuyết: _(một câu, có thể kiểm bằng số)_
- Phản biện: _(vì sao có thể sai)_
- Dự đoán và điều kiện hủy: _(vd: dự đoán điểm TB +0,02; hủy nếu có test xấu mới hoặc CI cắt 0)_

**Thay đổi** (đúng một thứ)
- `solver/src/...`: _(đổi gì, vì sao chỉ đổi thứ này)_

**Kết quả** (`experiments/S5_E000/result_dev.json`)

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
