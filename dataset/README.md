# Dataset

## `official/` – dataset của BTC

- Nguồn: https://github.com/miqua2308/ITHackathon (bản sao nguyên văn, README gốc ở `official/README_BTC.md`).
- 1000 file `train/set_000000.json … set_000999.json`; 6–16 loại mảnh, 9–40 mảnh/bộ, đa giác 4–96 đỉnh, toàn đa giác (không có hình tròn).
- Mảnh là đường viền rập quần thật. Bộ chấm của BTC (về sau) dùng đường viền hoặc khoảng giá trị khác, nên cần tổng quát hóa.

## `extra/` – dữ liệu **do team tự sinh** (KHÔNG phải của BTC)

45 file `extra_NNN_<kịch bản>_<k>.json`, sinh bởi `tools/gen_extra.py` (seed cố định). Cùng format input của BTC (L=6000, W=1500, đỉnh ngược chiều kim đồng hồ, đa giác đơn, bbox sát gốc, ≤ 6 chữ số thập phân), đã qua `checker/audit_dataset.py`.

| Kịch bản | Số file | Điểm đặc biệt |
|---|---|---|
| `circles_only` | 4 | chỉ hình tròn, bán kính 1–450 |
| `mixed_circles` | 4 | tròn + đa giác |
| `concave` | 5 | sao, lược, chữ U/L/C, lõm mạnh |
| `tiny_huge` | 4 | mảnh 2–12 mm và mảnh lớn đến ~1450 × 5800 mm |
| `many_vertices` | 3 | đa giác đến 256 đỉnh |
| `collinear` | 3 | nhiều đỉnh thẳng hàng trên cạnh |
| `one_type_40` | 3 | 1 loại × 40 mảnh |
| `single_piece` | 2 | bộ chỉ có 1 mảnh |
| `types_30` | 3 | 30 loại mảnh (tối đa của đề) |
| `near_rect` | 3 | gần chữ nhật (lệch nhẹ) |
| `needles` | 3 | tam giác nhọn, mỏng |
| `mirror_pairs` | 4 | cặp mảnh gương L/R là hai loại riêng |
| `random_mix` | 4 | trộn ngẫu nhiên |

Sinh lại: `python dataset/tools/gen_extra.py` (ghi đè `dataset/extra`, kết quả giống hệt mỗi lần).
Audit: `python -I checker/audit_dataset.py dataset/extra` và `python -I checker/audit_dataset.py dataset/official --btc`.

Lưu ý: kích thước mảnh và tổng diện tích bộ ở `extra` do ta tự chọn, không phản ánh phân phối của bộ chấm thật; dùng để thử độ bền (edge case) của solver, không dùng để ước lượng điểm.
