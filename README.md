# Nhánh nghiên cứu phiên 2: lõi Rust, hướng lát gạch (tile)

Bài toán: xếp rập vải (tấm 6000 × 1500 mm, khe ≥ 1 mm, tối đa 2 phút mỗi test) sao cho được nhiều **bộ** hoàn chỉnh nhất. Nhánh này **không được merge vào `main`**; `main` chỉ có đề bài, checker và dataset.

Phiên 1 (solver Python B0, E001–E006) nằm ở nhánh `research/e001-e006-target-blf` và ở `archive/session1/`. Phiên 2 viết lại lõi bằng **Rust** và thử hướng **lát gạch**: dựng một khối gọn, tìm vector lát nhỏ nhất giữ khe 1 mm, lát lên tấm rồi lấp rìa.

## Trạng thái

Hạ tầng đo đã sẵn sàng; `solver/` mới là **khung** (đúng hợp đồng CLI, xuất 0 bộ). Chưa có thí nghiệm nào của phiên 2. Mốc so sánh là B0 Python của phiên 1 (566 bộ trên tầng `fast` cũ, hiệu suất ≈ 71,7 %, số đo trên tập khác nên chưa so trực tiếp được).

## Đọc theo thứ tự

1. [`CLAUDE.md`](CLAUDE.md): điểm vào cho agent (vòng lặp, quy tắc cứng).
2. [`docs/PROTOCOL.md`](docs/PROTOCOL.md): luật đo, tầng test, verdict, mốc, môi trường.
3. [`experiments.md`](experiments.md): nhật ký thí nghiệm (mẫu ở cuối file).
4. [`research/session1_findings.md`](research/session1_findings.md), [`research/nesting_sota_2026.md`](research/nesting_sota_2026.md): kiến thức nền.
5. [`docs/REPORT_GUIDE.md`](docs/REPORT_GUIDE.md): cách viết báo cáo cuối; mẫu: [`docs/reference/BAO_CAO_SESSION1.pdf`](docs/reference/BAO_CAO_SESSION1.pdf).
6. [`docs/KICKSTART_PROMPT.md`](docs/KICKSTART_PROMPT.md): prompt khởi động vòng nghiên cứu.

## Cấu trúc

| Đường dẫn | Nội dung |
|---|---|
| `solver/` | crate Rust `tile_solver` (CLI `INPUT OUTPUT --effort --seed --deadline-s`) |
| `bench.py`, `tools/benchlib.py` | bộ đo: chạy solver + checker, so ghép cặp với mốc, in `VERDICT:` |
| `bench/manifests/`, `bench/baseline/`, `bench/manifests_report.txt` | tầng test (`smoke`/`dev`/`val`/`hard`/`holdout`) và mốc |
| `tools/` | `make_manifests.py`, `exp_summary.py`, `plot_layout.py`, `check_env.py`, `shelf_solver.py` (solver thử đường ống, không phải baseline) |
| `checker/` | checker dùng chung (đóng băng), test, audit dataset |
| `dataset/` | `official/` 1000 file BTC, `extra/` 45 ca biên, `tile_cases/` 20 ca cho tile (sinh bởi `dataset/tools/gen_tile_cases.py`) |
| `experiments.md`, `experiments/` | nhật ký và kết quả thô từng thí nghiệm |
| `research/`, `archive/session1/` | ghi chú phương pháp; solver Python, bench, nhật ký phiên 1 |
| `docs/` | đề bài, giao thức, hướng dẫn báo cáo, prompt khởi động, báo cáo phiên 1 |
| `DECLARATIONS.md` | công cụ, thư viện, AI đã dùng |

## Cài đặt và chạy

Máy: Windows 10, Python 3.11, Rust 1.100.1 (toolchain `stable-x86_64-pc-windows-gnu`, cần `gcc` của MSYS2 ucrt64 làm linker). Cài thư viện Python và kiểm tra môi trường:

```powershell
pip install -r requirements.txt
python tools/check_env.py
```

Build và chạy thử (thêm `%USERPROFILE%\.cargo\bin` vào PATH nếu `cargo` không có):

```powershell
cd solver; cargo build --release; cd ..
python bench.py --solver solver/target/release/tile_solver.exe --tier smoke
```

Các tầng test đã sinh sẵn; nếu mất, `python tools/make_manifests.py` sinh lại đúng như cũ (seed 2026). Kiểm tra dataset: `python -I checker/audit_dataset.py dataset/tile_cases`.
