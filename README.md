# IT Hackathon 2026 – Repo nền cho bài toán nesting (xếp rập vải)

Nhánh `main` là **điểm xuất phát sạch**: chỉ có đề bài, checker và dữ liệu, chưa có solver nào. Clone về để bắt đầu một đợt thí nghiệm mới.

Bài toán: tấm vải 6000 × 1500 mm, xếp nhiều **bộ** mảnh rập hoàn chỉnh nhất có thể, xoay tự do, không lật, khe cắt ≥ 1 mm, mỗi test tối đa 2 phút.

## Cấu trúc

| Thư mục | Nội dung |
|---|---|
| [`docs/`](docs/) | Đề thi gốc của BTC (`De_thi_IT_Hackathon_2026.docx`) và [`CONTEXT.md`](docs/CONTEXT.md): bản tóm tắt đề, đọc trước. |
| [`dataset/`](dataset/README.md) | `official/`: 1000 file huấn luyện của BTC. `extra/`: 45 ca biên tự sinh (hình tròn, mảnh lõm, 256 đỉnh, mảnh siêu nhỏ/lớn…) để thử độ bền. `tools/gen_extra.py` sinh lại `extra` (seed cố định). |
| [`checker/`](checker/README_checker.md) | Checker dùng chung (bản tự dựng mô phỏng checker của BTC), test và script audit dataset. Chỉ cần Python 3, không cần `pip install`. **Đã đóng băng**, không sửa nếu chưa báo cả nhóm. |

## Bắt đầu nhanh

```powershell
git clone https://github.com/btramcutephomaique/iu-hackathon-2026-team3doithong.git
cd iu-hackathon-2026-team3doithong
python checker/checker.py checker/examples/example_input.json checker/examples/example_output_ok.json
python -m unittest discover -s checker -v
```

## Nối solver của bạn với checker

Mỗi solver là một chương trình dòng lệnh, ngôn ngữ tùy chọn:

```
<lệnh solver> input.json output.json
```

Định dạng input/output nằm trong [`docs/CONTEXT.md`](docs/CONTEXT.md) và [`checker/README_checker.md`](checker/README_checker.md). Chấm một kết quả:

```powershell
python checker/checker.py dataset/official/train/set_000000.json output.json --strict
```

Để so sánh nhiều solver cho công bằng: cùng dataset, cùng checker, giới hạn 120 s mỗi test, solver có hạn chót nội bộ khoảng 90 s, và chỉ so sánh tổng số bộ n trên cùng một tập test. Gợi ý chạy thử: vài chục file `official` trải đều các cỡ, thêm toàn bộ `extra` để kiểm tra không crash và không xuất bố cục sai.

## Solver của nhánh này

Bản dùng để nộp là `solver/block_solver_ml.py`: một model nhỏ chọn 2 cấu hình chạy thử 12 s, rồi `block_solver` (C++17, đa luồng) chạy mặc định 90 s, và bố cục nhiều bộ nhất được giữ lại. Tổng cộng khoảng 104 s mỗi test.

Cần Python 3 (không cần cài thêm thư viện) và phải biên dịch ngay trên máy sẽ chạy, vì Makefile dùng `-march=native`:

```
make -C solver
python3 solver/block_solver_ml.py input.json output.json
python3 tools/run_case.py dataset/official/train/set_000002.json --solver "python3 solver/block_solver_ml.py" --svg
```

Lệnh cuối chạy một test, chấm bằng checker và lưu vào `out/runs/`. Thêm `--effort 0.1` để chạy thử khoảng 10 s.

Trên 60 file giữ riêng, bản này được 1198 bộ, bản không model được 1195 bộ và nhanh hơn 14 s. Hai cấu hình cố định cũng được 1198 bộ, nên mức tăng đến từ lượt chạy thêm, không phải từ cách chọn của model. Báo cáo: [`experiments/P004/BAO_CAO.md`](experiments/P004/BAO_CAO.md).

### Chạy không có model

Dùng thẳng `block_solver`, khoảng 100 s mỗi test, không cần Python:

```
./solver/block_solver input.json output.json
```

Báo cáo: [`experiments/P003/BAO_CAO.md`](experiments/P003/BAO_CAO.md).

### Các mốc

| Mốc | Solver | Tổng số bộ trên 40 file `dev` | Xem ở |
|---|---|---|---|
| P002 | `periodic_solver`, bản cũ, 1 luồng | 819 | tag `P002-ban-cu` |
| P003 | `block_solver`, bản cải tiến, đa luồng | 832 | nhánh này |
| P004 | `block_solver_ml.py`, thêm model chọn cấu hình | chưa đo trên tập này | nhánh này |

Code bản cũ không còn ở nhánh này. Xem lại bằng `git show P002-ban-cu:solver/main.cpp`, hoặc lấy cả bản ra thư mục riêng: `git worktree add ../ban-cu P002-ban-cu`, rồi `make -C ../ban-cu/solver periodic_solver`.

## Quy ước

- In tọa độ ≥ 9 chữ số thập phân và chừa khe ~1,001 mm.
- Solver chạy offline; không nhận diện test theo tên file/hash để trả bố cục dựng sẵn.
- Khai báo mọi thư viện, công cụ, đoạn mã mượn và AI đã dùng (thể lệ yêu cầu trung thực).

## Cách đưa một đợt thí nghiệm lên repo

**Không merge nhánh thí nghiệm vào `main`.** `main` luôn giữ sạch như hiện tại để người khác bắt đầu lại từ đầu.

1. Tách nhánh từ `main`: `git checkout -b experiment/<ten-doi-hoac-nguoi>-<huong-di>`.
2. Thêm vào nhánh đó chỉ những thứ cần để người khác chạy lại và hiểu: mã solver, script chạy thử/so sánh, dữ liệu phụ nếu có, các file kết quả đo tốt nhất, một README nói cách chạy, và **một tài liệu tổng hợp quá trình nghiên cứu** (PDF hoặc Markdown: hướng đi, số đo, điểm yếu).
3. Không đưa lên: file cấu hình hay ghi chú riêng của công cụ AI, thư mục kết quả chạy (`out/`), cache, ảnh tạm, tài liệu nội bộ.
4. Commit thường xuyên với thông điệp rõ (làm gì, số đo trước và sau), rồi `git push -u origin <ten-nhanh>`.
5. Nếu mở PR thì để so sánh/review, **không bấm merge vào `main`**.

Ví dụ một nhánh đã làm theo cách này: `research/e001-e006-target-blf` (solver Python tham lam kiểu Bottom-Left Fill, kèm báo cáo PDF).
