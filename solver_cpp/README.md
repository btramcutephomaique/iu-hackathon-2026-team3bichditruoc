# solver_cpp: block_solver của anh Nguyễn Gia Bình (thành viên nhóm)

Chép nguyên văn từ nhánh `origin/experiment/periodic-block-compression`, commit `b9c0bdd`
(tác giả Nguyễn Gia Bình, 17/12/2026; theo báo cáo P003 của anh, viết với sự hỗ trợ của Claude Code).
`sparrow.hpp`/`engine.hpp` là mã tự viết "kiểu sparrow" (theo mô tả thuật toán trong bài báo sparrow),
không có header giấy phép và không thấy header giấy phép hay chuỗi bản quyền nào (đã grep; chưa đối chiếu từng dòng với repo sparrow (Rust) nhưng ngôn ngữ và cấu trúc khác hẳn).

Thay đổi so với `b9c0bdd` (phiên 5):
- Bước 0: `atomic_write.hpp` + 2 chỗ gọi (`block_solver.cpp`, `main.cpp`) thay `std::rename`
  (trên Windows rename không ghi đè file đích đã có, nên bản gốc ra n = 0).

Biên dịch (MSYS2 ucrt64, liên kết tĩnh):

    $env:PATH = "C:\msys64\ucrt64\bin;" + $env:PATH
    g++ -std=c++17 -O3 -DNDEBUG -march=native -fopenmp-simd -pthread -static solver_cpp/block_solver.cpp -o out/block_solver.exe
