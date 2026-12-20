# IT Hackathon 2026 – nhánh `experiment/lam-periodic-block`

Nhánh thí nghiệm của Lâm, tách từ `main`. Bài toán: tấm vải 6000 × 1500 mm, xếp nhiều **bộ** mảnh rập hoàn chỉnh nhất có thể, xoay tự do, không lật, khe cắt ≥ 1 mm, mỗi test tối đa 2 phút.

**Hướng của nhánh:** dùng sparrow (strip packing, MIT) để giải từng **khối** 1–3 bộ, lát khối dọc vải, rồi vá sparrow để khối thành **khối tuần hoàn** (mép phải dính mép trái, mảnh được vắt qua chỗ nối). Thuật toán chi tiết ở [`docs/THUAT_TOAN.md`](docs/THUAT_TOAN.md).

## Cấu trúc

| Thư mục / file | Nội dung |
|---|---|
| [`docs/`](docs/) | Từ `main`: đề thi gốc, `CONTEXT.md`. Thêm: [`THUAT_TOAN.md`](docs/THUAT_TOAN.md) (thuật toán), [`RESEARCH.md`](docs/RESEARCH.md) (research, link bài báo), `images/` |
| [`solver/`](solver/) | Crate Rust `nesting` (`src/`: parser, checker vector chính xác, SVG, baseline raster BLF). `py/`: wrapper sparrow (`sparrow_block5.py` = E18, nộp bản này). `patches/`: bản vá sparrow. `setup_sparrow.sh`, `solve.sh` |
| [`experiments/`](experiments/) | [`BAO_CAO.md`](experiments/BAO_CAO.md): toàn bộ E0–E20 (giả thuyết, thay đổi, số đo, kết luận). `results/`: kết quả từng file trên dev40 của E13–E20 |
| [`bench/`](bench/) | Manifest: `team_dev40.txt` (40 file `dev` của nhóm), `bench100.txt`, `bench50.txt`, `dev_first.txt`, `synthetic/` (2 ca hình tròn/lõm) |
| [`tools/`](tools/) | `run_blk.sh` (chạy manifest), `check_with_team.py` (chấm bằng `checker/`), `cmp_e14.py` (so sánh), `analyze.py`, `xcheck.py`, `make_devset.py`, `digfill.py`/`seqdig.py` (E15, hướng đã bỏ) |
| `bench.py` | Chạy solver trên một manifest, chấm `--strict`, in tổng số bộ / % vải / thời gian, so ghép cặp với lần chạy trước |
| `dataset/`, `checker/` | Giữ nguyên từ `main` (checker đóng băng, không sửa) |

## Chạy

Cần: Rust (cargo), Python 3 + `numpy` + `shapely`, git.

```sh
solver/setup_sparrow.sh                              # tải sparrow commit 6186a79, áp bản vá, build
cargo build --release --manifest-path solver/Cargo.toml
pip install numpy shapely

solver/solve.sh dataset/official/train/set_000352.json out.json      # 1 test, ~100 s
python checker/checker.py dataset/official/train/set_000352.json out.json --strict

python3 bench.py bench/team_dev40.txt --label E18 --compare experiments/results/E16_dev40.jsonl   # ~70 phút / 4 lõi
python3 bench.py bench/team_dev40.txt --label thu --budget 30 --limit 3                          # chạy thử nhanh
```

`BUDGET` đổi ngân sách mỗi test (mặc định 105 s). `SCRIPT=sparrow_block4.py` chọn cấu hình khác (E16). `--lanes N` trong `solver/py/*.py` đổi số lượt song song (mặc định số lõi / 2, tối thiểu 2).

## Các mốc (40 file `dev` của nhóm, checker `--strict`, máy 4 lõi)

| Mốc | Solver | Tổng bộ | Vải dùng TB | Max s/test | Lỗi |
|---|---|---|---|---|---|
| P003 | `block_solver` (nhánh của anh trong nhóm, đối chiếu) | 832 | 80,19% | ~104 | – |
| E9 | Rust raster BLF + local search (nhánh này) | 799 | 76,67% | 56 | 0/40 |
| E14 | sparrow theo khối, dùng hết thời gian | 843 | 80,96% | 100,8 | 0/40 |
| E16 | + 2 lượt song song khác seed | 850 | 81,62% | 100,2 | 0/40 |
| **E18** | **+ khối tuần hoàn (bản nộp)** | **853** | **82,15%** | 100,0 | 0/40 |
| E19 / E20 | biến thể đuôi khối có tường / lượt chuyên vai | 852 / 851 | 81,86% / 81,73% | ~101 | 0/40 |

Kết quả dao động khoảng ±3 bộ giữa các lần chạy (lấy tốt nhất từng file qua 4 lần = 858), nên chênh lệch E18/E19/E20 chưa có ý nghĩa thống kê. Chi tiết và các hướng đã thử, đã bỏ: [`experiments/BAO_CAO.md`](experiments/BAO_CAO.md).

## Quy ước và lưu ý

- Ngân sách 105 s/test **vượt hạn nội bộ ~90 s** của repo (Lâm chọn chạy sát mốc 120 s). Máy chấm chậm hơn thì giảm `BUDGET`.
- Khe thực tế **1,002 mm** (jagua-rs dùng `f32`), tọa độ in 10 chữ số thập phân. Mọi nghiệm được checker vector chính xác (Rust) kiểm trước khi ghi; nếu sparrow lỗi vẫn có nghiệm dự phòng Rust BLF.
- Solver chạy offline, không nhận diện test theo tên file/hash.
- Không merge nhánh này vào `main`.

## Khai báo thư viện và AI

- **sparrow 0.3.0** (MIT, J. Gardeyn, [github.com/JeroenGar/sparrow](https://github.com/JeroenGar/sparrow)): engine tách chồng lấn, có bản vá riêng ở `solver/patches/` (chế độ tuần hoàn, `SPARROW_STOP_FIRST`). **jagua-rs 2.0.0** (MPL-2.0): engine hình học/va chạm, không sửa.
- **Rust:** serde, serde_json, rayon. **Python:** numpy, shapely (cận trên có khe, kiểm tra), cairosvg (chỉ xuất ảnh).
- **AI:** mã nguồn, bản vá và tài liệu của nhánh này do **Claude (Anthropic)** viết theo yêu cầu và định hướng của Lâm; mọi số liệu đo bằng các script trong nhánh.
