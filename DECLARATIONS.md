# Khai báo công cụ, thư viện và AI

Thể lệ yêu cầu khai báo trung thực. Agent ghi vào đây **mỗi** công cụ/thư viện cài thêm và mỗi đoạn mã nguồn mở hay mã có sẵn được dùng. Người dùng điền phần AI theo mẫu BTC.

## Công cụ / thư viện đã cài thêm
| Ngày | Tên + phiên bản | Nguồn (pip/winget/…) | Dùng để làm gì | Có nằm trong solver chạy cuối không |
|---|---|---|---|---|
| 2026-12-14 | (có sẵn trên máy: Python 3.11.9, numpy 2.4.6, shapely 2.2.0, g++ 16.2 MSYS2, Node 24) | — | môi trường | — |
| 2026-12-14 | matplotlib 3.11.2 | pip | vẽ bố cục ra PNG để xem (`tools/plot_layout.py`), chỉ dùng khi phát triển | Không |
| 2026-12-15 | Rust 1.100.1 (rustc, cargo), toolchain `stable-x86_64-pc-windows-gnu` | `rustup-init.exe` tải từ static.rust-lang.org (SHA-256 `38027d51d69a5d05493627a0634dbea52d6cd793c8f072d2373d3f4163eec7db`, khớp giá trị công bố) | biên dịch solver (`solver/`); linker là `gcc` MSYS2 ucrt64 có sẵn | Có (chỉ biên dịch ra file chạy; rustup không nằm trong solver nộp) |
| 2026-12-15 | crate `serde_json` 1.0.x (MIT/Apache-2.0) | cargo (crates.io) | đọc input JSON trong solver | Có |
| 2026-12-15 | crate `cpu-time` 1.0.0 (MIT/Apache-2.0) | cargo (crates.io) | đo thời gian CPU để in dòng `STATS` | Có |
| 2026-12-15 | pypdf | pip (đã có từ trước) | trích văn bản PDF báo cáo cũ khi chuẩn bị phiên 2 | Không |

## Mã nguồn mở / mã có sẵn được dùng lại
| 2026-12-16 | sparrow 0.3.0 (MIT, github.com/JeroenGar/sparrow) và jagua-rs 2.0.0 (MPL-2.0, crates.io) | tải về `out/ext/` (git-ignored), build bằng cargo | **chỉ công cụ đo ngoại tuyến** để ước lượng trần mật độ (chẩn đoán trong `experiments.md`) | Không: không nằm trong solver nộp, không chép mã nào vào `solver/` |
| 2026-12-17 | `block_solver` (C++17) của **Nguyễn Gia Bình, thành viên nhóm**, nhánh `experiment/periodic-block-compression` commit `b9c0bdd` (`block_solver.cpp`, `main.cpp`, `engine.hpp`, `sparrow.hpp`, `geom.hpp`, `json.hpp`) | chép vào `solver_cpp/` (phiên 5) | so sánh và kết hợp với solver Rust của ta (thí nghiệm S5_*); vá ghi file an toàn cho Windows (`solver_cpp/atomic_write.hpp`, Claude viết) | Có thể (nếu S5 giữ hướng kết hợp). Mã của thành viên nhóm, không phải mã bên ngoài. `sparrow.hpp`/`engine.hpp` là mã tự viết theo mô tả thuật toán trong bài báo sparrow (Gardeyn và cs.), không có header giấy phép hay chuỗi bản quyền (đã grep); viết bằng C++, còn sparrow/jagua-rs là Rust, nên không phải bản chép (chưa đối chiếu từng dòng). Theo báo cáo P003 của anh, mã viết với sự hỗ trợ của Claude Code. |
| 2026-12-18 | `block_solver` **v2** (C++17) của **Nguyễn Gia Bình, thành viên nhóm**, nhánh `experiment/periodic-block-compression-v2` commit `72eb573` (`block_solver.cpp`, `seed_solver.hpp`, `engine.hpp`, `sparrow.hpp`, `geom.hpp`, `json.hpp`, `Makefile`) | thay nội dung `solver_cpp/` (phiên 6, baseline mới) | solver chính của phiên 6; giữ vá ghi file nguyên tử `atomic_write.hpp` (Claude viết) | Có (ứng viên bản nộp). Mã của thành viên nhóm; cùng ghi chú về sparrow như dòng trên. Các sửa đổi phiên 6 (Claude viết) ghi trong `solver_cpp/README.md` và `experiments.md`. |

Ghi chú 2026-12-15 (phiên 2, bước 0): đã **đọc** mã nguồn jagua-rs (MPL-2.0) và README sparrow (MIT) trên GitHub để đánh giá; **không** tải, không dùng, không chép mã nào. Kernel hình học trong `solver/src/geom.rs` do Claude viết (khoảng cách đoạn-đoạn, điểm trong đa giác bằng đếm giao: thuật toán giáo khoa).

## AI đã dùng
Claude (Claude Code): xây hạ tầng đánh giá (`bench.py`, tập test, nhật ký), baseline và các thí nghiệm theo `CLAUDE.md`; phiên 2: bộ đo v2, tầng test, ca test cho tile (`dataset/tools/gen_tile_cases.py`), khung solver Rust, tài liệu giao thức. Phiên 3: giai đoạn 2 tách chồng lấn `solver/src/sep.rs` do Claude viết theo mô tả thuật toán trong bài báo sparrow (separation, poles, GLS); không tải, không dùng, không chép mã sparrow hay jagua-rs. Người dùng điền chi tiết theo mẫu BTC.
