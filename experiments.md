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

_(điền khi làm)_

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
