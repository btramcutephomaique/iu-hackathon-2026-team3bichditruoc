# Nhật ký thí nghiệm (phiên 3: lai tile + tối ưu chồng lấn kiểu sparrow)

> Agent: đọc **khối Tóm tắt**, rồi mục thí nghiệm gần nhất (phần "Ý tưởng tiếp"). Luật đo: `docs/PROTOCOL.md`. Verdict lấy từ dòng `VERDICT:` của `bench.py`, không tự diễn giải lại.
> Mục thí nghiệm theo **Mẫu** ở cuối file. Viết ngắn, số liệu lấy từ `experiments/S3_Exxx/result_*.json`.
> Phiên 2 (E001–E012, bản tốt nhất E010): `research/session2_experiments.md`, tóm tắt `research/session2_findings.md`. Khối tóm tắt dưới đây chỉ liệt kê thư mục `experiments/S3_*` (`python tools/exp_summary.py --all` để xem cả phiên 2).

## Tóm tắt

<!-- SUMMARY:START -->
Chưa có thí nghiệm nào (chưa có file `experiments/*/result_*.json`).
<!-- SUMMARY:END -->

- **Bản tốt nhất chính thức:** E010 của phiên 2 (tag `E010`), dev e0.1 0,7648 · dev e1.0 0,7777 · val e1.0 0,7856 · hard e1.0 0,7115 (ĐẠT) · holdout 0,7729 · giờ thật lớn nhất một mình 38,1 s.
- **Mốc so sánh:** `bench/baseline/dev_e0.1.json`, `val_e1.json`, `hard_e1.json` (đều là E010).
- **Mốc đã chạy trong phiên 3:** chưa có.

### Các hướng đã thử

| Mã | Tên | Verdict | Điểm TB dev trước → sau | Ghi chú 1 dòng |
|---|---|---|---|---|

### Không nên thử lại

_(chưa có)_

### Hướng đáng thử tiếp

_(cập nhật cuối phiên)_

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

_(chưa có)_

## Kết luận phiên

_(điền cuối phiên)_

---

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
