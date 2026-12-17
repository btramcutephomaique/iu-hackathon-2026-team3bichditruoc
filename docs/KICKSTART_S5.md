# Prompt khởi động phiên 5 (S5): kết hợp solver của anh Nguyễn Gia Bình với solver của ta

Trả lời bằng **tiếng Việt**. Nhánh `research/s5`, không merge vào `main`, không push trừ khi người dùng bảo. Đọc `CLAUDE.md`, rồi `docs/PROTOCOL.md`, `experiments.md` (khối tóm tắt), `research/session4_findings.md`, rồi tài liệu này.

## 1. Bối cảnh: đã đo được gì (phiên chuẩn bị 17/12/2026)

Anh Nguyễn Gia Bình có nhánh `origin/experiment/periodic-block-compression` (một commit `b9c0bdd`, C++17, `solver/block_solver.cpp`, `engine.hpp`, `sparrow.hpp`, `main.cpp`). Đã lấy về worktree **`D:/Hackathon IU 2026 binh`** (detached; không sửa nhánh gốc). Báo cáo của anh: `D:/Hackathon IU 2026 binh/experiments/P003/BAO_CAO.md`.

**Thuật toán của anh (đọc từ code, chưa đo từng thành phần):** (1) bước legacy `main.cpp` ngắn (effort `leg`=0,04) cho lời giải đầu; (2) tối ưu một **khối lặp tuần hoàn theo x** gồm m = 1..4 bộ, ép trực tiếp chu kỳ P bằng tách chồng lấn, có tùy chọn khởi tạo bằng cặp mảnh xoay 180°; (3) lát khối lên tấm; (4) vòng n+1: khởi tạo từ khối hoặc từ lời giải n hoặc từ lời giải gần khả thi (`near`/`elite`), tách chồng lấn kiểu sparrow (`sparrow.hpp`, GLS), có chế độ "mảnh nhỏ nhét sau". Đa luồng mặc định = `hardware_concurrency`, **dừng theo đồng hồ thật** (`deadline_s * min(1, effort)`), **không tất định**.
Các điều kiện khiến nó **bỏ khối tuần hoàn** (nên ở đó nó ≈ chỉ còn legacy): `n_ub < 3`, chu kỳ nhỏ nhất ≥ L/2, `m*per_set > 160` (giới hạn cỡ khối); và **bỏ hẳn bước n+1** khi `best*per_set > 2500`.

**Đối chứng 10 file** (`out/h2h/r20.jsonl`, git-ignored; script `out/h2h/h2h.py`, danh sách `out/h2h/files20.json`): seed 1, hạn 100 s, chấm `checker.py --strict`:

| | S4_E008 (2 luồng) | block_solver 8 luồng | block_solver 2 luồng |
|---|---|---|---|
| Tổng số bộ (10 file) | 218 | 223 | 223 |

Hơn ở 5 file (000000, 000136, 000158, 000250, 000253; mỗi file +1), bằng ở 5 file, không file nào kém; kiểm định dấu 5–0 cho p ≈ 0,06 (chưa chắc). **2 luồng = 8 luồng ở cả 10 file** (lợi thế đến từ thuật toán, không từ nhiều nhân). Giờ thật của anh luôn 100,0–100,3 s (không chạm 120 s); bản ta đôi khi dừng sớm (79,6 s ở 000096). Mọi bố cục hợp lệ. Mới 1 seed, 10 file dev; **chưa đo `hard`/`val`/`extra` ở effort 1.0 cho solver của anh** (anh chỉ chạy `hard` ở effort 0,1: 81/81 hợp lệ).

**Lỗi tìm được:** `std::rename` ghi đè file đích không chạy trên Windows → bản gốc ra **n = 0** trên Windows (file đích đã tồn tại sẵn). Đã vá cục bộ trong worktree (`block_solver.cpp`, `main.cpp`, 8 dòng `#ifdef _WIN32 std::remove(...)`; chỉ để đo, chưa đẩy). Biên dịch (g++ ucrt64, **liên kết tĩnh** để không phụ thuộc DLL):

```powershell
$env:PATH = "C:\msys64\ucrt64\bin;" + $env:PATH
cd "D:\Hackathon IU 2026 binh\solver"
g++ -std=c++17 -O3 -DNDEBUG -march=native -fopenmp-simd -pthread -static block_solver.cpp -o ..\out\block_solver.exe
```

Chạy: `block_solver.exe in.json out.json [--effort F] [--seed N] [--deadline-s S] [--threads T] [--set khoá=giá_trị]` (các công tắc `rot, block, pair, brick, small, mmax, frac, leg, elite, pat, thr, log` ở đầu `block_solver.cpp`). Bản ta: `solver/target/release/tile_solver.exe` (mặc định 2 luồng, `THREADS` hoặc `--threads`).

## 2. Việc cần làm: phát triển ý tưởng ngay (bỏ qua giai đoạn khảo sát dài)

Mục tiêu: **vượt cả hai bản (S4_E008 và block_solver) và đều trên mọi nhóm test**, không chỉ ở tập dev. Thay đổi một thứ mỗi thí nghiệm; ghi giả thuyết **và một lý do nó có thể sai** (PROTOCOL mục 7). Hướng mới trên nền mới: tối đa 3 thí nghiệm trước khi cần một GIỮ (PROTOCOL 5b).

**Bước 0 (bắt buộc, không tính thí nghiệm):** (a) vá ghi file cho chạy được trên cả Windows và POSIX theo cách an toàn (ghi `.tmp`, xóa/ghi đè đích, không để lại file hỏng); (b) khai báo mã của anh Bình và nguồn gốc `sparrow.hpp` (kiểm tra giấy phép) vào `DECLARATIONS.md`, ghi rõ là mã của thành viên nhóm; (c) quyết định thư mục chứa mã của anh (đề xuất: copy vào `solver_cpp/` trên nhánh `research/s5` với ghi chú commit gốc `b9c0bdd` và tác giả; hỏi người dùng nếu chưa rõ), cây git phải sạch khi chạy bench.

**Ý tưởng, theo thứ tự rủi ro tăng dần** (mỗi cái là một thí nghiệm `S5_Exxx`):

1. **S5_E001, chạy song song hai pipeline, lấy bố cục tốt hơn** (wrapper): mỗi bên `--threads 2`, cùng hạn 100 s, chọn bố cục hợp lệ có n lớn hơn (chấm lại bằng checker trước khi chọn; luôn ghi sẵn file hợp lệ). Giả thuyết: ≥ max của hai bên trên từng test, nhất là ở các nhóm anh Bình bỏ khối tuần hoàn. Có thể sai: cần ≥ 4 nhân thật; hai bên tranh bộ nhớ đệm làm cả hai yếu đi so với chạy riêng; máy chấm có thể ít nhân. **Đo cả hai ca 4 luồng và 2 luồng tổng.** Đây là mốc để các ý sau phải vượt.
2. **S5_E002, bố cục của ta làm điểm xuất phát tách n+1 của anh:** thêm tùy chọn `--init layout.json` (hoặc đọc file đầu ra của ta) cho `attempt()`/`elite` trong `block_solver`. Giả thuyết: hai bên rơi vào hai vùng khác nhau nên n+1 khả thi hơn. Có thể sai: bố cục tile của ta đã gần chặt, tách n+1 từ đó có thể kẹt cùng chỗ với n+1 của anh.
3. **S5_E003, so bộ tách chồng lấn:** từ cùng một tập bố cục đầu (ít nhất 20 bố cục n, lấy từ cả hai solver), đo **tỉ lệ ra được n+1 trong cùng thời gian/lượng việc** của `sparrow.hpp` (anh) và `solver/src/sep.rs` (ta). Giả thuyết: một bên thắng rõ ở một nhóm. Có thể sai: hai bên khác hàm phạt/di chuyển nên so từ bố cục chung vẫn lệch theo cách khởi tạo.
4. (Chỉ sau 1 đến 3) port khối tuần hoàn sang Rust để có ngân sách theo lượng việc và tất định theo seed (sàng lọc 40 file nhanh); hoặc ngược lại thêm bộ đếm lượng việc vào `block_solver`. **Không** làm trước khi có số đo ở 1 đến 3.
5. (Tùy chọn, ưu tiên thấp) dừng sớm khi chắc chắn không còn n+1 để thắng ở các ca hòa số bộ (luật: hòa thì chạy nhanh hơn thắng). Chất lượng đứng trước tốc độ: không được làm mất bộ.

## 3. Đo và verdict (giữ PROTOCOL; bổ sung vì solver anh Bình không tất định)

- `bench.py` hỗ trợ solver tùy ý qua `--solver`; solver của anh nhận `--effort` (nhân với hạn 100 s) và `--seed`, **nhưng kết quả phụ thuộc đồng hồ thật và tải máy**: chạy **`--jobs 1`**, không chạy song song bất cứ thứ gì khác, mỗi bảng có dòng giờ chạy (giờ thật TB · lớn nhất / CPU TB · lớn nhất; số luồng). Giờ thật ≫ CPU nghĩa là máy ngủ → chạy lại. Báo cho người dùng trước khi chạy > 30 phút liên tục (máy có thể phải di chuyển).
- Sàng lọc nhanh: 40 file (`out/s4/screen.py` nếu còn), effort thấp, ≥ 3 seed; dev e0.1 lấy verdict; lên `val` chỉ khi tăng rõ (≥ ~10 bộ/40 file hoặc ≥ +0,01 dev). val/hard/giờ thật/holdout effort 1.0 chỉ một lần cuối phiên, `--effort 1.0` và kiểm dòng `effort` ở đầu log. Holdout: một lần, `--confirm-holdout`, không dùng để chọn ý tưởng.
- **Tiêu chí bền vững (bổ sung, báo cáo mọi thí nghiệm):** ngoài điểm trung bình, chia test theo nhóm (cỡ `n_ub`, số mảnh lõm, tỉ lệ mảnh lớn nhất/bộ, có hình tròn, số mảnh) và báo **nhóm tệ nhất**. Một thay đổi chỉ coi là cải thiện bền nếu không nhóm nào giảm rõ. Cải thiện trong mức nhiễu hai seed thì nói rõ là "chưa phân biệt được". Phân biệt "đo được" với "suy luận".
- Mọi lời giải qua `checker/` (đóng băng, **không sửa**), khe ≥ 1 mm, giờ thật < 120 s (mục tiêu ≤ 100 s). Không sửa `dataset/official/`, không chạy lại `tools/make_manifests.py`.
- Quy tắc từ trí nhớ người dùng: dùng `--no-figure`; chỉ vẽ hình cho thí nghiệm GIỮ; thử kỹ chỉ ở cuối phiên; sau 3 HOÀN TÁC liên tiếp thì thử một hướng lớn mới, không chỉnh tham số vụn.

## 4. Điều chưa biết (hỏi người dùng/ban tổ chức khi cần, đừng đoán)

Máy chấm: hệ điều hành, số nhân, có chạy song song nhiều bài không. `-march=native` buộc biên dịch trên máy chấm (hoặc bỏ cờ này, đo mất bao nhiêu). Ban tổ chức có cho nộp mã C++ cùng Rust không.

## 5. Khi kết thúc

Cập nhật `experiments.md` (khối tóm tắt, "Kết luận phiên"), tạo `research/session5_findings.md`, báo người dùng ngắn gọn. Không viết báo cáo PDF.
