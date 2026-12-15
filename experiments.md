# Nhật ký thí nghiệm (phiên 2: lõi Rust, hướng lát gạch)

> Agent: đọc **khối Tóm tắt**, rồi mục thí nghiệm gần nhất (phần "Ý tưởng tiếp"). Luật đo: `docs/PROTOCOL.md`. Verdict lấy từ dòng `VERDICT:` của `bench.py`, không tự diễn giải lại.
> Mục thí nghiệm theo **Mẫu** ở cuối file. Viết ngắn, số liệu lấy từ `experiments/Exxx/result_*.json`.

## Tóm tắt

<!-- SUMMARY:START -->
Mốc hiện tại (lần GIỮ gần nhất mỗi tầng): dev: E010_dev_e1, điểm 0.7777; val: E010_val, điểm 0.7856

| Mã | Tên | Tầng · effort | Verdict | Điểm TB (n/n_ub) | Δ so với mốc [CI95] | Hợp lệ | Commit |
|---|---|---|---|---|---|---|---|
| B0 | B0 Python phiên 1 | dev · 0.1 | GIỮ | 0.7232 | — | 40/40 | cdc2666 (dirty) |
| E001 | tile T0 | dev · 0.1 | HOÀN TÁC | 0.7078 | -0.0230 [-0.0443, -0.0062] | 19/19 | 4e29064 (dirty) |
| E001_s1 | E001 do nhieu seed 1 | dev · 0.1 | HOÀN TÁC | 0.7097 | -0.0135 [-0.0273, -0.0020] | 40/40 | 4e29064 (dirty) |
| E001_s2 | E001 do nhieu seed 2 | dev · 0.1 | HOÀN TÁC | 0.7078 | -0.0154 [-0.0273, -0.0057] | 40/40 | 4e29064 (dirty) |
| E002 | cap 180 do, khoi 2 bo | dev · 0.1 | HOÀN TÁC | 0.7349 | +0.0117 [-0.0027, +0.0261] | 40/40 | 16957ea |
| E003 | ghep hai luoi theo chieu dai | dev · 0.1 | HOÀN TÁC | 0.7349 | +0.0117 [-0.0017, +0.0260] | 40/40 | d29e926 |
| E004 | khung manh lon + manh nho lap khe | dev · 0.1 | GIỮ | 0.7452 | +0.0220 [+0.0104, +0.0347] | 40/40 | 0ae81b4 |
| E004_hard | moc giua phien 1: hard | hard · 1 | ĐẠT | 0.6884 | — | 81/81 | 7a3bf7d (dirty) |
| E004_time | moc giua phien 1: gio that | last_slowest · 1 | KHÔNG ÁP DỤNG | 0.6175 | — | 10/10 | 7a3bf7d (dirty) |
| E004_val | moc giua phien 1: val | val · 1 | GIỮ | 0.7618 | — | 100/100 | 7a3bf7d (dirty) |
| E005 | dem du luong viec (luoi, lat) | dev · 0.1 | HOÀN TÁC | 0.7436 | -0.0016 [-0.0044, +0.0000] | 40/40 | abdff7e |
| E006 | lap khung cung luc theo dien tich | dev · 0.1 | HOÀN TÁC | 0.7508 | +0.0055 [-0.0012, +0.0150] | 40/40 | 92039de |
| E007 | lap khung ca hai cach | dev · 0.1 | HOÀN TÁC | 0.7500 | +0.0048 [+0.0000, +0.0142] | 40/40 | d75cf3a |
| E008 | hieu chinh lai effort (dem du, 7e8) | dev · 0.1 | GIỮ | 0.7470 | +0.0018 [+0.0000, +0.0056] | 40/40 | c8abd40 |
| E008_hard | moc giua phien 2: hard | hard · 1 | ĐẠT | 0.6891 | +0.0006 [+0.0000, +0.0016] | 81/81 | 9f416de (dirty) |
| E008_time | moc giua phien 2: gio that | last_slowest · 1 | KHÔNG ÁP DỤNG | 0.6268 | — | 10/10 | 9f416de (dirty) |
| E008_val | moc giua phien 2: val | val · 1 | HOÀN TÁC | 0.7622 | +0.0004 [+0.0000, +0.0013] | 100/100 | 9f416de (dirty) |
| E009 | lap khung ca hai cach, ngan sach moi | dev · 0.1 | HOÀN TÁC | 0.7518 | +0.0048 [+0.0000, +0.0134] | 40/40 | 05d2ca0 |
| E010 | them huong hop bao nho nhat | dev · 0.1 | GIỮ | 0.7648 | +0.0178 [+0.0052, +0.0297] | 40/40 | eb38ec7 |
| E010_dev_e1 | E010 dev effort 1.0 (do) | dev · 1 | GIỮ | 0.7777 | — | 40/40 | b35cee0 |
| E010_hard | M3 hard E010 | hard · 1 | ĐẠT | 0.7115 | +0.0224 [+0.0129, +0.0333] | 81/81 | 1be74ff (dirty) |
| E010_holdout | M3 holdout E010 | holdout · 1 | KHÔNG ÁP DỤNG | 0.7729 | — | 100/100 | 1be74ff (dirty) |
| E010_time | M3 time E010 | last_slowest · 1 | KHÔNG ÁP DỤNG | 0.6513 | — | 10/10 | 1be74ff (dirty) |
| E010_val | M3 val E010 | val · 1 | GIỮ | 0.7856 | +0.0238 [+0.0169, +0.0311] | 100/100 | 1be74ff (dirty) |
| E011 | huong hop bao nho nhat cua cap | dev · 0.1 | HOÀN TÁC | 0.7624 | -0.0024 [-0.0066, -0.0001] | 40/40 | d6d186d |
| E012 | nen khoi: don vi nho ra phai len dau | dev · 0.1 | HOÀN TÁC | 0.7679 | +0.0031 [-0.0039, +0.0115] | 40/40 | 2e3b414 |
<!-- SUMMARY:END -->

- **Bản tốt nhất hiện tại:** E010 (`eb38ec7`), dev 0,7648 (E008: 0,7470; E004: 0,7452; B0: 0,7232).
- **Mốc đã chạy (val / hard / giờ thật / holdout):** **M3 sau E010: val e1.0 0,7856; hard ĐẠT 0,7115; giờ thật lớn nhất 38,1 s (một mình); holdout 0,7729 (lần duy nhất).** M2 sau E008: val e1.0 0,7622; hard ĐẠT; giờ thật lớn nhất 34,4 s (một mình). M1 sau E004: val e1.0 0,7618; hard ĐẠT 81/81 (0,6884); giờ thật lớn nhất 105,2 s (`extra_026_single_piece_0`, chạm hạn, sửa ở E005).
- **Mức nhiễu đo được (hai seed):** dev, E001: +0,0019, CI95 [−0,0058; +0,0099], 8/40 test đổi n → `noise_margin` = 0,002.
- **Lượng việc để tile hội tụ / hiệu chỉnh effort 1.0:** bước 0: 4·10⁸ work; E008: đếm đủ, effort 1.0 = 7·10⁸ work (xấu nhất ≈ 76 s chạy một mình).

### Các hướng đã thử

| Mã | Tên | Verdict | Điểm TB dev trước → sau | Ghi chú 1 dòng |
|---|---|---|---|---|
| E001 | Tile T0 (khối 1 bộ, lưới, gom mảnh, lấp rìa) | HOÀN TÁC (nền tile) | B0 0,7232 → 0,7097 | khối greedy chưa đặc bằng B0 |
| E002 | Khối 2 bộ từ cặp xoay 180° | HOÀN TÁC (vào nền tile) | 0,7097 → 0,7349 | +0,025 so nền tile; CI so B0 chạm 0 |
| E003 | Ghép hai lưới theo chiều dài | HOÀN TÁC | 0,7349 → 0,7349 | giới hạn là mật độ khối, không phải đuôi |
| E004 | Khung mảnh lớn + mảnh nhỏ lấp khe | **GIỮ** | 0,7232 → 0,7452 | lần đầu thắng B0 |
| E005 | Đếm đủ lượng việc | HOÀN TÁC | 0,7452 → 0,7436 | sửa an toàn giờ, trung tính |
| E006 | Lấp khung cùng lúc theo diện tích | HOÀN TÁC | 0,7452 → 0,7507 | 3 tăng / 3 giảm |
| E007 | Lấp khung cả hai cách | HOÀN TÁC | 0,7452 → 0,7500 | 1 tăng / 0 giảm |
| E008 | Hiệu chỉnh lại effort (đếm đủ, 7·10⁸) | **GIỮ** | 0,7452 → 0,7470 | hết chạm hạn 105 s; val không đổi |
| E009 | Lấp cả hai cách trên ngân sách mới | HOÀN TÁC | 0,7470 → 0,7518 | vẫn chỉ 1 test |
| E010 | Thêm hướng theo hộp bao nhỏ nhất | **GIỮ** | 0,7470 → **0,7648** | bước tăng lớn thứ hai |
| E011 | Hướng theo hộp bao của cặp | HOÀN TÁC | 0,7648 → 0,7624 | 0 tăng / 4 giảm |
| E012 | Nén khối bằng dựng lại | HOÀN TÁC | 0,7648 → 0,7679 | 3 tăng / 2 giảm, nhiễu |

### Không nên thử lại

- Ghép hai lưới theo chiều dài (E003): Δ = 0 trên cả 40 test.
- Thứ tự lấp khung (cùng lúc / từng bộ / cả hai, E006, E007, E009): chỉ đổi được `set_000943`.
- Thêm hướng cho cặp theo hộp bao của cặp (E011): chỉ làm loãng ngân sách.
- Gỡ rồi đặt lại tại chỗ đơn vị nhô ra phải (bản đầu E012): không bao giờ làm khối hẹp (0/51).

### Hướng đáng thử tiếp

| Ý tưởng | Bằng chứng ủng hộ | Rủi ro | Từ mục |
|---|---|---|---|
| Nâng effort 1.0 (dùng ~80 s thay vì ~50 s khi chạy một mình) | E010 trên dev: effort 1.0 so với 0.1 +0,0129, 8 thắng / 0 thua; CPU lớn nhất một mình 50,9 s | máy chấm chậm hơn; cần đo lại giờ thật | phép đo sau E012 |
| Khởi động lại mạnh hơn (thay đổi lớn hơn thứ tự / h / ngưỡng khung) thay cho xáo nhẹ | ngân sách có ích (dòng trên) nhưng xáo nhẹ ít tạo ứng viên mới | tốn việc | E004, E010 |
| Hướng xoay thêm cho mảnh nhỏ khi lấp khe (vd. 8–16 góc) | E010: thêm hướng là bước tăng lớn; mảnh nhỏ xếp thưa ở hình E010 `set_000943` | tốn việc gấp bội | E010 |
| Ngưỡng "mảnh lớn" của khung (0,2) thành nhiều ứng viên | ngưỡng chọn tay; `set_000678` có mảnh 0,10–0,13 | loãng ngân sách | E004 |

## Bước 0 (chuẩn bị, trước E001)

Ngày 2026-12-15. Mọi số dưới đây đo trên máy 8 CPU, Windows 10.

**a. Mốc B0 Python trên `dev`** (`archive/session1/solve_b0.py`, `--legacy`, `--jobs 4`, đồng hồ 90 s của B0; commit đo `cdc2666`, kết quả `experiments/B0/result_dev.json`): điểm TB có trọng số **0,7232** (TB thường 0,7302, nhóm đuôi 0,7476), tổng n = 742, 40/40 hợp lệ, giờ thật TB 75 s, lớn nhất 87 s. Lần chạy này là mốc `bench/baseline/dev_e0.1.json`. B0 chạy 4 luồng nên hơi thiệt so với chạy một mình (suy luận, chưa đo).

**b. Thăm dò jagua-rs / sparrow** (đọc mã nguồn trên GitHub, nhánh main, 2026-12-15; không tải mã về máy):
- `min_item_separation` = phồng mỗi mảnh s/2 bằng `geo::Buffer` với **round join xấp xỉ bằng dây cung** (`shape_modification.rs`), rồi chuyển sang **f32**. Dây cung nằm trong cung tròn thật nên ở góc lồi khe thực có thể nhỏ hơn s một chút: **không bảo đảm chính xác ≥ 1 mm**, phải cộng biên an toàn và kiểm lại.
- Đơn giản hóa đa giác là bảo thủ (mảnh chỉ to ra), không làm khe nhỏ đi. Kiểm va chạm là hình học cạnh-cạnh + chứa điểm (`narrow_phase.rs`), nhưng số học f32.
- Định dạng: `demand` cho số bản sao, `orientation.rotation` ∈ {discrete, stepped, continuous}. **Không có hình tròn** (phải xấp xỉ bằng đa giác ngoại tiếp).
- `CDEngine` là API công khai, dùng làm kernel va chạm độc lập được. Giấy phép: jagua-rs MPL-2.0, sparrow MIT; cần Rust ≥ 1.90.
- **Quyết định: tự viết kernel hình học f64** (`solver/src/geom.rs`: khoảng cách cạnh-cạnh, điểm trong đa giác, hình tròn chính xác). Lý do: (1) tile cần nhiều phép "khoảng cách ≥ g?" với dịch chuyển tùy ý, không cần cấu trúc dữ liệu động của CDE; (2) f64 + khe đặt 1,0005 mm + kiểm lại toàn bộ ở 1,0002 mm trước khi ghi cho biên an toàn rõ ràng; (3) hình tròn xử lý chính xác; (4) không thêm phụ thuộc. Không dùng thư viện nào mới, nên `DECLARATIONS.md` chỉ ghi quyết định này.

**c. Lượng việc và hiệu chỉnh effort.** Đơn vị lượng việc (`work`) = số phép tính khoảng cách cạnh-cạnh + 1 cho mỗi cặp hình qua lọc hộp bao + chi phí lọc cạnh ((na+nb)/8) + kiểm hộp bao trong tìm vector lát (m²/16). Lần đầu chỉ đếm phép cạnh-cạnh thì tỉ lệ CPU/work dao động 0,36–1,2 µs và test 256 đỉnh tốn 14,5 s CPU ở effort 0.1; sau khi đếm đủ, tỉ lệ ổn hơn: **0,04–0,09 µs/work (test thường), 0,2 µs/work (256 đỉnh)** (đo trên `smoke`, effort 1.0, 4 luồng, commit E001).
- **Tile hội tụ rất sớm:** lượng việc lúc tìm được bố cục tốt nhất (`best_work`) trên 12 test dev và 8 test smoke: phần lớn < 1 M, lớn nhất 14 M (`set_000004`). Phần ngân sách còn lại (khởi động lại ngẫu nhiên theo seed) gần như không cải thiện gì.
- **Hiệu chỉnh: effort 1.0 = 4·10⁸ work** (`WORK_FULL` trong `main.rs`): test chậm nhất (256 đỉnh) ≈ 0,2 µs × 4·10⁸ ≈ 80 s CPU khi chạy một mình; test thường 15–35 s. dev/smoke (effort 0.1) = 4·10⁷ work, ~2–4 s CPU/test. Cần đo lại giờ thật ở mốc (tầng `hard` có test to hơn).

**d. Nhiễu hai seed** (E001, dev, effort 0.1, `--no-early-stop --no-save`, `experiments/E001_s1`, `experiments/E001_s2`): điểm TB có trọng số 0,7097 (seed 1) và 0,7078 (seed 2); ghép cặp seed1 − seed2 = **+0,0019, CI95 [−0,0058; +0,0099]**, 3 tăng / 32 bằng / 5 giảm. Đặt `noise_margin = 0,002` trong `bench/config.json`. Hệ quả: một thay đổi cần cận dưới CI > 0,002, hoặc thắng ≥ 3 test mà không thua test nào. Với cùng seed solver tất định (đã chạy lại cùng lệnh, cùng n).

**Sự cố đo:** ở lần chạy dev E001 đầu tiên, `set_000250` dùng 1,9 s CPU nhưng 914 s giờ thật và chạm hạn đồng hồ: tiến trình bị treo ngoài ý muốn (nhiều khả năng máy ngủ). Đã bật giữ máy thức; lần chạy đầy đủ sau đó không còn chạm hạn.

**Quy tắc nền tile (bổ sung từ E002; người dùng xác nhận 2026-12-15, kèm giới hạn 3 thí nghiệm cho mỗi hướng mới, xem "Kết luận phiên"):** sau E002 thấy rõ luật verdict không khớp với hướng tile: E002 hơn hẳn nền tile E001 (CI95 [+0,012; +0,039]) nhưng VERDICT so với B0 là HOÀN TÁC vì CI chạm 0. Nếu gỡ mã E002 thì hướng tile không thể tiến từng bước. Vì vậy: (1) dòng `VERDICT:` của bench (so với mốc B0) ghi nguyên văn và quyết định **mốc / bản tốt nhất**; (2) **nền tile** chỉ tiến lên khi thay đổi đạt đúng tiêu chí GIỮ của PROTOCOL mục 5 khi so ghép cặp với nền tile hiện tại bằng `bench.py --compare` (cận dưới CI > noise_margin, hoặc ≥ 3 thắng và 0 thua, không test xấu mới); không đạt thì `git revert` mã đó. Khi một bản tile được GIỮ so với B0, mốc chuyển sang tile và luật trở lại như PROTOCOL.

**Tập gỡ lỗi riêng:** `bench/manifests/tune.json` (12 file official không thuộc tầng nào, seed 7), chỉ dùng để gỡ lỗi, không ra quyết định. Không chạy lại `make_manifests.py`.

**Diễn giải HOÀN TÁC cho hướng tile (cần người dùng xác nhận):** E001 là toàn bộ nền tile. Nếu HOÀN TÁC nghĩa là xóa mã thì mọi thí nghiệm tile sau phải viết lại T0 cộng một thay đổi (hai thứ cùng lúc). Vì vậy: HOÀN TÁC = **không thay mốc** (mốc vẫn là B0) và không coi là bản tốt nhất; mã T0 được giữ làm nền nghiên cứu; mỗi thí nghiệm sau đổi đúng một thứ so với nền tile gần nhất, verdict vẫn so với mốc đã lưu (B0 cho đến khi một bản tile thắng), và in thêm so ghép cặp với nền tile (`--compare`) để quy nguyên nhân. Mã của thay đổi bị HOÀN TÁC thì bị gỡ bằng `git revert` như PROTOCOL.

## Mốc

### M1 · giữa phiên, sau E004 (GIỮ đầu tiên, thêm giai đoạn lặp mới) · commit `7a3bf7d`

Các lần chạy có `git_dirty` = true vì lúc đó mã E006 đang được viết dở (chưa build): file chạy đúng là bản E004.

| Tầng | Effort | Jobs | Điểm TB có trọng số | Tổng n | Hợp lệ | Giờ thật lớn nhất | CPU lớn nhất | Chạm hạn |
|---|---|---|---|---|---|---|---|---|
| val (`experiments/E004_val`) | 1.0 | 7 | 0,7618 | 1846 | 100/100 | 61,4 s | 57,1 s | 0 |
| hard (`experiments/E004_hard`) | 1.0 | 7 | 0,6884 (ĐẠT) | 2373 | 81/81 | 102,1 s | 98,0 s | 1 |
| 10 test chậm nhất (`experiments/E004_time`) | 1.0 | **1** | — | 1793 | 10/10 | **105,2 s** | 105,2 s | 1 |

- `extra_026_single_piece_0` (1 tam giác/bộ, n_ub 1806) chạm hạn 100 s, kể cả khi chạy một mình (105 s giờ thật): **lỗi thật** chứ không do máy ngủ (CPU ≈ giờ thật). Nguyên nhân: chi phí sinh mảnh khi lát (`tile()`: ~1600 mảnh × 128 lần mỗi ứng viên) và duyệt lưới không gian không được đếm vào `work`; tỉ lệ 1,8 µs/work so với ~0,04 µs/work ở test thường. Sửa ở E005.
- Mọi test khác ≤ 18,2 s giờ thật khi chạy một mình ở effort 1.0 (đo song song 7 luồng thì chậm hơn 2–3 lần do tranh CPU). Hệ quả: effort 1.0 hiện mới dùng ~15–20 % của 120 s; sau khi sửa đếm việc nên hiệu chỉnh lại (nếu thêm ngân sách có ích).
- Nhóm yếu trên `hard`: `extra:needles` 0,276, `extra:concave` 0,452, `extra:many_vertices` 0,556, `extra:circles_only` 0,571.

### M2 · giữa phiên, sau E008 (đổi cách tính work) · commit `c8abd40` (mã E008)

| Tầng | Effort | Jobs | Điểm TB có trọng số | Tổng n | Hợp lệ | Giờ thật TB · lớn nhất | CPU lớn nhất | Chạm hạn | So với M1 |
|---|---|---|---|---|---|---|---|---|---|
| val (`experiments/E008_val`) | 1.0 | 7 | 0,7622 | — | 100/100 | 52,7 · 86,9 s | 84,3 s | 0 | +0,0004, CI95 [0; +0,0013], 1/99/0 → **VERDICT: HOÀN TÁC** |
| hard (`experiments/E008_hard`) | 1.0 | 7 | 0,6890 (ĐẠT) | — | 81/81 | — · 100,1 s | 93,8 s | 1 (song song) | +0,0006, 2/79/0 |
| 10 test chậm nhất (`experiments/E008_time`) | 1.0 | **1** | — | 1735 | 10/10 | 26,1 · **34,4 s** | 34,3 s | 0 | M1: lớn nhất 105,2 s |

- Chạy một mình: lớn nhất 34,4 s (`extra_018_many_vertices_1`); `extra_026_single_piece_0` 105,2 s → 26,6 s, hết chạm hạn, n 1540 → 1590.
- Chạm hạn duy nhất trên hard là `extra_017_many_vertices_0` khi chạy **song song 7 luồng** (100,1 s giờ thật; chạy một mình 34 s): do tranh CPU, không phải lỗi của bản nộp.
- **val: thêm ngân sách gần như không thêm bộ** (+0,0004). Phần lợi của E008 ở dev là do dev có nhiều ngân sách hơn (7·10⁷ so với 4·10⁷ work). Effort 1.0 mới dùng ~30 % của 120 s nhưng chưa có bằng chứng tăng thêm có ích.
- **Lệch luật (cần người dùng xác nhận):** VERDICT của val là HOÀN TÁC, nhưng E008 **được giữ**, vì: (1) dev GIỮ; (2) val không có test nào kém đi (0 giảm); (3) PROTOCOL mục 3 bắt buộc sửa khi có test chạm hạn, và bản E004 chạm hạn 105 s khi chạy một mình. Mốc `val_e1` vẫn là E004 (bench không ghi đè).
- Hình cố định đổi sang `set_000943` (`bench/config.json`: medoid trọng số lớn nhất ở dev, 87; tile còn yếu 14–15/20). Theo yêu cầu người dùng, chỉ vẽ hình cho thí nghiệm GIỮ.

### M3 · cuối phiên, bản tốt nhất E010 · commit `1be74ff` (mã E010; cờ dirty chỉ do file log M3 được tạo trước khi chạy)

| Tầng | Effort | Jobs | Điểm TB có trọng số | Tổng n | Hợp lệ | Giờ thật TB · lớn nhất | CPU lớn nhất | Chạm hạn | So với mốc trước |
|---|---|---|---|---|---|---|---|---|---|
| val (`experiments/E010_val`) | 1.0 | 7 | **0,7856** | 1896 | 100/100 | 51,7 · 74,3 s | 73,5 s | 0 | M1 (E004) 0,7618: **+0,0238**, CI95 [+0,0169; +0,0311], 42/57/1 → **VERDICT: GIỮ** |
| hard (`experiments/E010_hard`) | 1.0 | 7 | **0,7115 (ĐẠT)** | 2521 | 81/81 | 35,2 · 100,0 s | 99,7 s | 1 (song song) | M2 (E008) 0,6891: +0,0224, CI95 [+0,0129; +0,0333], 21/59/1 |
| 10 test chậm nhất của hard (`experiments/E010_time`) | 1.0 | **1** | — | 1802 | 10/10 | 25,0 · **38,1 s** | 38,1 s | 0 | M2: lớn nhất 34,4 s |
| **holdout** (`experiments/E010_holdout`, lần chạy duy nhất) | 1.0 | 7 | **0,7729** (TB không trọng số 0,7769) | 2030 | 100/100 | 56,5 · 96,6 s | 96,1 s | 0 | chỉ báo cáo |

- Kiểm tra máy ngủ: không test nào có giờ thật ≫ CPU; khe nhỏ nhất 1,0005 mm ở cả bốn lần chạy.
- Chạm hạn duy nhất là `extra_017_many_vertices_0` trên hard khi chạy **song song 7 luồng** (100,0 s); chạy một mình chỉ 38,1 s. Do tranh CPU, giống M2.
- Giờ thật khi chạy một mình: lớn nhất 38,1 s (`extra_017_many_vertices_0`), cách hạn 120 s rất xa. Trên holdout có 8 test vượt 80 s CPU khi chạy song song (lớn nhất `set_000545` 96,1 s). **Suy luận, không đo:** theo tỉ lệ song song/một mình trên hard (99,7 → 38,1 s, ≈ 2,6 lần), các test này chạy một mình khoảng 35–40 s. Không đo lại vì holdout chỉ được chạy một lần.
- Nhóm yếu trên hard: `extra:concave` 0,452 · `extra:needles` 0,347 · `extra:many_vertices` 0,556 · `extra:circles_only` 0,571 · `extra:tiny_huge` 0,625.
- Holdout gần với val (0,7729 so với 0,7856). Dev ở effort 1.0 là 0,7777. Không thấy dấu hiệu quá khớp với dev/val.

## Kết luận phiên

- **Bản tốt nhất: E010** (tag `E010` = `eb38ec7`; HEAD `1be74ff` có cùng mã solver sau các revert). Gồm: lõi Rust tile, khối 2 bộ từ cặp xoay 180°, khung mảnh lớn + mảnh nhỏ lấp khe, thêm 4 hướng theo hộp bao nhỏ nhất.
- **Điểm (effort 1.0, seed 1, trừ dòng dev đầu):**

| Tầng | B0 (phiên 1) | E010 |
|---|---|---|
| dev · effort 0.1 | 0,7232 | 0,7648 |
| dev · effort 1.0 | — | 0,7777 |
| val | — (M1 E004: 0,7618) | **0,7856** |
| hard | — (M1 E004: 0,6884) | **0,7115**, ĐẠT 81/81 |
| holdout (một lần) | — | **0,7729**, 100/100 |
| Giờ thật lớn nhất khi chạy một mình | — | 38,1 s |

- Ngân sách: 12/15 thí nghiệm; 3 GIỮ (E004, E008, E010). Không chạm điều kiện dừng 5 HOÀN TÁC liên tiếp (tối đa 3). Dừng theo yêu cầu người dùng (hết token).
- **Hướng tiếp theo:** xem bảng "Hướng đáng thử tiếp" ở đầu file. Thứ tự đề xuất:
  1. Nâng effort 1.0: chạy một mình mới tốn tối đa 38,1 s trên 120 s, và effort 1.0 so với 0.1 tăng dev +0,013 (8 thắng / 0 thua).
  2. Khởi động lại mạnh hơn thay cho xáo nhẹ.
  3. Thêm hướng xoay cho mảnh nhỏ khi lấp khe.
  4. Nhiều ứng viên ngưỡng "mảnh lớn" cho khung.
  Nhóm yếu trên hard (`concave`, `needles`) chưa có ý tưởng có bằng chứng.
- **Đã xác nhận với người dùng (2026-12-15):** (1) quy tắc "nền tile" (Bước 0, từ E002), **kèm giới hạn**: (a) một hướng mới được tối đa 3 thí nghiệm trên nền riêng; nếu sau 3 lần chưa có VERDICT GIỮ so với bản tốt nhất chính thức thì bỏ hướng, quay về bản chính thức; (b) trước khi mở nền mới phải ghi vì sao bản đầu yếu và thí nghiệm nào dự kiến khắc phục; (c) bản tốt nhất chính thức không bao giờ bị thay bằng bản kém hơn. (3) tiêu chí "không kém hơn" cho thay đổi chỉ nhằm an toàn thời gian (E005): **người dùng đồng ý (2026-12-15)**: nhận nếu cận dưới CI95 ≥ −noise_margin và không có test xấu mới. Điểm (2), giữ E008 dù VERDICT val là HOÀN TÁC: người dùng để agent tự quyết (2026-12-15) → giữ, lý do ở mục M2.

---

### E012 · Nén khối: đưa đơn vị chạm mép phải lên đầu thứ tự rồi dựng lại · HOÀN TÁC

| Ngày | Thời lượng | Commit (tag) | Tầng · effort · seed | Token |
|---|---|---|---|---|
| 2026-12-15 | 30 phút | `2e3b414` (`E012`), gỡ bằng revert | dev · 0.1 · 1 | ~20 k |

**Giả thuyết**
- Nguồn ý tưởng: phiên 1 ("greedy không sửa sai"); với lưới, ax = bề rộng khối + g nên khối hẹp đi được nhân theo số cột.
- Giả thuyết: sau khi dựng khối cặp/khung, đưa đơn vị chạm mép phải lên đầu thứ tự rồi dựng lại (tối đa 4 vòng, giữ nếu hẹp hơn ≥ 0,1 mm) cho khối hẹp hơn, nhiều bộ hơn.
- Phản biện: dựng lại tốn gấp nhiều lần, ít ứng viên hơn; hẹp hơn vài mm có thể không đổi số cột.
- Dự đoán và điều kiện hủy: +0,003; hủy nếu có test xấu mới.

**Thay đổi** (đúng một thứ): `build_block_units` lặp dựng lại theo thứ tự mới. Bản đầu (gỡ đơn vị nhô ra rồi đặt lại tại chỗ) đo ngoài bench thấy **không bao giờ** làm khối hẹp (0/51 khối trên `set_000943`): đơn vị đó vốn đã ở vị trí tốt nhất lúc đặt. Bản này không tốn lượt bench.

**Kết quả** (`experiments/E012/result_dev.json`)

| Chỉ số | Mốc trước (E010) | Sau | Δ |
|---|---|---|---|
| Điểm TB n/n_ub (có trọng số) | 0,7648 | 0,7679 | +0,0031 |
| Ghép cặp: tăng / bằng / giảm | | 3 / 35 / 2 | CI95 [−0,0039; +0,0115] |
| Hợp lệ | 40/40 | 40/40 | |
| Giờ chạy mỗi test, s (giờ thật TB · lớn nhất / CPU TB · lớn nhất; 7 luồng) | 4,0 · 6,3 / CPU 3,5 · 5,6 | 4,1 · 6,5 / CPU 3,6 · 6,0 | |

**Nhận xét**
- ↑ `set_000753` 20 → 22 (trọng số 40), `set_000284`, `set_000869` (+1).
- ↓ `set_000912` 10 → 9, `set_000400` 30 → 29.
- → Thắng và thua cùng cỡ: kiểu dao động khi dời ngân sách, **chưa phân biệt được với nhiễu**.

**Quyết định**
- `VERDICT: HOÀN TÁC` (chưa đủ bằng chứng: +0,0031, CI95 [−0,0039; +0,0115], 3 tăng / 2 giảm). Đã gỡ mã.

**Ý tưởng tiếp**
- Đo xem effort 1.0 so với 0.1 thêm được bao nhiêu trên dev, trước khi chọn các thí nghiệm cuối.

### E011 · Thêm nhóm hướng theo hộp bao nhỏ nhất của cả cặp 180° · HOÀN TÁC

| Ngày | Thời lượng | Commit (tag) | Tầng · effort · seed | Token |
|---|---|---|---|---|
| 2026-12-15 | 20 phút | `d6d186d` (`E011`), gỡ bằng revert | dev · 0.1 · 1 | ~15 k |

**Giả thuyết**
- Nguồn ý tưởng: E010 (hướng theo hộp bao nhỏ nhất giúp nhiều); cặp 180° của ống quần thon là hình bình hành nghiêng nên góc tốt của cặp khác góc của từng mảnh.
- Giả thuyết: thêm nhóm 4 hướng ψ + k·90° (ψ = góc hộp bao nhỏ nhất của cặp ở hướng 0°), chỉ dùng cho ghép cặp, làm khung đặc hơn.
- Phản biện: thêm biến thể cặp làm mỗi lần đặt đơn vị tốn hơn, ít ứng viên hơn.
- Dự đoán và điều kiện hủy: +0,003; hủy nếu có test giảm mà không test nào tăng.

**Thay đổi** (đúng một thứ): thêm nhóm hướng ψ cho ghép cặp (đặt từng mảnh vẫn dùng các hướng cũ).

**Kết quả** (`experiments/E011/result_dev.json`)

| Chỉ số | Mốc trước (E010) | Sau | Δ |
|---|---|---|---|
| Điểm TB n/n_ub (có trọng số) | 0,7648 | 0,7624 | −0,0024 |
| Ghép cặp: tăng / bằng / giảm | | 0 / 36 / 4 | CI95 [−0,0066; −0,0001] |
| Hợp lệ | 40/40 | 40/40 | |
| Giờ chạy mỗi test, s (giờ thật TB · lớn nhất / CPU TB · lớn nhất; 7 luồng) | 4,0 · 6,3 / CPU 3,5 · 5,6 | 4,0 · 5,9 / CPU 3,5 · 5,2 | |

**Nhận xét**
- ↓ `set_000341` 8 → 7, `set_000912`, `set_000004`, `set_000681` (−1); không test nào tăng.
- → Góc của cặp không thêm gì so với góc của từng mảnh (E010), chỉ làm loãng ngân sách.

**Quyết định**
- `VERDICT: HOÀN TÁC` (cận trên khoảng tin cậy < 0). Đã gỡ mã. Không thử thêm hướng cho cặp.

**Ý tưởng tiếp**
- Nén khối: gỡ đơn vị nhô ra phải nhất rồi đặt lại (greedy không sửa sai, phiên 1; ax = bề rộng khối + g nên mỗi mm hẹp đi được nhân theo số cột).

### E010 · Thêm 4 hướng theo góc hộp bao nhỏ nhất của từng mảnh · GIỮ

| Ngày | Thời lượng | Commit (tag) | Tầng · effort · seed | Token |
|---|---|---|---|---|
| 2026-12-15 | 25 phút | `eb38ec7` (`E010`) | dev · 0.1 · 1 | ~20 k |

**Giả thuyết**
- Nguồn ý tưởng: mốc M1/M2: nhóm `extra:needles` 0,276, `extra:concave` 0,452 trên hard; phiên 1: "chỉ 4 góc vuông, cạnh cong của rập quần không ăn khớp"; hình E008 `set_000943`: khe hình nêm giữa các cặp ống quần nghiêng.
- Giả thuyết: thêm 4 hướng φ + k·90° (φ = góc làm hộp bao của bao lồi nhỏ nhất, tính bằng duyệt mọi cạnh bao lồi; chỉ thêm khi φ lệch góc vuông > 0,5°) cho cả ghép cặp 180° và đặt greedy sẽ làm khung đặc hơn.
- Phản biện: rập quần thật thường đã đặt thẳng (φ ≈ 0) nên ít mảnh được thêm hướng; gấp đôi số hướng thì mỗi lần đặt tốn gấp đôi, ít ứng viên hơn trong cùng ngân sách.
- Dự đoán và điều kiện hủy: +0,005 ở dev, lợi lớn ở `needles`; hủy nếu có test xấu mới.

**Thay đổi** (đúng một thứ): danh sách hướng của mỗi loại đa giác: 4 → 8 (khi φ lệch góc vuông). Bản xoay 180° của hướng r giờ tính theo nhóm 4.

**Kết quả** (`experiments/E010/result_dev.json`)

| Chỉ số | Mốc trước (E008) | Sau | Δ |
|---|---|---|---|
| Điểm TB n/n_ub (có trọng số) | 0,7470 | **0,7648** | +0,0178 |
| Ghép cặp: tăng / bằng / giảm | | 14 / 25 / 1 | CI95 [+0,0052; +0,0297] |
| Hợp lệ | 40/40 | 40/40 | |
| Giờ chạy mỗi test, s (giờ thật TB · lớn nhất / CPU TB · lớn nhất; 7 luồng) | 5,0 · 8,3 / CPU 4,5 · 7,6 | 4,0 · 6,3 / CPU 3,5 · 5,6 | |

![E010 trên set_000943: 15 bộ (E008: 14), ống quần nghiêng theo hộp bao nhỏ nhất](experiments/E010/layout_set_000943.png)

![E010 trên set_000015 (đổi nhiều nhất cùng set_000350: +0,083): 10 bộ (E008: 9)](experiments/E010/layout_set_000015.png)

**Nhận xét**
- ↑ 14 test, đáng kể: `set_000943` 14 → 15 (trọng số 87), `set_000900` 15 → 16 (trọng số 47, nay hơn B0), `set_000139` 12 → 13 (43), `set_000350` 8 → 9 (34), `set_000869` 21 → 22 (33, nay bằng B0), `set_000400` 28 → 30, `set_000107` 28 → 30.
- ↓ `set_000753` 21 → 20 (trọng số 40): nghi do ngân sách chia cho gấp đôi số hướng; chưa kiểm.
- Ngoài bench (effort 0.1): `extra_034_needles_0` 22 → 27 (E008 ở effort 1.0: 22).
- → Góc xoay theo hộp bao nhỏ nhất là bước tăng lớn nhất sau E004; rập quần trong dữ liệu **không** nằm thẳng như giả định ở phần phản biện.

**Quyết định**
- `VERDICT: GIỮ` (cận dưới khoảng tin cậy +0,0052 > ngưỡng 0,0020).

**Ý tưởng tiếp**
- Nhiều hướng hơn cho cặp: chọn góc làm hộp bao **của cả cặp** nhỏ nhất (cặp 180° là hình bình hành nghiêng).
- `set_000753` giảm: kiểm xem có do ngân sách không (chạy effort 0.3).

### E009 · Lấp khung bằng cả hai cách, trên ngân sách mới · HOÀN TÁC

| Ngày | Thời lượng | Commit (tag) | Tầng · effort · seed | Token |
|---|---|---|---|---|
| 2026-12-15 | 15 phút | `05d2ca0` (`E009`), gỡ bằng revert | dev · 0.1 · 1 | ~10 k |

**Giả thuyết**
- Nguồn ý tưởng: E007 ("bị bỏ đói ngân sách"); E008 tăng ngân sách dev 4·10⁷ → 7·10⁷ work.
- Giả thuyết: với ngân sách mới, mã E007 (lấp từng bộ + lấp cùng lúc) giữ được cả các test thắng của E006 (943, 869, 376).
- Phản biện: các test thắng của E006 có thể chỉ là dao động khi dời ngân sách.
- Dự đoán và điều kiện hủy: ≥ 3 test tăng, 0 giảm; hủy nếu chỉ còn 1 test.

**Thay đổi** (đúng một thứ): áp lại mã E007 lên nền E008.

**Kết quả** (`experiments/E009/result_dev.json`)

| Chỉ số | Mốc trước (E008) | Sau | Δ |
|---|---|---|---|
| Điểm TB n/n_ub (có trọng số) | 0,7470 | 0,7518 | +0,0048 |
| Ghép cặp: tăng / bằng / giảm | | 1 / 39 / 0 | CI95 [+0,0000; +0,0134] |
| Hợp lệ | 40/40 | 40/40 | |
| Giờ chạy mỗi test, s (giờ thật TB · lớn nhất / CPU TB · lớn nhất; 7 luồng) | 5,0 · 8,3 / CPU 4,5 · 7,6 | 3,8 · 6,4 / CPU 3,4 · 5,6 | |

**Nhận xét**
- ↑ chỉ `set_000943` (14 → 15, trọng số 87), giống hệt E007. 869 và 376 không tăng.
- → Giả thuyết "bị bỏ đói" bị bác. Lấp cùng lúc chỉ giúp riêng 943; các test thắng khác ở E006 có lẽ là dao động.

**Quyết định**
- `VERDICT: HOÀN TÁC` (chưa đủ bằng chứng: +0,0048, 1 tăng / 0 giảm). Đã gỡ mã. Không thử lại hướng "thứ tự lấp khung".

**Ý tưởng tiếp**
- Góc xoay: thêm hướng hộp bao nhỏ nhất của từng mảnh (hard: `needles` 0,276, `concave` 0,452; phiên 1: "chỉ 4 góc vuông").

### E008 · Hiệu chỉnh lại effort: đếm đủ lượng việc, effort 1.0 = 7·10⁸ work · GIỮ

| Ngày | Thời lượng | Commit (tag) | Tầng · effort · seed | Token |
|---|---|---|---|---|
| 2026-12-15 | 20 phút | `c8abd40` (`E008`) | dev · 0.1 · 1 | ~15 k |

**Giả thuyết**
- Nguồn ý tưởng: E005–E007 (ngân sách dev thắt: best_work của ứng viên khung 28–34 M trên 40 M); mốc M1 (effort 1.0 chạy một mình chỉ ≤ 18 s trên 120 s, trừ test 1 tam giác do đếm thiếu).
- Giả thuyết: đếm đủ chi phí (duyệt lưới, sinh mảnh khi lát; mã E005) rồi đặt effort 1.0 sao cho test xấu nhất ≈ 76 s chạy một mình sẽ dùng được nhiều tìm kiếm hơn, không thua test nào.
- Phản biện: E005 cho thấy dời ngân sách làm vài test đổi n ngẫu nhiên; nhiều ngân sách hơn chỉ có ích nếu tìm kiếm còn cải thiện được.
- Dự đoán và điều kiện hủy: dev +0,002…+0,005; hủy nếu có test xấu mới hoặc test nào chạm hạn.

**Thay đổi** (đúng một thứ: hiệu chỉnh effort theo PROTOCOL mục 3): đơn vị `work` đếm đủ (như E005) và `WORK_FULL` 4·10⁸ → 7·10⁸. Đo một mình ở effort 1.0, `WORK_FULL` = 1,1·10⁹ (thử): `set_000522` 39 s; `extra_026_single_piece_0` 37 s (trước 105 s, chạm hạn); `extra_017_many_vertices_0` 52 s với 4,8·10⁸ work (0,108 µs/work; nếu dùng hết 1,1·10⁹ sẽ ~119 s) → chọn 7·10⁸ (xấu nhất ≈ 76 s). dev effort 0.1 giờ = 7·10⁷ work.

**Kết quả** (`experiments/E008/result_dev.json`)

| Chỉ số | Mốc trước (E004) | Sau | Δ |
|---|---|---|---|
| Điểm TB n/n_ub (có trọng số) | 0,7452 | 0,7470 | +0,0018 |
| Ghép cặp: tăng / bằng / giảm | | 3 / 37 / 0 | CI95 [+0,0000; +0,0056] |
| Hợp lệ | 40/40 | 40/40 | |
| Giờ chạy mỗi test, s (giờ thật TB · lớn nhất / CPU TB · lớn nhất; 7 luồng) | 2,4 · 3,7 / CPU 2,0 · 3,3 | 5,0 · 8,3 / CPU 4,5 · 7,6 | |

![E008 trên set_000943 (hình cố định mới): 14 bộ, 7 khối 2 bộ](experiments/E008/layout_set_000943.png)

![E008 trên set_000376 (đổi nhiều nhất, 33 → 35)](experiments/E008/layout_set_000376.png)

**Nhận xét**
- ↑ `set_000341` (7 → 8), `set_000376` (33 → 35), `set_000753` (+1); đều trọng số nhỏ, nên điểm TB chỉ tăng +0,0018 (dưới mức nhiễu 0,002 về độ lớn; GIỮ nhờ điều kiện không thua test nào).
- → Thêm ngân sách có ích nhưng ít ở dev; ý nghĩa chính là an toàn thời gian (hết đếm thiếu) và chuẩn hóa effort cho các thí nghiệm sau.

**Quyết định**
- `VERDICT: GIỮ` (không test nào giảm, 3 test tăng; khoảng tin cậy còn chạm 0 [+0,0000; +0,0056]).
- Đổi cách tính work → chạy mốc giữa phiên M2.

**Ý tưởng tiếp**
- Thử lại cách lấp của E006/E007 với ngân sách mới (giả thuyết "bị bỏ đói" có thể kiểm được).

### E007 · Lấp khung bằng cả hai cách (từng bộ + cùng lúc) · HOÀN TÁC

| Ngày | Thời lượng | Commit (tag) | Tầng · effort · seed | Token |
|---|---|---|---|---|
| 2026-12-15 | 15 phút | `d75cf3a` (`E007`), gỡ bằng revert | dev · 0.1 · 1 | ~10 k |

**Giả thuyết**
- Nguồn ý tưởng: E006, tập test thắng của hai cách lấp rời nhau (943/869/376 so với 330/678/352).
- Giả thuyết: với ứng viên khung chạy cả lấp từng bộ (N = n+1, n+2) rồi lấp cùng lúc (N tăng dần) sẽ giữ được cả hai nhóm thắng.
- Phản biện: ngân sách dev (4·10⁷ work) đang thắt; làm hai việc thì mỗi ứng viên tốn gấp đôi, ít ứng viên khung được lấp hơn.
- Dự đoán và điều kiện hủy: ≥ +0,005, không thua test nào; hủy nếu có test xấu mới.

**Thay đổi** (đúng một thứ): ứng viên khung chạy cả hai cách lấp.

**Kết quả** (`experiments/E007/result_dev.json`)

| Chỉ số | Mốc trước (E004) | Sau | Δ |
|---|---|---|---|
| Điểm TB n/n_ub (có trọng số) | 0,7452 | 0,7500 | +0,0048 |
| Ghép cặp: tăng / bằng / giảm | | 1 / 39 / 0 | CI95 [+0,0000; +0,0142] |
| Hợp lệ | 40/40 | 40/40 | |
| Giờ chạy mỗi test, s (giờ thật TB · lớn nhất / CPU TB · lớn nhất; 7 luồng) | 2,4 · 3,7 / CPU 2,0 · 3,3 | 2,4 · 3,7 / CPU 1,9 · 3,1 | |

![bố cục E007 trên set_000000](experiments/E007/layout_set_000000.png)

**Nhận xét**
- ↑ `set_000943` (14 → 15, trọng số 87). Các test thắng khác của E006 (869, 376) không còn: thử ở ngoài bench cho thấy cách lấp thứ hai chạy sau khi đã tiêu ngân sách cho cách thứ nhất.
- → Ở dev, ngân sách là nút thắt: ý tưởng tốn thêm việc bị "bỏ đói".

**Quyết định**
- `VERDICT: HOÀN TÁC` (chưa đủ bằng chứng: +0,0048, 1 tăng / 0 giảm, cần ≥ 3 tăng). Đã gỡ mã.

**Ý tưởng tiếp**
- Hiệu chỉnh lại effort: đếm đủ lượng việc (mã E005) và nâng effort 1.0 (mốc M1: chạy một mình chỉ dùng ≤ 18 s trên 120 s). Bằng chứng: các ứng viên khung đạt tốt nhất muộn (best_work 28–34 M trên 40 M ở dev).

### E006 · Lấp khung cùng lúc theo diện tích (thay cho từng bộ) · HOÀN TÁC

| Ngày | Thời lượng | Commit (tag) | Tầng · effort · seed | Token |
|---|---|---|---|---|
| 2026-12-15 | 20 phút | `92039de` (`E006`), gỡ bằng revert | dev · 0.1 · 1 | ~15 k |

**Giả thuyết**
- Nguồn ý tưởng: hình E004 `set_000678`: mảnh nhỏ dồn sang phải, xếp thưa vì lấp từng bộ (mảnh vừa của bộ sau đến sau mảnh nhỏ của bộ trước); phiên 1 E005 (đặt n+1 bộ cùng lúc, mảnh to trước) +8 bộ.
- Giả thuyết: với ứng viên khung, đặt cùng lúc mọi mảnh còn thiếu cho N bộ theo diện tích giảm dần (N tăng dần tới khi thất bại) cho nhiều bộ hơn.
- Phản biện: một mảnh không vừa là mất cả N (lấp từng bộ vẫn giữ được N−1); đặt cùng lúc tốn lượng việc hơn.
- Dự đoán và điều kiện hủy: +0,005; hủy nếu có test xấu mới.

**Thay đổi** (đúng một thứ): giai đoạn lấp của ứng viên khung dùng `fill_target` (cùng lúc) thay cho `rim_fill` (từng bộ).

**Kết quả** (`experiments/E006/result_dev.json`)

| Chỉ số | Mốc trước (E004) | Sau | Δ |
|---|---|---|---|
| Điểm TB n/n_ub (có trọng số) | 0,7452 | 0,7507 | +0,0055 |
| Ghép cặp: tăng / bằng / giảm | | 3 / 34 / 3 | CI95 [−0,0012; +0,0150] |
| Hợp lệ | 40/40 | 40/40 | |
| Giờ chạy mỗi test, s (giờ thật TB · lớn nhất / CPU TB · lớn nhất; 7 luồng) | 2,4 · 3,7 / CPU 2,0 · 3,3 | 2,5 · 4,0 / CPU 2,0 · 3,2 | |

![bố cục E006 trên set_000000](experiments/E006/layout_set_000000.png)

**Nhận xét**
- ↑ `set_000943` (+1, trọng số 87), `set_000869` (+1, nay bằng B0), `set_000376` (+1).
- ↓ `set_000330`, `set_000678`, `set_000352` (−1): ở đây lấp từng bộ tốt hơn.
- → Hai cách lấp thắng ở những test khác nhau.

**Quyết định**
- `VERDICT: HOÀN TÁC` (chưa đủ bằng chứng: +0,0055, CI95 [−0,0012; +0,0150], 3 tăng / 3 giảm). Đã gỡ mã.

**Ý tưởng tiếp**
- Chạy cả hai cách lấp cho ứng viên khung và giữ cái tốt hơn (bằng chứng: tập test thắng của hai cách rời nhau).

### E005 · Đếm đủ lượng việc (duyệt lưới, sinh mảnh khi lát) · HOÀN TÁC

| Ngày | Thời lượng | Commit (tag) | Tầng · effort · seed | Token |
|---|---|---|---|---|
| 2026-12-15 | 25 phút | `abdff7e` (`E005`), gỡ bằng revert | dev · 0.1 · 1 | ~25 k |

**Giả thuyết**
- Nguồn ý tưởng: mốc M1: `extra_026_single_piece_0` chạm hạn 100 s (105 s giờ thật khi chạy một mình), 1,8 µs/work so với ~0,04 ở test thường.
- Giả thuyết: đếm thêm chi phí duyệt lưới (`collides`) và sinh mảnh khi lát (`best_tiling`) làm `work` tỉ lệ với CPU; test đó hết chạm hạn và không mất chất lượng ở dev.
- Phản biện: đổi cách đếm làm dời ngân sách giữa các giai đoạn, nên n vài test dev có thể đổi ngẫu nhiên.
- Dự đoán và điều kiện hủy: dev ≈ không đổi (±nhiễu); hủy nếu có test xấu mới.

**Thay đổi** (đúng một thứ): cách đếm `work` (không đổi thuật toán).

**Kết quả** (`experiments/E005/result_dev.json`)

| Chỉ số | Mốc trước (E004) | Sau | Δ |
|---|---|---|---|
| Điểm TB n/n_ub (có trọng số) | 0,7452 | 0,7436 | −0,0016 |
| Ghép cặp: tăng / bằng / giảm | | 0 / 38 / 2 | CI95 [−0,0044; +0,0000] |
| Hợp lệ | 40/40 | 40/40 | |
| Giờ chạy mỗi test, s (giờ thật TB · lớn nhất / CPU TB · lớn nhất; 7 luồng) | 2,4 · 3,7 / CPU 2,0 · 3,3 | 2,5 · 4,8 / CPU 2,0 · 4,1 | |

Đo thêm (một mình, effort 1.0, ngoài bench): `extra_026_single_piece_0` 105 s → **12,1 s** CPU và n 1540 → **1590**; `set_000522` 16,5 → 25,1 s.

**Nhận xét**
- ↓ `set_000711`, `set_000681` (−1 mỗi test): ngân sách dời giữa các giai đoạn; mức này nằm trong nhiễu hai seed (8/40 test đổi n), **chưa phân biệt được với nhiễu**.
- ⚠ Mâu thuẫn luật: một bản sửa an toàn thời gian trung tính về chất lượng không bao giờ qua được tiêu chí GIỮ (cần Δ > 0). PROTOCOL mục 3 lại yêu cầu sửa khi có test chạm hạn. Đề xuất cho người dùng: với thay đổi chỉ nhằm an toàn thời gian, dùng tiêu chí "không kém hơn" (không test xấu mới và cận dưới CI ≥ −noise_margin). **Chưa áp dụng**, chờ người dùng.

**Quyết định**
- `VERDICT: HOÀN TÁC` (độ lệch trung bình −0,0016 không dương). Đã gỡ mã. Rủi ro còn lại: test 1 mảnh/bộ n_ub ~1800 chạm hạn 100 s (vẫn ghi lời giải hợp lệ, 105 s < 120 s).

**Ý tưởng tiếp**
- Gộp cách đếm đủ vào lần hiệu chỉnh lại effort 1.0 ở mốc sau (nếu người dùng đồng ý quy tắc "không kém hơn").

### E004 · Khung mảnh lớn lát lưới + mảnh nhỏ lấp khe bằng greedy · GIỮ

| Ngày | Thời lượng | Commit (tag) | Tầng · effort · seed | Token |
|---|---|---|---|---|
| 2026-12-15 | 40 phút | `0ae81b4` (`E004`) | dev · 0.1 · 1 | ~40 k |

**Giả thuyết**
- Nguồn ý tưởng: E003 (giới hạn là mật độ khối); phiên 1 ghi rủi ro "khối tách rời thì mất phần mảnh nhỏ lấp lỗ giữa các bộ mà B0 đang tận dụng". Mảnh < 0,2 × mảnh lớn nhất chiếm 33 % diện tích ở `set_000678`, 21 % ở `set_000869` (hai test tile thua B0).
- Giả thuyết: lát lưới chỉ phần "khung" (cặp 180° của các mảnh có diện tích ≥ 0,2 × mảnh lớn nhất), giữ mảnh lớn của N bộ trái nhất (N = n tốt nhất + 1, + 2), rồi đặt mảnh nhỏ của từng bộ bằng greedy vào khe trên toàn tấm, sẽ đặc hơn khối chứa cả mảnh nhỏ.
- Phản biện: khung lát đặc quá thì không còn khe cho mảnh nhỏ; greedy đặt từng mảnh tốn nhiều lượng việc.
- Dự đoán và điều kiện hủy: +1 bộ ở các test nhiều mảnh nhỏ; hủy nếu có test xấu mới.

**Thay đổi** (đúng một thứ): thêm loại ứng viên "khung" (loại 2) vào danh sách ứng viên và vào khởi động lại ngẫu nhiên; ở giai đoạn lấp rìa, ứng viên khung được cắt còn N bộ mảnh lớn rồi lấp. Lần thử đầu chưa cắt: khung `set_000678` chứa 48 bộ ống quần và mảnh nhỏ chỉ đủ cho 6 bộ, nên thêm bước cắt trước khi đo dev.

**Kết quả** (`experiments/E004/result_dev.json`)

| Chỉ số | Mốc trước (B0) | Nền tile E002 | Sau (E004) | Δ so B0 / so E002 |
|---|---|---|---|---|
| Điểm TB n/n_ub (có trọng số) | 0,7232 | 0,7349 | **0,7452** | +0,0220 / +0,0103 |
| Ghép cặp: tăng / bằng / giảm | | | 20/19/1 (so B0); 11/27/2 (so E002) | CI95 [+0,0104; +0,0347] / [+0,0040; +0,0182] |
| Tổng n | 742 | 754 | 765 | |
| Hợp lệ | 40/40 | 40/40 | 40/40 | |
| Giờ chạy mỗi test, s (giờ thật TB · lớn nhất / CPU TB · lớn nhất; 7 luồng) | 75,4 · 86,7 (CPU không đo, 4 luồng) | 2,8 · 4,6 / CPU 2,2 · 3,6 | 2,4 · 3,7 / CPU 2,0 · 3,3 | |

![bố cục E004 trên set_000000](experiments/E004/layout_set_000000.png)

![E004 trên set_000678: khung ống quần + mảnh nhỏ lấp khe, 33 bộ (E002: 31)](experiments/E004/layout_set_000678.png)

**Nhận xét**
- ↑ so E002: `set_000678` 31 → 33, `set_000330` 26 → 28, `set_000251` 22 → 24, `set_000900` 14 → 15 (trọng số 47), `set_000711`, `set_000136`, `set_000207`, `set_000681`, `set_000638`, `set_000253`, `set_000352` (+1).
- ↓ so E002: `set_000376` 35 → 33, `set_000341` 8 → 7 (trọng số 1): dòng ngẫu nhiên đổi (3 loại khối thay vì 2) và ngân sách chia thêm cho khung; chưa tách được nguyên nhân.
- ↓ so B0: chỉ còn `set_000869` (22 → 21).
- → Khung + mảnh nhỏ lấp khe kết hợp được ưu điểm của lưới (mảnh lớn đều đặn) và của B0 (mảnh nhỏ chui vào khe).

**Quyết định**
- `VERDICT: GIỮ` (cận dưới khoảng tin cậy +0,0104 > ngưỡng 0,0020). Mốc `dev_e0.1` chuyển sang E004; luật trở lại như PROTOCOL.
- Thêm một giai đoạn lặp mới → chạy mốc giữa phiên ngay (PROTOCOL mục 6).

**Ý tưởng tiếp**
- Ngưỡng "mảnh lớn" (0,2) và số bộ giữ lại (n+1, n+2) đang chọn tay; thử nhiều ngưỡng làm ứng viên.
- Giai đoạn lấp rìa chỉ đặt từng mảnh theo "mép phải nhỏ nhất"; mảnh nhỏ có thể cần nhiều góc xoay hơn (8 góc).

### E003 · Ghép hai lưới theo chiều dài (đuôi tấm lát bằng cách lát khác) · HOÀN TÁC

| Ngày | Thời lượng | Commit (tag) | Tầng · effort · seed | Token |
|---|---|---|---|---|
| 2026-12-15 | 30 phút | `d29e926` (`E003`), gỡ bằng `f7eda31` | dev · 0.1 · 1 | ~30 k |

**Giả thuyết**
- Nguồn ý tưởng: E002, đuôi tấm ~350 mm bỏ trống ở `set_000900`.
- Giả thuyết: lấy k cột đầu của một cách lát tốt, phần đuôi [s, L] (s = max_x + g) lát bằng cách lát gom được nhiều nhất trong mọi ứng viên, sẽ thêm bộ ở các test bị lượng tử hóa.
- Phản biện: nếu mật độ khối mới là giới hạn thì đuôi không chứa nổi thêm một bộ dù lát kiểu gì.
- Dự đoán và điều kiện hủy: +1 bộ ở vài test có đuôi trống; hủy nếu Δ = 0.

**Thay đổi** (đúng một thứ): thêm bước ghép (k cột của 4 cách lát tốt nhất × mọi ứng viên cho đuôi, 4 độ lệch x) trước bước lấp rìa. Bản đầu dịch đuôi sát trái bằng chia đôi; gỡ lỗi cho thấy các khối tốt nhất có ax = bề rộng khối + g (cột không đan nhau) nên bỏ bước dịch.

**Kết quả** (`experiments/E003/result_dev.json`)

| Chỉ số | Mốc B0 | Nền tile E002 | E003 | Δ so B0 / so E002 |
|---|---|---|---|---|
| Điểm TB n/n_ub (có trọng số) | 0,7232 | 0,7349 | 0,7349 | +0,0117 / **0,0000** |
| Ghép cặp: tăng / bằng / giảm | | | 14/22/4 (so B0); 0/40/0 (so E002) | CI95 [−0,0017; +0,0260] |
| Giờ chạy mỗi test, s (giờ thật TB · lớn nhất / CPU TB · lớn nhất; 7 luồng) | 75,4 · 86,7 (CPU không đo, 4 luồng) | 2,8 · 4,6 / CPU 2,2 · 3,6 | 2,7 · 4,4 / CPU 2,2 · 3,7 | |

![bố cục E003 trên set_000000](experiments/E003/layout_set_000000.png)

**Nhận xét**
- → Không test nào đổi n. Gỡ lỗi trên `set_000900`: sau 4 cột (x = 4742) có 11 bộ; lên 15 bộ (bằng B0) thì đuôi 1257 × 1500 mm phải chứa 4 bộ, tức mật độ ~96 %: không thể. **Giới hạn là mật độ khối (~68 % so với ~75 % của B0), không phải đuôi.**

**Quyết định**
- `VERDICT: HOÀN TÁC` (chưa đủ bằng chứng: +0,0117 so B0, CI95 [−0,0017; +0,0260]). So nền tile: Δ = 0, không đạt → gỡ mã (`git revert`).

**Ý tưởng tiếp**
- Tăng mật độ: chỉ lát "khung" mảnh lớn, mảnh nhỏ đặt greedy vào khe trên toàn tấm (điểm mạnh của B0). Bằng chứng: mảnh < 0,2 × mảnh lớn nhất chiếm 33 % diện tích ở `set_000678`, 21 % ở `set_000869` (hai test tile thua B0), 3 % ở `set_000000` (tile thắng).

### E002 · Khối 2 bộ từ cặp mảnh xoay 180° · HOÀN TÁC (so B0) · vào nền tile

| Ngày | Thời lượng | Commit (tag) | Tầng · effort · seed | Token |
|---|---|---|---|---|
| 2026-12-15 | 35 phút | `16957ea` (`E002`) | dev · 0.1 · 1 | ~40 k |

**Giả thuyết**
- Nguồn ý tưởng: E001 "Ý tưởng tiếp"; hình `set_000968` của T0 có khe tam giác giữa các ống quần cùng chiều.
- Giả thuyết: ghép mỗi mảnh với bản xoay 180° của nó (dịch sát nhau khe g, chọn hộp bao chung nhỏ nhất, quét 41 độ lệch theo mỗi phía) rồi xếp các cặp thành khối 2 bộ sẽ đặc hơn khối 1 bộ.
- Phản biện: cặp cứng làm mất tự do; mảnh nhỏ ghép cặp có thể phí chỗ; khối 2 bộ làm đuôi tấm lượng tử hóa thô hơn (2 bộ/khối).
- Dự đoán và điều kiện hủy: +0,01 so với nền tile; hủy nếu có test xấu mới.

**Thay đổi** (đúng một thứ): thêm loại ứng viên khối "2 bộ từ cặp 180°" bên cạnh khối 1 bộ (cùng danh sách h, cùng khởi động lại ngẫu nhiên). Bộ đặt greedy được tổng quát hóa thành đặt "đơn vị cứng" (1 mảnh là trường hợp riêng, hành vi cũ giữ nguyên).

**Kết quả** (`experiments/E002/result_dev.json`)

| Chỉ số | Mốc B0 | Nền tile E001 (40 test) | E002 | Δ so B0 / so E001 |
|---|---|---|---|---|
| Điểm TB n/n_ub (có trọng số) | 0,7232 | 0,7097 | **0,7349** | +0,0117 / +0,0252 |
| Ghép cặp: tăng / bằng / giảm | | | 14/22/4 (so B0); 22/17/1 (so E001) | CI95 [−0,0027; +0,0261] / [+0,0119; +0,0387] |
| Hợp lệ | 40/40 | 40/40 | 40/40 | |
| Giờ chạy mỗi test, s (giờ thật TB · lớn nhất / CPU TB · lớn nhất; 7 luồng) | 75,4 · 86,7 (CPU không đo, 4 luồng) | 2,5 · 4,1 / CPU 2,1 · 3,8 | 2,8 · 4,6 / CPU 2,2 · 3,6 | |

![bố cục E002 trên set_000000](experiments/E002/layout_set_000000.png)

![E002 trên set_000968: cặp ống quần đan nhau, 7 bộ (T0: 6)](experiments/E002/layout_set_000968.png)

![E002 trên set_000900: đuôi tấm ~350 mm bỏ trống](experiments/E002/layout_set_000900.png)

**Nhận xét**
- ↑ `set_000096` (5 → 6), `set_000341` (7 → 8), `set_000876` (11 → 12, trọng số 73), `set_000376` (33 → 35): cặp ống quần 180° gần thành chữ nhật.
- ↓ so B0: `set_000900` (15 → 14, trọng số 47), `set_000869`, `set_000681`, `set_000678`: đuôi tấm bỏ trống vì không vừa cả một khối 2 bộ (hình `set_000900`).
- → Cặp 180° là bước nhảy lớn nhất của tile; chỗ hụt còn lại chủ yếu ở đuôi tấm (lượng tử hóa theo bề rộng khối).

**Quyết định**
- `VERDICT: HOÀN TÁC` (chưa đủ bằng chứng: độ lệch +0,0117, CI95 [−0,0027; +0,0261], 14 tăng / 4 giảm). Mốc vẫn là B0.
- So nền tile E001: cận dưới CI +0,0119 > 0,002, không test xấu mới → **đưa vào nền tile** (quy tắc nền tile ở Bước 0).

**Ý tưởng tiếp**
- Ghép hai lưới theo chiều dài: k cột của lưới tốt nhất, phần đuôi lát bằng lưới khác (vd. khối 1 bộ hẹp hơn), dịch sát bằng chia đôi. Bằng chứng: đuôi trống ở `set_000900`, `set_000968`.

### E001 · Tile T0 bằng Rust (khối 1 bộ greedy, vector lát chia đôi, gom mảnh, lấp rìa) · HOÀN TÁC

| Ngày | Thời lượng | Commit (tag) | Tầng · effort · seed | Token |
|---|---|---|---|---|
| 2026-12-15 | ~2 giờ (gồm bước 0) | `4e29064` (`E001`) | dev · 0.1 · 1 (và seed 2) | ~120 k |

**Giả thuyết**
- Nguồn ý tưởng: PROTOCOL mục 1; `research/nesting_sota_2026.md` (tiling, nhận xét §12 của sparrow về tập lặp).
- Giả thuyết: lặp một khối 1 bộ theo lưới 2 vector nhỏ nhất (gom cả mảnh của khối bị cắt ở biên) cho n ≥ B0 trên dev.
- Phản biện: khối 1 bộ dựng bằng greedy không đặc hơn B0; với bộ to (n_ub nhỏ), phần đuôi tấm hẹp hơn một khối bị bỏ phí (tối đa ~1 cột).
- Dự đoán và điều kiện hủy: dự đoán ngang B0 (±0,01); hủy nếu có test xấu mới.

**Thay đổi**
- `solver/src/geom.rs` (kernel khoảng cách f64), `layout.rs` (lưới không gian + greedy quét trái-dưới như B0: 4 góc, 24 mức y, nhảy qua hộp bao rồi chia đôi, nén xuống/trái), `tile.rs` (khối trong dải cao h ∈ {1500/k, k=1..8} ∪ {1; 1,3; 1,7}·√A_bộ; a = (ax, 0) nhỏ nhất bằng quét + chia đôi, kiểm mọi bội; b = (bx, by) với 8 giá trị bx; 16 độ lệch gốc; gom mọi mảnh nằm trọn trong tấm; lấp rìa greedy cho bộ n+1, n+2...), `main.rs` (hợp đồng CLI, khởi động lại ngẫu nhiên theo seed trong 35 % ngân sách, lấp rìa phần còn lại; kiểm lại toàn bộ ở khe 1,0002 trước khi ghi).

**Kết quả** (`experiments/E001/result_dev.json`, dừng sớm sau 19/40 test; bản đủ 40 test: `experiments/E001_s1`)

| Chỉ số | Mốc trước (B0) | Sau (E001) | Δ |
|---|---|---|---|
| Điểm TB n/n_ub (có trọng số) | 0,7232 | 0,7078 (19 test) / 0,7097 (40 test) | −0,0135 (40 test) |
| Ghép cặp: tăng / bằng / giảm | | 1 / 9 / 9 (19 test); 4 / 18 / 18 (40 test) | CI95 [−0,0443; −0,0062] (19 test) |
| Hợp lệ | 40/40 | 19/19 (40/40 ở bản đủ) | |
| Giờ chạy mỗi test, s (giờ thật TB · lớn nhất / CPU TB · lớn nhất; 7 luồng) | 75,4 · 86,7 (CPU không đo, 4 luồng) | 51,2 · 914,5 / CPU 2,5 · 4,4 (máy tắt giữa chừng ở `set_000250`); bản đủ: 2,5 · 4,1 / CPU 2,1 · 3,8 | |

![bố cục E001 trên set_000000](experiments/E001/layout_set_000000.png)

![bố cục T0 trên set_000968](experiments/E001/layout_set_000968_T0.png)

**Nhận xét**
- ↑ `set_000664` (+1, n_ub 16), `set_000746` (+2): bộ có nhiều mảnh cùng cỡ, lưới đều thắng greedy.
- ↓ `set_000968` (7 → 6, trọng số 41), `set_000900`, `set_000297` (−1, trọng số 35–47): khối 1 bộ có khe tam giác giữa các ống quần cùng chiều (hình trên), và đuôi tấm ~600 mm bỏ trống vì không đủ chỗ cho cả một bộ.
- ⚠ `git_dirty` = true vì `bench/baseline/smoke_e0.1.json` chưa được commit lúc chạy (mã solver đã commit).
- → T0 nhanh (≤ 4,4 s CPU ở effort 0.1) nhưng chưa đặc bằng B0; tile hội tụ sau < 1 M work ở đa số test.

**Quyết định**
- `VERDICT: HOÀN TÁC` (dừng sớm: cận trên khoảng tin cậy < 0).
- Mốc vẫn là B0. Mã T0 giữ làm nền cho hướng tile (xem "Diễn giải HOÀN TÁC" ở Bước 0).

**Ý tưởng tiếp**
- Khối 2 bộ, mỗi mảnh ghép cặp với bản xoay 180° của nó (ống quần thon xoay ngược đan thành gần chữ nhật): bằng chứng là khe tam giác trong hình `set_000968`.
- Làm chặt khối sau khi dựng (gỡ và đặt lại từng mảnh), vì khối được lặp hàng chục lần nên mỗi mm bớt được nhân lên.


## Mẫu một mục thí nghiệm (sao chép, điền, đặt mục mới nhất lên trên cùng, ngay dưới đường kẻ này)

### E000 · Tên ngắn của thay đổi · GIỮ / HOÀN TÁC

| Ngày | Thời lượng | Commit (tag) | Tầng · effort · seed | Token |
|---|---|---|---|---|
| 2026-12-15 | 40 phút | `abc1234` (`E000`) | dev · 0.1 · 1 | ~8 k |

**Giả thuyết**
- Nguồn ý tưởng: _(mục nào, bằng chứng nào)_
- Giả thuyết: _(một câu, có thể kiểm bằng số)_
- Phản biện: _(vì sao có thể sai)_
- Dự đoán và điều kiện hủy: _(vd: dự đoán điểm TB +0,02; hủy nếu có test xấu mới hoặc CI cắt 0)_

**Thay đổi** (đúng một thứ)
- `solver/src/...`: _(đổi gì, vì sao chỉ đổi thứ này)_

**Kết quả** (`experiments/E000/result_dev.json`)

| Chỉ số | Mốc trước | Sau | Δ |
|---|---|---|---|
| Điểm TB n/n_ub (có trọng số) | | | |
| Ghép cặp: tăng / bằng / giảm | | | CI95 [ , ] |
| Hợp lệ | | | |
| Giờ chạy mỗi test, s (giờ thật TB · lớn nhất / CPU TB · lớn nhất; số luồng) | | | |

![bố cục E000 trên set_000000](experiments/E000/layout_set_000000.png)

**Nhận xét** (gộp chung, chỉ nêu test đáng chú ý)
- ↑ `set_xxxxxx`: _(tăng nhiều nhất, vì sao)_
- ↓ `set_yyyyyy`: _(giảm, nghi do đâu)_
- ⚠ _(test đặc biệt: bị cắt giờ, hết bộ nhớ, ca biên...)_
- → _(tóm một dòng: mạnh ở loại test nào, yếu ở loại nào)_

**Quyết định**
- `VERDICT: ...` (lý do do bench in ra: _..._)
- _(một dòng: giữ hay hoàn tác, và vì sao)_

**Ý tưởng tiếp**
- _(một đến ba gạch đầu dòng, kèm bằng chứng từ kết quả trên)_
