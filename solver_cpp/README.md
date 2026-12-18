# solver_cpp: block_solver v2 của anh Nguyễn Gia Bình (thành viên nhóm), baseline phiên 6

Nguồn: nhánh `origin/experiment/periodic-block-compression-v2`, commit `72eb573`
(tác giả Nguyễn Gia Bình, 18/12/2026; theo báo cáo P003 của anh, viết với sự hỗ trợ của Claude Code).
Phiên 5 dùng bản `b9c0bdd` (nhánh `experiment/periodic-block-compression`); v2 **cùng thuật toán**:
`engine.hpp`, `sparrow.hpp`, `geom.hpp`, `json.hpp` giống hệt, `main.cpp` cũ được tách thành `seed_solver.hpp`
(bỏ `main()`), `block_solver.cpp` chỉ đổi include. Bản chạy độc lập cũ (`periodic_solver`) nằm ở tag `P002-ban-cu`
trên nhánh của anh.

`sparrow.hpp`/`engine.hpp` là mã tự viết "kiểu sparrow" (theo mô tả thuật toán trong bài báo sparrow),
không có header giấy phép và không thấy chuỗi bản quyền nào (đã grep; ngôn ngữ và cấu trúc khác hẳn repo sparrow Rust).

Thay đổi của nhóm nghiên cứu so với `72eb573`:
- Phiên 5/6 Bước 0: `atomic_write.hpp` (Claude viết) + 2 chỗ gọi (`block_solver.cpp`, `seed_solver.hpp`) thay
  `std::rename` (trên Windows rename không ghi đè file đích đã có, nên bản gốc ra n = 0 trên mọi test).
- `Makefile` thêm `atomic_write.hpp` vào phụ thuộc. Đổi xuống dòng CRLF → LF.

Kiểm: exe biên dịch từ thư mục này có phần mã máy giống hệt `out/block_solver_v2.exe` dùng để đo S6_E001/S6_E001b
(so `objdump -d`; chỉ khác 5 byte dấu thời gian PE).

Biên dịch (MSYS2 ucrt64, liên kết tĩnh):

    $env:PATH = "C:\msys64\ucrt64\bin;" + $env:PATH
    g++ -std=c++17 -O3 -DNDEBUG -march=native -fopenmp-simd -pthread -static solver_cpp/block_solver.cpp -o out/block_solver_s6.exe
