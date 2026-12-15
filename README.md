# IT Hackathon 2026 – Repo chung của team

Bài toán: **nesting 2D / lập sơ đồ cắt vải** (tấm vải 6000 × 1500 mm, xếp nhiều bộ mảnh rập nhất có thể, xoay tự do, không lật, khe cắt ≥ 1 mm).

| Thư mục | Nội dung |
|---|---|
| [`checker/`](checker/README_checker.md) | Checker dùng chung (bản tự dựng, mô phỏng checker của BTC) + test + script audit dataset. **Đã đóng băng**, không sửa nếu chưa báo cả nhóm. |
| [`dataset/official/`](dataset/README.md) | 1000 file huấn luyện của BTC (`train/set_000000.json` … `set_000999.json`). |
| [`dataset/extra/`](dataset/README.md) | 45 file do team tự sinh để phủ các trường hợp BTC không có (hình tròn, mảnh lõm, 256 đỉnh…). |
| `solver/solve.py` | Solver Python (bản E006, 566 bộ trên tập `fast`). **Đọc [`docs/BAO_CAO_THI_NGHIEM.pdf`](docs/BAO_CAO_THI_NGHIEM.pdf) trước** (báo cáo có hình minh họa), rồi `experiments.md`. |
| `dataset/tools/gen_extra.py` | Script sinh `dataset/extra` (seed cố định, tái lập được). |

## Bắt đầu nhanh

```powershell
git clone <link-repo>
cd <thu-muc-repo>
python checker/checker.py checker/examples/example_input.json checker/examples/example_output_ok.json
python -m unittest discover -s checker -v
```

Chỉ cần Python 3 (chuẩn thư viện, không cần `pip install`). Chi tiết: [`checker/README_checker.md`](checker/README_checker.md).

## Quy ước chung

- Mỗi solver là CLI `solve input.json output.json`; so sánh bằng cùng một checker.
- Khi xuất kết quả: in tọa độ ≥ 9 chữ số thập phân và chừa khe ~1.001 mm.
- Không commit file kết quả lớn hay tài liệu riêng (đã có trong `.gitignore`).
