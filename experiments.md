# Nhật ký thí nghiệm (phiên 4: lai tile + tách chồng lấn, thay đổi cấu trúc giai đoạn 2)

> Agent: đọc **khối Tóm tắt**, rồi mục thí nghiệm gần nhất (phần "Ý tưởng tiếp"). Luật đo: `docs/PROTOCOL.md`. Verdict lấy từ dòng `VERDICT:` của `bench.py`, không tự diễn giải lại.
> Mục thí nghiệm theo **Mẫu** ở cuối file. Viết ngắn, số liệu lấy từ `experiments/S4_Exxx/result_*.json`.
> Phiên 3 (S3_E001–S3_E002, bản tốt nhất S3_E002): `research/session3_experiments.md`, tóm tắt `research/session3_findings.md`. Khối tóm tắt dưới đây chỉ liệt kê thư mục `experiments/S4_*` (`python tools/exp_summary.py --all` để xem cả các phiên trước).

## Tóm tắt

<!-- SUMMARY:START -->
Chưa có thí nghiệm nào (chưa có file `experiments/*/result_*.json`).
<!-- SUMMARY:END -->

- **Bản tốt nhất chính thức (điểm xuất phát):** S3_E002 (tag `S3_E002`, mã `da14106`), dev e0.1 0,7809 · val e1.0 0,8088 · hard e1.0 0,7588 (ĐẠT) · holdout 0,8094 · giờ thật lớn nhất một mình 72,3 s (M2 phiên 3, seed 1).
- **Holdout của S3_E002 đã chạy (M2 phiên 3), không chạy lại.** Cuối phiên 4 chỉ chạy holdout nếu có bản mới thay S3_E002; nếu không thì dùng số cũ, và cũng không chạy lại val/hard cho S3_E002.
- **Mốc so sánh:** `bench/baseline/dev_e0.1.json` = S3_E001 (S3_E002 cho cùng điểm dev, 0/40/0); `val_e1.json` = S3_E002 (M2, 3 luồng); `hard_e1.json` = S3_E002 (M2).
- **Ngân sách thời gian:** còn ~48 s trước 120 s ở test chậm nhất (`extra_017_many_vertices_0` 72,3 s một mình). Thay đổi làm tăng giờ chạy phải đo lại giờ thật.

### Các hướng đã thử

| Mã | Tên | Verdict | Điểm TB dev trước → sau | Ghi chú 1 dòng |
|---|---|---|---|---|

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

_(chưa có)_

## Kết luận phiên

_(điền cuối phiên)_

---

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
