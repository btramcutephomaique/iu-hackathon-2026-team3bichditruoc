# Nhật ký thí nghiệm (phiên 2: lõi Rust, hướng lát gạch)

> Agent: đọc **khối Tóm tắt**, rồi mục thí nghiệm gần nhất (phần "Ý tưởng tiếp"). Luật đo: `docs/PROTOCOL.md`. Verdict lấy từ dòng `VERDICT:` của `bench.py`, không tự diễn giải lại.
> Mục thí nghiệm theo **Mẫu** ở cuối file. Viết ngắn, số liệu lấy từ `experiments/Exxx/result_*.json`.

## Tóm tắt

<!-- SUMMARY:START -->
Chưa có thí nghiệm nào (chưa có file `experiments/*/result_*.json`).
<!-- SUMMARY:END -->

- **Bản tốt nhất hiện tại:** _(chưa có; B0 Python phiên 1 là mốc so sánh, xem `research/session1_findings.md`)_
- **Mốc đã chạy (val / hard / giờ thật / holdout):** _(chưa có)_
- **Mức nhiễu đo được (hai seed):** _(chưa đo; việc của bước 0)_
- **Lượng việc để tile hội tụ / hiệu chỉnh effort 1.0:** _(chưa đo)_

### Các hướng đã thử

| Mã | Tên | Verdict | Điểm TB trước → sau | Ghi chú 1 dòng |
|---|---|---|---|---|

### Không nên thử lại

_(Chưa có.)_

### Hướng đáng thử tiếp

| Ý tưởng | Bằng chứng ủng hộ | Rủi ro | Từ mục |
|---|---|---|---|
| Kết quả bước 0 và E001 quyết định | | | |

## Bước 0 (chuẩn bị, trước E001)

_(Điền: mốc B0 Python trên `dev`, thăm dò jagua-rs, lượng việc để tile hội tụ, đo nhiễu hai seed. Xem PROTOCOL mục 7b.)_

---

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
| CPU lớn nhất (s) | | | |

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
