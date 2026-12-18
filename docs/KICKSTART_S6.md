# Prompt khởi động phiên 6 (S6): nhận solver v2 của anh Bình làm baseline, làm cho bền, rồi tìm cải tiến

Trả lời bằng **tiếng Việt**. Nhánh `research/s6` (tách từ `research/s5`), không merge vào `main`, không push trừ khi người dùng bảo. Đọc theo thứ tự: `CLAUDE.md` (phần phiên 5 vẫn đúng về luật, **phiên 6 ghi đè hướng và mã thí nghiệm `S6_Exxx`**), `docs/PROTOCOL.md`, `experiments.md` (khối tóm tắt, "Không nên thử lại"), `research/session5_findings.md`, `research/session4_findings.md`, `research/s6_v2_analysis.md` (phân tích của phiên chuẩn bị, chưa commit), rồi tài liệu này.

## 1. Bối cảnh: đã biết gì (chuẩn bị 18/12/2026)

- Anh Bình đẩy bản v2 lên `origin/experiment/periodic-block-compression-v2` (commit `72eb573`). Đã có worktree `D:\HIU_v2` (detached, đừng sửa). Báo cáo của anh: `D:\HIU_v2\experiments\P003\BAO_CAO.md`.
- **v2 cùng thuật toán với bản S5_E004:** `engine.hpp`, `sparrow.hpp`, `geom.hpp` giống hệt `solver_cpp/`. Khác biệt đáng kể: v2 dùng `std::rename` (n = 0 trên Windows) và thêm `seed_solver.hpp`. Bản đã vá ghi file nguyên tử (`atomic_write.hpp`) nằm ở `out/v2src/` (git-ignored); exe `out/block_solver_v2.exe` (g++ ucrt64, `-static`, lệnh biên dịch trong `solver_cpp/README.md`).
- **Số đo S6_E001 / S6_E001b** (dev, effort 1.0, 4 luồng, `--jobs 1`, giờ thật 100,1 s mỗi test, 80/80 hợp lệ, khe nhỏ nhất 1,0005 mm). File: `experiments/S6_E001/result_dev.json`, `experiments/S6_E001b/result_dev.json` (chưa commit):

| | Tổng n (40 file) | Điểm TB n/n_ub | So S4_E008 4 luồng (0,8102) |
|---|---|---|---|
| seed 1 | 827 | 0,8189 | +0,0092, CI [+0,0004, +0,0202], 12/22/6, script: HOÀN TÁC |
| seed 2 | 831 | 0,8224 | +0,0128, CI [+0,0043, +0,0233], 12/25/3, script: GIỮ |

  **Nhiễu đo được:** 32/40 file giống hệt giữa hai seed, 6 file +1, 2 file −1; độ lệch chuẩn mỗi seed ≈ 0,31 bộ/file, tổng 40 file lệch ~4 bộ. Cải tiến dưới ~6 bộ/40 file chưa phân biệt được từ một lượt. Baseline S4_E008 mới có **một seed**.
- Tổng hợp từ tài liệu P003 (đo ở 50 s trên macOS, chưa kiểm ở e1.0 trên máy này): phần lớn bộ đến từ pha khối; lần cải thiện cuối thường ở 20–40% thời gian; pha tách n+1 chiếm ~60% thời gian nhưng hiếm khi thêm bộ; 4 luồng gần như không hơn 1 luồng (218 so với 216).
- Rủi ro bền vững đã nêu: `std::rename` Windows; `-march=native` + nhánh AVX2 có thể crash trên CPU khác; số luồng theo `hardware_concurrency`, không tính hạn mức container; không có người gác cứng hạn giờ (P003 đo lớn nhất 103,2 s, script bench báo "nguy cơ vượt 120 s" vì dùng đủ 100 s); luôn chạy đủ 100 s nên thua khi hòa nếu BTC xét thời gian; `hard` mới đo ở effort 0,1 và `extra` chưa đo ở giờ thật.
- Phiên 5 đã đóng: kết hợp tile_solver + block_solver (S5_E001–E003, 0/3) và block_solver một mình (S5_E004). Xem `experiments.md` trước khi đề xuất ý mới.

## 2. Mục tiêu và luật phiên

**Nhận v2 làm baseline mới, làm cho nó bền trên máy chấm lạ, rồi tìm cải tiến điểm và độ ổn định.** Giữ nguyên quy trình phiên 4/5: một thay đổi mỗi thí nghiệm, ghi giả thuyết **và một lý do nó có thể sai**, dự đoán số, điều kiện hủy; sàng lọc 40 file (`out/s4/screen.py`, ≥ 3 seed) trước, chỉ lên dev e1.0 khi có tín hiệu (≥ ~6–10 bộ/40 file); verdict lấy từ `bench.py`; `--no-figure`; mỗi bảng có dòng giờ chạy. Vì nhiễu lớn, **mọi so sánh dev e1.0 phải có ít nhất 2 seed cho cả hai bên**; đừng kết luận từ một seed. Baseline so sánh của phiên 6 là v2 đã vá (đo lại 2 seed cùng điều kiện khi cần), không phải S4_E008.

Không sửa `checker/`, `dataset/official/`. Val/hard e1.0 và holdout chỉ chạy ở mốc cuối (xem mục 4).

## 3. Các bước

**Bước 0: nhận baseline v2 (không tính vào số thí nghiệm có verdict).**
- Đưa mã v2 vào `solver_cpp/` (cập nhật từ commit `72eb573`, giữ `atomic_write.hpp`, ghi README: nguồn, tác giả Nguyễn Gia Bình, khác biệt). Thêm `seed_solver.hpp` nếu v2 cần. Cập nhật `DECLARATIONS.md`. Cây git sạch khi chạy bench; commit `S6_E001` (2 seed đã đo) làm mốc.
- Kiểm hợp lệ giờ thật: `hard` và `extra` ở effort 0,1 (rẻ); ghi rõ rằng effort 1.0 để dành mốc cuối.

**Bước 1: vận hành (mục A, không được đổi điểm; mốc nhận: điểm trong nhiễu và 80/80 hợp lệ).** Ghi file nguyên tử (đã có); luồng gác hạn giờ cứng (`_Exit` sau hạn, luôn còn file hợp lệ trên đĩa); giới hạn số luồng (đọc hạn mức nếu có, tối đa tham số `--threads`); chọn AVX2 lúc chạy hoặc build không `-march=native` rồi đo mất bao nhiêu; ghi `t_best` (thời điểm lần cải thiện cuối) và n theo thời gian vào STATS. Việc `t_best` là đầu vào cho bước 2.

**Bước 2: cải tiến rẻ (mục B).** Lấy phân bố `t_best` ở e1.0 trên 40 file dev để biết pha n+1 có thật sự hiếm khi thêm bộ. Rồi, mỗi thứ một thí nghiệm: dừng sớm có điều kiện (mốc: không mất bộ nào, giảm giờ thật; có giá trị khi hòa); `--set frac=0.6` (không cần sửa mã); ưu tiên khối có `m` chia hết `goal`. Dùng proxy `--effort 0.25` với ≥ 3 seed, nhưng **kiểm tương quan proxy với e1.0 trước khi tin**.

**Bước 3: một hướng lớn (mục C), chỉ sau bước 2.** Chọn một: cấu trúc riêng cho test có `n_ub` ≤ 16 (1 bộ ở đó đáng 0,06–0,14 điểm; mức hơn của v2 tập trung ở các bài này); chọn khối theo n thực sau khi lát (không theo mật độ); bổ sung khối mới khi bị kẹt. Tránh mọi thứ trong "Không nên thử lại". Theo ghi nhớ của nhóm: sau 3 HOÀN TÁC liên tiếp thì đổi hướng lớn, không tinh chỉnh tham số, không dừng sớm.

**Điều kiện dừng:** 5 lần HOÀN TÁC liên tiếp thuộc ≥ 2 hướng, hoặc hết ý có bằng chứng. Cải thiện chưa phân biệt được khỏi nhiễu thì nói rõ là chưa phân biệt được.

## 4. Mốc cuối phiên (**chờ người dùng xác nhận mới chạy**)

Theo PROTOCOL mục 6, cho bản tốt nhất: val + hard effort 1.0 một lần, holdout một lần (`--confirm-holdout`, suất holdout còn nguyên), đo giờ thật `--jobs 1`. Hỏi người dùng trước khi chạy bất kỳ phần nào của mốc này. Sau đó cập nhật `experiments.md` (khối tóm tắt, "Kết luận phiên"), tạo `research/session6_findings.md`, báo ngắn gọn. Không viết báo cáo PDF.

## 5. Lệnh hay dùng

```powershell
$env:PATH = "C:\msys64\ucrt64\bin;" + $env:PATH
g++ -std=c++17 -O3 -DNDEBUG -march=native -fopenmp-simd -pthread -static solver_cpp/block_solver.cpp -o out/block_solver_v2.exe
python bench.py --solver out/block_solver_v2.exe --tier smoke --no-figure --no-save
python bench.py --solver "out/block_solver_v2.exe --threads 4" --tier dev --effort 1.0 --seed 1 --jobs 1 --exp S6_E00x --no-figure --title "tên ngắn"
python tools/exp_summary.py
```

Đừng chạy việc nặng khác trong lúc bench đo giờ thật (máy 8 luồng; mỗi lượt dev e1.0 ~70 phút). Giờ thật ≫ CPU nghĩa là máy ngủ: chạy lại.
