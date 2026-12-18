# Nhật ký thí nghiệm (phiên 6: block_solver v2 của anh Bình làm baseline, làm cho bền, rồi tìm cải tiến)

> Agent: đọc **khối Tóm tắt**, rồi mục thí nghiệm gần nhất (phần "Ý tưởng tiếp"). Luật đo: `docs/PROTOCOL.md`; hướng phiên: `docs/KICKSTART_S6.md`. Verdict lấy từ dòng `VERDICT:` của `bench.py` hoặc `tools/seed_verdict.py` (so ≥ 2 seed mỗi bên), không tự diễn giải lại.
> Mục thí nghiệm theo **Mẫu** ở cuối file. Viết ngắn, số liệu lấy từ `experiments/S6_Exxx/`.
> Phiên 5 (S5_E001–S5_E004): `research/session5_experiments.md`, tóm tắt `research/session5_findings.md`. Phiên 4: `research/session4_experiments.md`. Khối tóm tắt dưới đây chỉ liệt kê `experiments/S6_*` (`python tools/exp_summary.py --all` để xem cả các phiên trước).

## Tóm tắt

<!-- SUMMARY:START -->
Mốc hiện tại (lần GIỮ gần nhất mỗi tầng): dev: S6_E003, điểm 0.8218

| Mã | Tên | Tầng · effort | Verdict | Điểm TB (n/n_ub) | Δ so với mốc [CI95] | Hợp lệ | Commit |
|---|---|---|---|---|---|---|---|
| S6_E001 | v2 anh Binh seed1 4 luong | dev · 1 | HOÀN TÁC | 0.8194 | +0.0092 [+0.0004, +0.0202] | 40/40 | 5a8decb |
| S6_E001 | v2 hop le hard e0.1 | hard · 0.1 | ĐẠT | 0.7612 | — | 81/81 | 2b7482c |
| S6_E001b | v2 anh Binh seed2 4 luong | dev · 1 | GIỮ | 0.8230 | +0.0128 [+0.0043, +0.0233] | 40/40 | 5a8decb (dirty) |
| S6_E002 | van hanh seed1 | dev · 1 | HOÀN TÁC | 0.8202 | +0.0100 [+0.0018, +0.0203] | 40/40 | 4e80a16 |
| S6_E003 | them khoi khi ket seed1 | dev · 1 | GIỮ | 0.8218 | +0.0116 [+0.0025, +0.0225] | 40/40 | 12c3023 |
<!-- SUMMARY:END -->

- **Bản tốt nhất chính thức:** từ phiên 6 là block_solver v2 (`solver_cpp/`, commit gốc `72eb573` của anh Nguyễn Gia Bình + vá ghi file nguyên tử), 4 luồng, 100 s. Dev e1.0 hai seed: 0,8194 / 0,8230 (tổng n 827 / 831). S4_E008 (Rust, `solver/`) là bản tốt nhất cũ: dev e1.0 4 luồng 0,8102 (một seed). **Holdout chưa chạy** (suất còn nguyên).
- **Mốc so sánh phiên 6:** cặp `experiments/S6_E001/result_dev.json` + `experiments/S6_E001b/result_dev.json` (v2, dev e1.0, seed 1 và 2, `--threads 4 --jobs 1`). Verdict bằng `tools/seed_verdict.py` (gộp trung bình ≥ 2 seed mỗi bên, `noise_margin_seeds` = 0,0025). `bench/baseline/dev_e1.json` vẫn là S4_E008 (không ghi đè; mọi lượt dev e1.0 phiên 6 chạy với `--no-save`).
- **Nhiễu (đo được):** v2 seed 2 − seed 1 trên dev e1.0: +0,0036 CI95 [−0,0005, +0,0085], 6 tăng / 32 bằng / 2 giảm (mỗi file lệch ≤ 1 bộ). Một lượt dev e1.0 ≈ 67 phút (40 × 100 s).

### Các hướng đã thử

| Mã | Tên | Verdict | Điểm TB dev trước → sau | Ghi chú 1 dòng |
|---|---|---|---|---|
| S6_E003 | dựng thêm khối khi kẹt (`more=1`) | HOÀN TÁC (mã giữ, tắt) | 0,8212 (TB 2 seed) → 0,8212 (seed 1) | sàng lọc +2 bộ/40; CI [−0,0017, +0,0031] |
| S6_E002 | vận hành (gác giờ, luồng, AVX2 lúc chạy, STATS) | giữ vì an toàn (số chưa đủ luật, 1 seed) | 0,8212 (TB 2 seed) → 0,8202 | CI [−0,0036, +0,0012]; mọi file trong khoảng 2 seed mốc |

### Không nên thử lại

(phiên 5, đo được) kết hợp hai solver trong một lần chạy: song song chia luồng (S5_E001), nối tiếp với `--init` (S5_E002, S5_E003); đánh giá block_solver ở e0.1 (10 s, không đại diện).
(P003 của anh Bình, đo ở 50 s) gạch so le (`brick`); cặp 180° bắt buộc ở mọi khối; thêm luồng để tăng n (1 luồng 216 vs 4 luồng 218 bộ/12 file).
(phiên 4, đo được) khởi động lại nhiều vòng theo seed (S4_E002); ô tuần hoàn dựng từ ngẫu nhiên rồi nén (S4_E003, S4_E004); gỡ k bộ rồi chèn lại k+1 (S4_E005); khối nhiều bộ từ cặp 180° ở giai đoạn 1 của tile (S4_E009); ô 2D cho khối nhiều hàng; nén dải; tăng ngân sách hoặc tăng tốc lõi đơn thuần (effort 2.0: +4 bộ/40 file).
(từ phiên 3) chỉ tăng ngân sách giai đoạn 2; thu dần dải kiểu sparrow; 16 góc xoay đều toàn cục. Chi tiết: `research/session3_experiments.md`, `research/session4_experiments.md`.

### Hướng đáng thử tiếp

Theo `docs/KICKSTART_S6.md` mục 3 và `research/s6_v2_analysis.md` mục 3: A (vận hành) → B (cải tiến rẻ) → C (một hướng lớn).

## Bước 0 (nhận baseline v2)

Ngày 2026-12-18, nhánh `research/s6` tạo từ `5a8decb` (đóng phiên 5).

- `solver_cpp/` thay bằng v2 (`72eb573`) + `atomic_write.hpp`; `main.cpp` thay bằng `seed_solver.hpp`. Exe biên dịch từ đây có phần mã máy giống hệt `out/block_solver_v2.exe` đã đo (so `objdump -d`). Nguồn và khác biệt: `solver_cpp/README.md`; khai báo: `DECLARATIONS.md`.
- Công cụ mới `tools/seed_verdict.py`: verdict từ trung bình ≥ 2 seed mỗi bên, dùng đúng `bench.decide()`; ngưỡng `verdict.noise_margin_seeds` = 0,0025 trong `bench/config.json` (= nhiễu một seed 0,0036 / √2). Ghi trong PROTOCOL mục 5c.

**S6_E001 / S6_E001b: v2 (dev, effort 1.0, `--threads 4`, `--jobs 1`)**, so với mốc cũ `dev_e1` = S4_E008 4 luồng (0,8102, một seed). Đo trước khi commit mã vào `solver_cpp/` (commit ghi trong file kết quả là `5a8decb`; exe nằm ở `out/`, git-ignored).

| Chỉ số | S6_E001 (seed 1) | S6_E001b (seed 2) |
|---|---|---|
| Tổng n (40 file) | 827 | 831 |
| Điểm TB n/n_ub (có trọng số) | 0,8194 | 0,8230 |
| Nhóm đuôi (TB) | 0,8233 | 0,8259 |
| So S4_E008: Δ [CI95], tăng/bằng/giảm | +0,0092 [+0,0004, +0,0202], 12/22/6 | +0,0128 [+0,0043, +0,0233], 12/25/3 |
| Verdict bench (so S4_E008) | HOÀN TÁC (chưa đủ bằng chứng) | GIỮ (cận dưới +0,0043 > 0,002) |
| Hợp lệ · khe nhỏ nhất | 40/40 · 1,0005 mm | 40/40 · 1,0005 mm |
| Giờ chạy mỗi test, s (giờ thật TB · lớn nhất / "CPU" TB · lớn nhất; 4 luồng) | 100,1 · 100,1 / 100,0 · 100,1 | 100,1 · 100,1 / 100,0 · 100,1 |

"CPU" của v2 đo bằng `clock()`, trên Windows là giờ thật, nên không phát hiện được máy ngủ (sửa ở bước 1). Hai seed khác nhau ở 8/40 file, mỗi file ±1 bộ: `set_000253` 23/22, `000869` 23/24, `000746` 30/31, `000638` 17/18, `000330` 30/29, `000678` 34/35, `000207` 18/19, `000681` 26/27 (n_ub 22–43; không file n_ub ≤ 16 nào lệch).

**Kiểm hợp lệ `hard` effort 0,1** (`experiments/S6_E001/result_hard.json`, exe `out/s6/base.exe` = v2 vá, `--threads 4`, `--jobs 1`, seed 1, commit `2b7482c`): **ĐẠT, 81/81 hợp lệ**, điểm TB 0,7612 (extra 45/45: 0,7082; official nặng 16/16: 0,7926; tile_cases 20/20: 0,8553). Giờ thật TB 9,1 · lớn nhất 10,1 s / "CPU" (= giờ thật) TB 9,1 · lớn nhất 10,1 s; 4 luồng. Khe nhỏ nhất 1,0005 mm. Nhóm yếu: `extra:concave` 0,506, `tiny_huge` 0,625, `circles_only` 0,643. Không so được với mốc `hard_e1` (S4_E001, e1.0). `hard`/`extra` ở effort 1.0 để dành mốc cuối phiên.

Kết luận Bước 0: nhận v2 làm baseline phiên 6 (hai seed dev e1.0 đều ≥ S4_E008, một seed qua ngưỡng; hard e0,1 81/81 hợp lệ).

## Mốc

_(chưa có; val/hard e1.0 và holdout chỉ chạy ở mốc cuối, chờ người dùng xác nhận)_

## Kết luận phiên

_(chưa có)_

---

### S6_E003 · Bước 3 (C3): dựng thêm khối khi kẹt trong pha n+1 (`more=1`) · HOÀN TÁC (giữ mã, mặc định tắt)

| Ngày | Thời lượng | Commit (tag) | Tầng · effort · seed | Token |
|---|---|---|---|---|
| 2026-12-19 | ~2,5 giờ | `12c3023` (`S6_E003`) | sàng lọc 40 file chưa dùng e0.25 · 2 seed; dev 1.0 · seed 1 | ~50 k |

**Giả thuyết**
- Nguồn: phân bố `t_best` (S6_E002): sau pha khối (0,4·T_end) gần như không còn cải thiện; pha n+1 chỉ thử lại trên kho khối cũ.
- Giả thuyết: khi kẹt `stall`·T_end (0,12) giây, luồng lẻ (hoặc luồng đơn, xen kẽ) dựng thêm 1 khối m khác, lát nó và đưa vào kho n+1 → thêm bộ ở file nhỏ (trọng số dev lớn).
- Phản biện: lấy bớt giờ của tách n+1 (vốn là nguồn cuối ở 15/40 file); khối mới thường không tốt hơn khối cũ (P/m gần như bằng nhau ở lần thử tay).
- Dự đoán: +6–10 bộ/40 file ở sàng lọc; dev +0,003. Điều kiện hủy: sàng lọc < +5 bộ hoặc cận dưới CI dev âm.
- B2 (`frac=0.6`), B3 (`div`) bỏ theo yêu cầu người dùng đi thẳng bước 3; B1 chỉ mô phỏng (S6_E002).

**Thay đổi** (`solver_cpp/block_solver.cpp`, mặc định không đổi)
- Tùy chọn `more` (0), `stall` (0,12): luồng dựng khối giới hạn mỗi lần thử n+1 ở `stall`·T_end để còn quay lại kiểm "kẹt"; khi kẹt và còn ≥ T_blk/2 giây thì dựng khối m = `pref[...]`, `optimize_block` T_blk/2, `offer_tiles`, thêm vào kho.
- Tùy chọn `div` (B3, 0 = tắt) cũng nằm trong commit này, chưa đo.
- Kiểm tay `set_000876` e0.15 1 luồng: bản đầu không bao giờ dựng thêm (lần thử n+1 chiếm hết giờ) → thêm giới hạn thời gian mỗi lần thử; bản sửa dựng khối m=3 ở 10,8 s.

**Kết quả**

| Chỉ số | Mốc | S6_E003 | Δ |
|---|---|---|---|
| Kiểm proxy: dev e0.25 (base2, seed 1) so với dev e1.0 (TB 3 lượt) | 818 bộ | | 31/40 file trùng n, tương quan điểm 0,85 → dùng được để sàng lọc |
| Sàng lọc 40 file chưa dùng, e0.25, 4 luồng, seed 1 / 2 | 720 / 720 (base2) | 723 / 721 | +2 bộ TB (7 file khác, 6 tăng · 1 giảm ở một seed) — dưới ngưỡng ~6–10 |
| dev e1.0 seed 1: tổng n · điểm TB · TB có trọng số | 827 / 831 (S6_E001/b) | 829 · 0,8212 · 0,8218 | |
| `seed_verdict.py` so TB 2 seed v2 (A = seed 1 lặp đôi) | | +0,0006 CI95 [−0,0017, +0,0031], 4 / 32 / 4 | **HOÀN TÁC** (chưa đủ bằng chứng) |
| So S6_E002 (cùng nền vận hành, 1 seed) | | +0,0016 [−0,0029, +0,0064], 3 / 36 / 1 | HOÀN TÁC |
| Hợp lệ | 40/40 | 40/40 | |
| Giờ chạy mỗi test, s (giờ thật TB · lớn nhất / CPU TB · lớn nhất; 4 luồng) | 100,1 · 100,1 / 385,5 · 398,7 | 100,1 · 100,1 / 392,3 · 398,5 | |

- Dòng `VERDICT: GIỮ` của `bench.py` là so với mốc cũ S4_E008 (+0,0116), không phải so với v2 → không dùng.

**Quyết định**
- HOÀN TÁC theo `seed_verdict.py`: mức tăng nằm trong nhiễu seed. Mã giữ lại sau tùy chọn, mặc định `more=0` (bản nộp không đổi hành vi). Seed 2 không chạy (tín hiệu sàng lọc dưới ngưỡng, người dùng yêu cầu rút ngắn).

**Ý tưởng tiếp**
- Hướng "thêm khối" chỉ cho +2 bộ/40 ở 25 s: kho khối không phải nút thắt. Legacy vẫn là nguồn cuối ở 17/40 file → nút thắt là chất lượng bước tách n+1 (vượt n của legacy), không phải số khối.

---

### S6_E002 · Bước 1 vận hành: gác hạn giờ, giới hạn luồng, AVX2 chọn lúc chạy, STATS có t_best · GIỮ vì an toàn (số chưa đủ luật: 1 seed, cận dưới CI −0,0036 < −0,0025)

| Ngày | Thời lượng | Commit (tag) | Tầng · effort · seed | Token |
|---|---|---|---|---|
| 2026-12-18 | ~2 giờ | `4e80a16` (`S6_E002`) | smoke e0.1 · dev 1.0 · seed 1 (seed 2 bỏ theo yêu cầu người dùng rút ngắn) | ~60 k |

**Giả thuyết**
- Nguồn: KICKSTART_S6 mục 3 bước 1; rủi ro S2–S6 trong `research/s6_v2_analysis.md`.
- Giả thuyết: các thay đổi vận hành không đổi điểm (trong nhiễu) và loại rủi ro vượt giờ, CPU lạ, container ít CPU.
- Phản biện: bỏ `-march=native` làm chậm lõi (tự động véc-tơ hóa AVX2 ở chỗ khác ngoài `pole_loss`), có thể mất 1–2 bộ/40.
- Dự đoán và điều kiện nhận (PROTOCOL 5b/5c): cận dưới CI ≥ −0,0025, không test xấu mới, 40/40 hợp lệ.

**Thay đổi** (một gói vận hành, không đổi thuật toán)
- `solver_cpp/runtime.hpp` (mới), `block_solver.cpp`, `engine.hpp`: người gác `_Exit` ở T_end + 8 s (≤ 116 s) sau khi lấy khóa ghi file; luồng = min(`--threads` hoặc 8, CPU theo affinity/cgroup); build không `-march=native`, `pole_loss` chọn AVX2+FMA lúc chạy; STATS có `work` (số lần đánh giá vị trí), CPU thật, `deadline_hit` (người gác bắn), `wall_s`, `t_best`, `hist`. `bench.py` lưu thêm trường `stats`.
- Kiểm tay: bản cài treo giả (`-DS6_TEST_HANG`) thoát ở 11,0 s với T_end 3 s, file hợp lệ n = 15; `start /affinity 3` → 2 luồng; thông lượng đo xen kẽ cặp (12 file × 2 lượt, 1 luồng): bản chung 0,975–0,987× native, bản `x86-64-v3` ≈ native (đo theo lô trước đó nhiễu ±15 %, không dùng).

**Kết quả** (`experiments/S6_E002/result_dev.json`, `verdict_dev.json`)

| Chỉ số | Mốc v2 (S6_E001, 2 seed) | S6_E002 (1 seed) | Δ |
|---|---|---|---|
| Tổng n | 827 / 831 | 827 | |
| Điểm TB n/n_ub | 0,8194 / 0,8230 (gộp 0,8212) | 0,8202 | −0,0010 so với TB 2 seed, CI95 [−0,0036, +0,0012] |
| Ghép cặp so TB 2 seed: tăng / bằng / giảm | | 2 / 32 / 6 | mọi file lệch đều là ±0,5 bộ ở 8 file vốn dao động giữa 2 seed mốc |
| So từng seed mốc | | +0,0007 [−0,0015, +0,0040] 1/38/1 (seed 1); −0,0028 [−0,0071, +0,0003] 1/34/5 (seed 2) | |
| Hợp lệ · khe nhỏ nhất · người gác bắn | 40/40 · 1,0005 | 40/40 · 1,0005 · 0/40 | |
| Giờ chạy mỗi test, s (giờ thật TB · lớn nhất / CPU TB · lớn nhất; 4 luồng) | 100,1 · 100,1 / (clock = giờ thật) | 100,1 · 100,1 / 385,5 · 398,7 | CPU thật nay đo được (≈ 3,9 nhân) |

**Phân bố `t_best` (S6_E002, 40 file dev, e1.0)** — dữ liệu cho bước 2 (`out/s6/tbest.py`):
- t_best/T_end: trung vị 0,20, p75 0,41, p90 0,45, lớn nhất 0,72. Nguồn lần cải thiện cuối: legacy 17/40, tách n+1 15/40, lát khối 7/40, tách tiếp 1/40.
- Nếu dừng ở 50 % T_end: mất 3 bộ (3 file: `set_000158` 29 ở 71,7 s, `set_000753` 23 ở 68,5 s, `set_000943` 16 ở 55,7 s); ở 70 %: mất 1; ở 80 %: mất 0. Dừng ở 40 % mất 15 (pha khối kết thúc ở 0,4·T_end).
- → Pha n+1 (60 % giờ) thêm bộ sau 50 % giờ ở đúng 3/40 file: xác nhận ở e1.0 nhận định của P003.

**Quyết định**
- Luật nhận thay đổi vận hành (PROTOCOL 5b/5c): cận dưới CI −0,0036 < −0,0025 ⇒ **chưa nhận** theo số. `seed_verdict.py` (A = 1 seed lặp đôi): `VERDICT: HOÀN TÁC (do lech trung binh -0.0010 khong duong)`.
- Lưu ý: chỉ 1 seed nên CI chứa cả nhiễu seed của ứng viên; cả 40 file đều nằm trong khoảng [min, max] của 2 seed mốc.
- Quyết định (người dùng yêu cầu rút ngắn và làm tiếp đến bước 3): **giữ** gói vận hành làm nền cho bước 2–3, vì là yêu cầu an toàn nộp bài và không đổi thuật toán; ghi rõ là verdict số chưa đạt. Mốc so sánh điểm vẫn là cặp S6_E001/S6_E001b (cùng thuật toán).

**Ý tưởng tiếp**
- B1 dừng sớm: luật "dừng khi t ≥ 0,8·T_end" mất 0 bộ trên 40 file; "t ≥ 0,6 T và không cải thiện trong 0,15 T" mất 2 bộ, giờ TB 0,60 T.
- Legacy là nguồn cuối ở 17/40 file: khối + n+1 không vượt được lời giải legacy ở gần nửa số file.

## Mẫu một mục thí nghiệm (sao chép, điền, đặt mục mới nhất lên trên cùng, ngay dưới đường kẻ này)

### S6_E000 · Tên ngắn của thay đổi · GIỮ / HOÀN TÁC

| Ngày | Thời lượng | Commit (tag) | Tầng · effort · seed | Token |
|---|---|---|---|---|
| 2026-12-18 | 40 phút | `abc1234` (`S6_E000`) | dev · 1.0 · 1,2 | ~8 k |

**Giả thuyết**
- Nguồn ý tưởng: _(mục nào, bằng chứng nào)_
- Giả thuyết: _(một câu, có thể kiểm bằng số)_
- Phản biện: _(vì sao có thể sai)_
- Dự đoán và điều kiện hủy: _(vd: dự đoán +4 bộ/40 file; hủy nếu sàng lọc < +2)_

**Thay đổi** (đúng một thứ)
- `solver_cpp/...`: _(đổi gì)_

**Kết quả** (`experiments/S6_E000/`)

| Chỉ số | Mốc (2 seed) | Sau (2 seed) | Δ |
|---|---|---|---|
| Tổng n mỗi seed | | | |
| Điểm TB n/n_ub (gộp seed) | | | |
| Ghép cặp: tăng / bằng / giảm | | | CI95 [ , ] |
| Hợp lệ | | | |
| Giờ chạy mỗi test, s (giờ thật TB · lớn nhất / CPU TB · lớn nhất; số luồng) | | | |

**Nhận xét**
- ↑ / ↓ / ⚠ / →

**Quyết định**
- `VERDICT: ...` (lý do do script in ra)

**Ý tưởng tiếp**
- _(một đến ba gạch đầu dòng, kèm bằng chứng)_
