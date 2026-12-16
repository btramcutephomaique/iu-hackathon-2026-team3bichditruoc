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

Ghi chú 2026-12-15 (phiên 2, bước 0): đã **đọc** mã nguồn jagua-rs (MPL-2.0) và README sparrow (MIT) trên GitHub để đánh giá; **không** tải, không dùng, không chép mã nào. Kernel hình học trong `solver/src/geom.rs` do Claude viết (khoảng cách đoạn-đoạn, điểm trong đa giác bằng đếm giao: thuật toán giáo khoa).

## AI đã dùng
Claude (Claude Code): xây hạ tầng đánh giá (`bench.py`, tập test, nhật ký), baseline và các thí nghiệm theo `CLAUDE.md`; phiên 2: bộ đo v2, tầng test, ca test cho tile (`dataset/tools/gen_tile_cases.py`), khung solver Rust, tài liệu giao thức. Phiên 3: giai đoạn 2 tách chồng lấn `solver/src/sep.rs` do Claude viết theo mô tả thuật toán trong bài báo sparrow (separation, poles, GLS); không tải, không dùng, không chép mã sparrow hay jagua-rs. Người dùng điền chi tiết theo mẫu BTC.
