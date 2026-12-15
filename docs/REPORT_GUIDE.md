# Hướng dẫn viết báo cáo cuối phiên

Báo cáo mẫu để bám khung: `docs/reference/BAO_CAO_SESSION1.pdf` (11 trang). Báo cáo mới viết cho **người đọc không chuyên về nesting** (ban giám khảo, thành viên mới của đội). Viết sau mốc cuối phiên, từ số liệu trong `experiments/*/result_*.json` và `experiments.md`; không gõ tay số liệu có sẵn trong file kết quả.

## 1. Nguyên tắc viết

- Mỗi thuật ngữ giải thích ở lần đầu xuất hiện (bộ, hộp bao, hiệu suất, n_ub, vector lát...).
- Thứ tự mỗi mục: **vì sao → làm gì → kết quả**.
- Số liệu luôn có đơn vị, nói rõ lấy từ tầng nào (`dev`, `val`, `hard`, `holdout`), effort nào, commit nào. Phân biệt rõ **đo được** với **suy luận** (ghi "suy luận" hoặc "chưa kiểm").
- Mỗi khái niệm đi kèm một hình. Câu chữ ngắn, dùng bullet hoặc mũi tên khi có thể.
- Nêu cả điểm yếu và phần chưa đo. Không viết một cải thiện nằm trong mức nhiễu như một thắng lợi.
- Giải thích "hiệu suất" bằng một câu cố định: hiệu suất của một test = số bộ xếp được n chia cho cận trên n_ub = ⌊L·W / diện tích bộ⌋ (100 % là xếp hoàn hảo không chừa vải, điều không thể đạt).

## 2. Khung báo cáo (theo báo cáo phiên 1)

1. **Tổng quan**: kết quả chính trong 3–4 dòng, bảng kết quả theo tầng (`dev`/`val`/`hard`/`holdout`: điểm TB n/n_ub, tổng n, hợp lệ, thời gian lớn nhất), cách đọc bảng, phần chưa đo.
2. **Bài toán, nói ngắn** (kèm hình 1).
3. **Cách solver hoạt động**: các bước theo đúng thứ tự chương trình chạy, mỗi bước một hình (hình 3, 4).
4. **Ví dụ trước và sau** trên cùng một test (hình 2, 10).
5. **Giải thích code**: bảng khối mã (tên khối, dòng, làm gì, cần hiểu điều gì), để người mới đọc được `solver/src/`.
6. **Điểm yếu và hướng cải thiện**: bảng họ hướng (ý tưởng, bằng chứng, rủi ro, độ tự tin) kèm hình 7, 9.
7. **Các thí nghiệm E001…Exxx**: bảng (mã, đổi gì, điểm TB trước → sau, verdict) kèm hình 5, 6.
8. **Thời gian và độ tin cậy**: hình 8, 11, nêu cách đo (effort, seed, mốc) và nhiễu đo được.
9. **Phụ lục**: lệnh chạy lại, bảng file, công cụ và thư viện đã dùng (khớp `DECLARATIONS.md`).

## 3. Danh sách hình bắt buộc

| # | Hình | Nội dung | Nguồn sinh |
|---|---|---|---|
| 1 | Bài toán | tấm 6000×1500 và một bộ mảnh, tô màu theo loại, trên một test điển hình | `tools/plot_layout.py` (thêm chế độ vẽ bộ mẫu) |
| 2 | Kết quả solver | bố cục cuối trên một test điển hình và một test khó, tô màu theo bộ | `render()` trong `tools/plot_layout.py` |
| 3 | Ý tưởng tile | ba khung: khối → vector lát → xử lý rìa | vẽ từ một test thật, ba bước |
| 4 | Khối đan nhau | phóng to một cặp mảnh/khối kề nhau, ghi khe đo được (≥ 1 mm) | `render()` cắt vùng + chú thích |
| 5 | Tiến trình | điểm TB n/n_ub theo từng E, màu khác nhau cho GIỮ và HOÀN TÁC | từ `experiments/*/result_dev.json` |
| 6 | So với baseline | scatter ghép cặp (mỗi chấm một test, trục x = mốc, y = mới) và histogram độ lệch | từ `delta_by_test` trong `result_*.json` |
| 7 | Điểm mạnh/yếu | hiệu suất theo đặc trưng test (n_ub, số mảnh, độ lõm, tỉ lệ mảnh lớn nhất) | `features()` trong `tools/benchlib.py` |
| 8 | Thời gian | n đạt được theo lượng việc/effort (đường cong anytime) và thời gian từng test | `work`, `cpu_s` trong `result_*.json` |
| 9 | Điểm yếu | test tệ nhất, tô vùng vải thừa | `render()` + vùng trống |
| 10 | Trước và sau | B0 và solver mới trên cùng một test, đặt cạnh nhau | `render()` hai lần |
| 11 | Hợp lệ | bảng tỉ lệ hợp lệ theo checker và phân bố khe nhỏ nhất (`min_gap`) | `min_gap` trong `result_*.json` |

Mỗi thí nghiệm đã có một hình layout riêng do `bench.py --exp Exxx` sinh ra (`experiments/Exxx/layout_<test>.png`); hình 5 dùng lại các hình đó làm thumbnail được.

`tools/make_report.py` (sinh các hình 5–8, 11 và bảng từ `result_*.json`) **chưa viết**: đây là việc cho agent ở mốc đầu tiên khi đã có vài thí nghiệm, dựng PDF bằng công cụ tùy chọn (khai báo trong `DECLARATIONS.md`). Hình layout (2, 9, 10) dùng `tools/plot_layout.py`.

## 4. Cách giải thích (các câu nên có)

- **Hiệu suất** như mục 1.
- **Vì sao chia tầng test**: `dev` quyết định, `val` xác nhận, `hard` thử độ bền, `holdout` chạy một lần cuối để biết ta có học vẹt `dev` không.
- **Vì sao không dùng "tổng n"**: mỗi test dao động ±1 bộ khi đổi chi tiết nhỏ, test có n lớn át test nhỏ; điểm n/n_ub so ghép cặp kèm khoảng tin cậy cho thấy cải thiện có thật hay chỉ là may.
- **Vì sao đo bằng lượng việc**: ví dụ "làm bài 90 phút" (người nhanh làm nhiều câu hơn) và "làm đúng 50 câu" (ai cũng như nhau). Nghiên cứu dùng cách thứ hai để chạy song song mà số liệu không nhiễu; bản nộp có đồng hồ thật và hạn cứng.
- **Rủi ro đã biết**: quyết định ở effort thấp có thể không đúng ở effort đầy đủ; vì vậy mốc giữa/cuối phiên chạy lại ở effort 1.0 và đo giờ thật.
- Báo cáo nêu trung thực: test nào tụt, test nào bị cắt giờ (`deadline_hit`), test nào chưa đo.
