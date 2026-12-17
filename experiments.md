# Nhật ký thí nghiệm (phiên 5: hướng và tài nguyên chờ người dùng chốt)

> Agent: đọc **khối Tóm tắt**, rồi mục thí nghiệm gần nhất (phần "Ý tưởng tiếp"). Luật đo: `docs/PROTOCOL.md`. Verdict lấy từ dòng `VERDICT:` của `bench.py`, không tự diễn giải lại.
> Mục thí nghiệm theo **Mẫu** ở cuối file. Viết ngắn, số liệu lấy từ `experiments/S5_Exxx/result_*.json`.
> Phiên 4 (S4_E001–S4_E010, bản tốt nhất S4_E008): `research/session4_experiments.md`, tóm tắt `research/session4_findings.md`. Khối tóm tắt dưới đây chỉ liệt kê thư mục `experiments/S5_*` (`python tools/exp_summary.py --all` để xem cả các phiên trước).

## Tóm tắt

<!-- SUMMARY:START -->
Chưa có thí nghiệm nào (chưa có file `experiments/*/result_*.json`).
<!-- SUMMARY:END -->

- **Bản tốt nhất chính thức (điểm xuất phát):** S4_E008 (tag `S4_E008`, luồng hợp tác, mặc định 2 luồng). dev e0.1 0,7938 · val e1.0 0,8179 (S4_E007, 2 luồng) · hard e1.0 0,7660 (S4_E006) · **holdout chưa chạy** (suất holdout còn nguyên) · giờ thật lớn nhất một mình 73,3 s (S4_E001; bản 2 luồng chưa đo lại một mình).
- **Mốc so sánh:** `bench/baseline/dev_e0.1.json` = S4_E008; `val_e1.json` = S4_E007; `hard_e1.json` = S4_E001.
- **Ngân sách thời gian:** 2 phút mỗi test. Trên laptop 4 nhân, 2 luồng có 5/100 test val chạm hạn 100 s. Số luồng phải chốt theo máy dùng để chấm.

### Các hướng đã thử

| Mã | Tên | Verdict | Điểm TB dev trước → sau | Ghi chú 1 dòng |
|---|---|---|---|---|

### Không nên thử lại

(phiên 4, đo được) khởi động lại nhiều vòng theo seed (S4_E002); ô tuần hoàn dựng từ ngẫu nhiên rồi nén, thay 1b hoặc chia ngân sách với 1b, kể cả bản khớp tấm (S4_E003, S4_E004); gỡ k bộ bên phải rồi chèn lại k+1 ở giai đoạn 2 (S4_E005); khối nhiều bộ từ cặp 180° ở giai đoạn 1 (S4_E009); dò lưới (ax, bx) kỹ hơn (chẩn đoán S4_E009: +0,3 % mật độ); xoay tinh cục bộ; thu cột kiểu sparrow; nhiều cột hơn; giai đoạn 2 dạng dải; ô 2D cho khối nhiều hàng (mục "Sàng lọc sau S4_E001").
(phiên 4 sau E009, đo được, không tính suất) hướng lệch trục ở giai đoạn 2 (S4_E010); gỡ và xếp lại trong cửa sổ trống nhất; xếp từ tấm trống bằng tách (cùng n với tile); nhiễu đổi chỗ 2 mảnh lớn giữa các lượt tách (2159 so với 2161); nén dần n+1 theo chiều dải (đã đo 2 lần: 708/712, 2129/2150); tăng ngân sách hoặc tăng tốc lõi (effort 2.0: +4 bộ/40 file).
(từ phiên 3, đo được) chỉ tăng ngân sách giai đoạn 2; thu dần dải kiểu sparrow; chỉnh tham số tách nhỏ (kiểm poles trước, 20 lượt, CD 1 mẫu, giữ mảnh dở của lấp rìa); 16 góc xoay đều toàn cục. Chi tiết: `research/session3_experiments.md` mục "Sàng lọc sau S3_E002".

### Hướng đáng thử tiếp

(suy luận, cuối phiên 4) vá quanh khung tile đã bão hòa. Còn hai đường: (1) nhiều nhân hơn (4 luồng hợp tác +0,76 % trên giả lập); (2) bộ xếp tự do kiểu sparrow mạnh hơn cho test n_ub nhỏ, ghép theo từng test với tile (tile thắng ở test dễ). Đồng đội báo 8/10 ở `set_000968` (mình 7/10), chưa kiểm checker và thời gian chạy.

## Bước 0 (chuẩn bị phiên 5)

Ngày 2026-12-17, nhánh `research/s5` tạo từ `63f63c6` (đóng phiên 4; mã solver = S4_E008). Hướng nghiên cứu và tài nguyên mới (máy, nhân, mã đồng đội…) chờ người dùng nêu.

## Mốc

_(chưa có)_

## Kết luận phiên

_(điền cuối phiên)_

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
