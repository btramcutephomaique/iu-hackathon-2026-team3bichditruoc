# Checker – IT Hackathon 2026

Bản checker **tự dựng** của team, mô phỏng checker chính thức của BTC (không có mã gốc của BTC). Chỉ dùng thư viện chuẩn của Python 3. Sau khi chốt thì **đóng băng**: ai muốn sửa phải báo cả nhóm. Trước khi nộp, luôn thử lại bằng checker chính thức ở https://it-hackathon-2026.vercel.app/.

Nội dung:
1. [Mô tả chung về checker](#1-mô-tả-chung-về-checker)
2. [Hướng dẫn sử dụng trên máy](#2-hướng-dẫn-sử-dụng-trên-máy)

---

## 1. Mô tả chung về checker

### 1.1 Checker làm gì

Nhận **file bài toán** (`input.json`) và **bố cục mà solver đưa ra** (`output.json`), kiểm tra mọi luật của đề bằng hình học vector chính xác (không dùng ảnh), rồi báo: hợp lệ hay không, số bộ hoàn chỉnh `n`, vải thừa `WA`, tỉ lệ sử dụng và danh sách lỗi.

### 1.2 Định dạng

**Input** (giống 1000 file của BTC):

```json
{"L": 6000, "W": 1500, "pieces": [
  {"id": "R1", "quantity": 2, "vertices": [[0,0],[60,0],[60,80],[0,80]]},
  {"id": "C1", "quantity": 1, "radius": 50}]}
```

- `vertices`: đa giác đơn, ngược chiều kim đồng hồ, 3–256 đỉnh, tọa độ riêng của mảnh (mm). `radius`: hình tròn, số nguyên ≥ 1.
- Mỗi bộ ≤ 30 loại, ≤ 40 mảnh.

**Output**:

```json
{"placements": [
  {"set_id": 1, "piece_id": "R1", "vertices": [[0,0],[60,0],[60,80],[0,80]]},
  {"set_id": 1, "piece_id": "C1", "center": [260, 50]}
]}
```

- `set_id`: số nguyên. `piece_id`: id loại mảnh trong input.
- Đa giác: nộp **vị trí cuối cùng của mọi đỉnh**, cùng số lượng và thứ tự với input. Hình tròn: chỉ nộp `center`.
- Hệ tọa độ: gốc (0,0) ở góc dưới-trái, x theo chiều dài L, y theo chiều rộng W.
- Danh sách `placements` rỗng là hợp lệ (n = 0).

### 1.3 Các bước kiểm tra (theo đúng thứ tự trong code)

| # | Kiểm tra | Luật |
|---|---|---|
| 0 | Input hợp lệ (`validate_problem`) | Sai format input → thoát mã 2 và in lý do. |
| 1 | Đọc file, kiểm tra định dạng output | Sai kiểu dữ liệu → lỗi `bad_*`. |
| 2 | **Bản sao cứng** | Mảnh nộp phải là mảnh gốc **xoay + dời**, không lật gương, không đổi kích thước. Checker tìm phép xoay+dời khớp nhất (trung bình đỉnh + phép quay số phức) và yêu cầu mọi đỉnh lệch ≤ ε = 1e-6 mm. Các bước sau chạy trên **bản khớp**. |
| 3 | Nằm trong vải | Toàn mảnh trong [0, L] × [0, W] (sai số ε). Chạm mép được. |
| 4 | **Khe cắt** | Khoảng cách giữa **mọi cặp mảnh** (kể cả cùng bộ) ≥ 1 mm − ε. Không áp dụng giữa mảnh và mép vải. Giao/chạm/nằm lọt trong nhau → khoảng cách 0 → vi phạm. Mảnh nhỏ được nằm trong chỗ lõm của mảnh khác nếu vẫn cách ≥ 1 mm. |
| 5 | **Bộ đủ mảnh** | Mỗi bộ phải có đủ mọi loại mảnh với đúng `quantity`. |
| 6 | Tính điểm | Bộ nào có lỗi bị loại; `n` = số bộ còn lại. |

### 1.4 Cách tính kết quả

- `A_bộ` = tổng diện tích các mảnh trong một bộ (đa giác: công thức shoelace; tròn: πr²).
- `n` = số `set_id` khác nhau còn lại sau khi loại bộ vi phạm.
- `WA = L × W − n × A_bộ` (mm², **càng nhỏ càng tốt**; hai WA chênh < 0,01 mm² coi là bằng nhau).
- `utilization = n × A_bộ / (L × W)` (0..1).
- Khi hai mảnh của **hai bộ khác nhau** vi phạm khe, **cả hai bộ** đều bị loại (cách hiểu thận trọng).

### 1.5 Chế độ `--strict`

Đề có câu "chỉ một vi phạm khe là lời giải bị tính n = 0" nên cách hiểu xấu nhất là: có **bất kỳ** lỗi nào thì `n = 0`. `--strict` mô phỏng đúng kịch bản đó. Nên chạy cả hai chế độ.

### 1.6 Mã lỗi

| `code` | Nghĩa |
|---|---|
| `not_rigid_copy` | Đỉnh nộp không phải bản xoay + dời của mảnh gốc (bị lật gương, đổi kích thước, thiếu hoặc sai thứ tự đỉnh). |
| `outside_fabric` | Mảnh nhô ra ngoài tấm vải. |
| `gap_violation` | Hai mảnh cách nhau dưới 1 mm (gồm cả chạm, đè, nằm lọt trong nhau). |
| `incomplete_set` | Bộ thiếu hoặc thừa mảnh so với `quantity`. |
| `unknown_piece` | `piece_id` không có trong input. |
| `bad_set_id`, `bad_entry`, `bad_vertices`, `bad_center`, `bad_file` | Sai định dạng file output. |

### 1.7 Biên an toàn (`min_gap`)

Luật cho phép khe ≥ 1 mm với sai số 1e-6. `extra.min_gap` là khoảng cách nhỏ nhất giữa hai mảnh gần nhau. Nếu nó chỉ là 1.0000000 hoặc 0.9999995 thì đang đứng sát ngưỡng. Khuyến nghị: solver nhắm khe ≈ **1.001 mm** và in tọa độ ≥ **9 chữ số thập phân**. Nếu không có cặp mảnh nào cách nhau dưới 50 mm thì `min_gap` là `null` (khe chắc chắn đủ).

### 1.8 Checker không làm gì

- **Không đo thời gian chạy** (giới hạn 2 phút/bộ test là việc của script chạy solver).
- Không đọc SVG/ảnh, chỉ đọc JSON.
- Không biết luật đặc biệt nào của BTC ngoài những gì đề công bố.

---

## 2. Hướng dẫn sử dụng trên máy

### 2.1 Yêu cầu

- Python 3 (khuyến nghị 3.9+). **Không cần cài thêm thư viện.**
- Tuỳ chọn: `pip install shapely` để bật thêm một test đối chiếu khoảng cách (không có thì test này tự bỏ qua).

### 2.2 Lấy repo

```powershell
git clone <link-repo>
cd <thu-muc-repo>
```

### 2.3 Chạy checker

```powershell
python checker/checker.py <input.json> <output.json>
python checker/checker.py <input.json> <output.json> --strict
python checker/checker.py <input.json> <output.json> --json
python checker/checker.py <input.json> <output.json> --max-errors 50
```

| Tùy chọn | Ý nghĩa |
|---|---|
| (không có) | Bộ nào có lỗi thì bị loại, n = số bộ còn lại. |
| `--strict` | Có **bất kỳ** lỗi nào thì n = 0 (kịch bản xấu nhất). |
| `--json` | Chỉ in kết quả dạng JSON, để script khác đọc. |
| `--max-errors N` | In tối đa N lỗi trên màn hình (mặc định 20). |

Mã thoát: `0` = hợp lệ, `1` = có lỗi, `2` = không đọc được file hoặc input sai format.

### 2.4 Thử nhanh bằng file mẫu

```powershell
python checker/checker.py checker/examples/example_input.json checker/examples/example_output_ok.json
python checker/checker.py checker/examples/example_input.json checker/examples/example_output_bad.json
```

Cái đầu hợp lệ (n = 2), cái sau có hai hình tròn đè nhau. Kết quả mẫu:

```
Result      : VALID
Sets (n)    : 2
Waste (WA)  : 8965092.0367 mm^2
Utilization : 0.3879 %
Smallest gap: 30.000000000 mm
```

### 2.5 Dùng trong code Python (solver / scoreboard)

```python
import json, sys
sys.path.insert(0, "checker")
import checker

problem = json.load(open("dataset/official/train/set_000000.json"))
submission = json.load(open("out/set_000000.json"))
result = checker.check_solution(problem, submission)          # strict=True để chấm kiểu xấu nhất
print(result["n"], result["WA"], result["valid"], result["errors"][:3])
```

`check_solution` trả về dict gồm `valid`, `n`, `WA`, `utilization`, `errors`, `extra.min_gap`.

### 2.6 Chạy bộ test tự kiểm

```powershell
python -m unittest discover -s checker -v
```

Hiện có 45 test (ví dụ trong đề, bản sao cứng, nằm trong vải, khe cắt, mảnh lõm, hình tròn, bộ đủ mảnh, `--strict`).

### 2.7 Audit dataset

```powershell
python -I checker/audit_dataset.py dataset/official --btc
python -I checker/audit_dataset.py dataset/extra
```

Script quét đệ quy mọi `*.json`, kiểm tra đúng format đề (key, L/W, id duy nhất, CCW, đa giác đơn, bbox sát gốc, ≤ 6 số thập phân…). `--btc` thêm khoảng số liệu của dataset BTC. Thoát mã 0 nếu sạch, 1 nếu có lỗi.

### 2.8 Các file

| File | Vai trò |
|---|---|
| `checker.py` | Checker. Có comment từng phần, đọc từ trên xuống theo đúng thứ tự kiểm tra. |
| `test_checker.py` | Bộ test tự kiểm. |
| `audit_dataset.py` | Audit thư mục input. |
| `examples/` | Input và hai output mẫu (một hợp lệ, một có lỗi). |
