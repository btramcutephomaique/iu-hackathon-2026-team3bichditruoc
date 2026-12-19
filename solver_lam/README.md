# solver_lam: solver của Lâm (E18) + sparrow tự đóng gói, build 100% offline

**Nguồn ý tưởng và thuật toán:** nhánh `origin/experiment/periodic-block` (Lâm, commit `e1ccf16`, thư mục `experiment-lam-periodic-block/`).
Thuật toán: dùng sparrow giải khối 1–3 bộ, nén khối nhiều đợt (warm start), 2 lượt song song khác seed, lát trộn cỡ khối,
và nén khối **tuần hoàn** (mép phải dính mép trái) rồi cắt cửa sổ 6000 mm. Mô tả đầy đủ: `docs/THUAT_TOAN.md` và `experiments/BAO_CAO.md` trong nhánh của Lâm.

## Cái gì ở đây

| Thư mục / file | Nội dung |
|---|---|
| `py/sparrow_block5.py`, `periodic_lib.py`, `ub_gap.py` | Lớp bọc Python của Lâm (E18). Khác bản gốc: chỉ bỏ `nice` trên Windows, thêm `LAM_SEED` (seed của cả lần chạy), và **ghi sẵn file output rỗng hợp lệ (n = 0) ở đầu** để không bao giờ thiếu file (Lâm ghi file ở cuối; test smoke ở effort 0.1 từng mất file 1 lần/3) |
| `sparrow/` | sparrow 0.3.0 (MIT, J. Gardeyn), commit `6186a79`, **đã áp bản vá của Lâm** (`patches/`), kèm `Cargo.lock` và `vendor/` (mọi thư viện, kể cả jagua-rs 2.0.0 MPL-2.0, không sửa). `data/` và `.github/` của upstream đã bỏ |
| `nesting/` | Crate Rust của Lâm (checker vector chính xác + baseline raster BLF làm nghiệm dự phòng), kèm `vendor/` |
| `lam_solve.py` | Cầu nối cho `bench.py`: `python solver_lam/lam_solve.py IN OUT --effort F --seed N`. Ngân sách = 105 s × effort; 2 lượt = 4 luồng sparrow (đổi bằng `LAM_LANES`) |
| `build_offline.sh` | Build cả hai crate, không cần mạng |

## Build và chạy (offline)

Cần Rust (cargo) ≥ 1.90, Python 3 + numpy (shapely chỉ cho `ub_gap`, có thì tốt, không có vẫn chạy).

```sh
sh solver_lam/build_offline.sh        # cargo build --release --offline --frozen, ~2 phút
python solver_lam/lam_solve.py dataset/official/train/set_000352.json out.json
python checker/checker.py dataset/official/train/set_000352.json out.json --strict
python bench.py --solver "python solver_lam/lam_solve.py" --tier dev --effort 1.0 --seed 1 --jobs 1 --exp X --no-figure --no-save
```

## Số đo (dev 40 file, effort 1.0, seed 1, `--jobs 1`, 4 luồng sparrow, giờ thật ~100 s/file; máy: i5-10310U, Windows 10, 8 luồng)

| Solver | Tổng bộ | Vải dùng TB | WA TB/file (mm²) | Hợp lệ |
|---|---|---|---|---|
| Lâm E18, sparrow gốc, **Lâm tự đo** (máy Lâm) | 853 | 82,15% | 1.606.512 | 0/40 lỗi (Lâm báo) |
| Bản này, sparrow **vendor offline** (`experiments/LAM_vendor`) | 846 | 81,34% | 1.679.759 | 40/40 |
| Đối chứng cùng máy, sparrow **clone + build có mạng** đúng cách của Lâm (`experiments/LAM_orig`) | 845 | 81,24% | 1.688.469 | 40/40 |
| anh Bình v2 (S6_E001 / E001b, seed 1 / 2) | 827 / 831 | 79,76% / 80,11% | 1.821.396 / 1.790.163 | 40/40 |
| S4_E008 (nhóm, 4 luồng) | 821 | 79,08% | 1.882.933 | 40/40 |

- Vendor so với đối chứng cùng máy: 3 hơn / 35 bằng / 2 kém, +1 bộ ⇒ **đóng gói offline không làm đổi hiệu năng** (chỉ 1 seed mỗi bên; mã sparrow giống hệt bằng `diff`, chỉ khác phiên bản thư viện phụ `cc` 1.15.0 so với 1.14.0).
- Cả hai bản trên máy ta thấp hơn số của Lâm 7–8 bộ: nguyên nhân chưa rõ (máy, hệ điều hành, seed; chưa phân biệt được khỏi nhiễu một lượt, nhiễu hai seed của anh Bình là ~4 bộ).
- Giờ chạy: lớn nhất 101,9 s (vendor) / 102,5 s (đối chứng), khe nhỏ nhất 1,002 mm.

## Chưa kiểm / rủi ro

- `hard` và `extra` ở effort 1.0 chưa chạy (chỉ smoke 8 test ở effort 0.1). Hình tròn được Lâm thay bằng đa giác 48 cạnh ngoại tiếp.
- Không có người gác cứng hạn giờ như `solver_cpp` (S6_E002): sparrow dừng ở T0 + budget − 6 s, kill dự phòng thêm 10–15 s ⇒ trường hợp xấu nhất có thể sát 120 s. Số lượt lấy `cpu_count // 2` (đã ép 2 trong `lam_solve.py`), không đọc hạn mức cgroup.
- Đã thấy 2/3 lần smoke effort 0.1 (7 job song song) mất file output ở `set_000943` trước khi thêm file rỗng an toàn; với giờ thật 100 s chưa gặp.
- `vendor/` nặng ~290 MB (có `winapi-*-gnu`, cần cho toolchain `x86_64-pc-windows-gnu` của máy này). BTC có chấp nhận nộp thư mục này hay yêu cầu chỉ file chạy hay không: **chưa kiểm luật nộp bài**.
- `Cargo.lock` của sparrow lấy từ bản build chẩn đoán ngày 16/12 (upstream không commit `Cargo.lock`, mỗi lần build có mạng sẽ lấy phiên bản mới nhất).
