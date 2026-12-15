# Nhánh nghiên cứu E001–E006: solver Target-BigFirst-BLF

Nhánh này chứa **một đợt nghiên cứu hoàn chỉnh** trên bài toán nesting (xếp rập vải 6000 × 1500 mm, khe ≥ 1 mm, tối đa 2 phút mỗi test): solver, công cụ đo, dữ liệu, nhật ký thí nghiệm và báo cáo tổng hợp. Nhánh `main` chỉ có đề bài, checker và dataset (điểm xuất phát sạch); nhánh này **không được merge vào `main`**.

## Đọc theo thứ tự

1. [`docs/BAO_CAO_THI_NGHIEM.pdf`](docs/BAO_CAO_THI_NGHIEM.pdf): báo cáo có hình minh họa: hướng đi, solver hoạt động thế nào, kết quả, điểm yếu, các thí nghiệm E001–E006.
2. [`experiments.md`](experiments.md): nhật ký chi tiết từng thí nghiệm (tiếng Việt); mục "Tóm tắt" ở đầu.
3. [`solver/solve.py`](solver/solve.py): mã solver (~340 dòng, bản E006).
4. [`docs/CONTEXT.md`](docs/CONTEXT.md): đề bài rút gọn (đề gốc: `docs/De_thi_IT_Hackathon_2026.docx`).

## Kết quả đo (bản E006)

| Tập test | Tổng số bộ n | Hiệu suất TB | Hợp lệ | Thời gian lớn nhất |
|---|---|---|---|---|
| `fast` (33 test phân tầng) | 566 (E001: 513) | ≈ 71,7 % | 33/33 | 90,0 s |
| `stress` (8 test nặng) | 53 (đo ở E005) | ≈ 66 % | 8/8 | 88,6 s |
| `extra` (45 ca biên) | 1415 (đo ở E005) | không so sánh | 45/45 | 87,6 s |

Chưa đo: `std`, `holdout`, `full`, và checker chính thức của BTC (checker trong repo do team tự viết).

## Cấu trúc

| Đường dẫn | Nội dung |
|---|---|
| `solver/solve.py` | Solver Python (numpy + shapely), CLI `solve.py input.json output.json` |
| `bench.py`, `bench/` | Chạy solver + checker trên một tập test cố định, in bảng và dòng `VERDICT:`; `manifest_*.json` là danh sách test từng tầng, `best_*.json` là kết quả tốt nhất đã đo |
| `checker/` | Checker dùng chung (đóng băng), test, audit dataset |
| `dataset/` | `official/` 1000 file BTC, `extra/` 45 ca biên tự sinh |
| `experiments.md` | Nhật ký thí nghiệm |
| `research/nesting_sota_2026.md` | Ghi chú nghiên cứu các phương pháp nesting hiện đại |
| `plots/`, `tools/plot_layout.py` | Hình bố cục `set_000000` (E001: 24 bộ, E006: 27 bộ) và script vẽ |
| `docs/` | Báo cáo PDF, đề bài |
| `DECLARATIONS.md` | Công cụ, thư viện, AI đã dùng |

## Chạy lại

Cần Python 3.11+, `numpy`, `shapely`; vẽ hình cần thêm `matplotlib`. Solver không dùng mạng.

```powershell
pip install numpy shapely matplotlib
python solver/solve.py dataset/official/train/set_000000.json out.json
python checker/checker.py dataset/official/train/set_000000.json out.json --strict
python tools/plot_layout.py dataset/official/train/set_000000.json out.json layout.png
```

Mỗi lần chạy khoảng 4–90 giây (solver dùng hết ngân sách 90 s để thử thêm). Chạy bộ đo:

```powershell
python bench.py --solver "python solver/solve.py"
python bench.py --solver "python solver/solve.py" --set stress --time-limit 120
```

Tập `fast` mất khoảng 45 phút. Các tầng test (`fast`, `std`, `stress`, `holdout`, `extra`, `full`) được định nghĩa trong `bench/manifest_*.json`.

## Nếu muốn tiếp tục nghiên cứu

Tách nhánh mới từ nhánh này, giữ vòng lặp "sửa một thứ, chạy `bench.py`, theo dòng `VERDICT:` giữ hoặc hoàn tác, ghi vào `experiments.md`". Các hướng đã thử và chưa thử nằm trong mục "Tóm tắt" của `experiments.md` và trong báo cáo PDF; các "ý tưởng ứng viên" ở đó chỉ là suy luận của agent lúc đó, cần kiểm lại bằng số đo trước khi tin.
