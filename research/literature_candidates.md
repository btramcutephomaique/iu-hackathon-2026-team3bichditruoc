# Khảo sát tài liệu: hướng vượt solver lai hiện tại (17/12/2026)

Phạm vi: chỉ đọc và tổng hợp. Bổ sung cho `research/nesting_sota_2026.md` (đã có bảng nguồn 2.1–2.4, 5.x; không lặp lại ở đây).
Nhãn: **[NGUỒN]** = đọc từ trang gốc; **[TÓM TẮT]** = qua bản tóm tắt do mô hình trích (chưa kiểm chứng số); **[SUY LUẬN]** = của tôi.

## 0. Kết luận thẳng

1. **Không tìm thấy bài nào báo cáo vượt sparrow trên bài toán "tấm cố định, tối đa số bộ nguyên".** Học máy/RL: bài 2606.10611 chỉ ngang/nhỉnh sparrow ở 4 mảnh, thua rõ ở 8 mảnh [mục 2.4 file cũ]; không dùng được cho 400+ mảnh. Không có công bố công nghiệp (Gerber, Lectra…) tìm thấy qua công cụ tìm kiếm này (không có nghĩa là không tồn tại).
2. **Hướng 5 (tăng tốc va chạm) bị chính số đo của đội bác bỏ:** ngân sách ×10 chỉ +0,7 %. Một CDE nhanh gấp 2–3 lần không thể cho hơn thế. Không đáng làm.
3. **Hướng 4 (lát tuần hoàn tối ưu cho đa giác lõm) cũng ít hứa hẹn:** đội đã đo "khớp tấm và lưới gần tối ưu". Thuật toán chính xác (Milenkovic 2002) chỉ cho lưới tối ưu của MỘT khối; không vượt được "1 khối lặp".
4. Khoảng trống còn lại là **cấu trúc vòng lặp tìm kiếm** của sparrow mà solver hiện tại có thể chưa bê sang (xem ứng viên A, B). Đây là suy luận, không có nguồn nào đo trên bài toán của đội.
5. Trần lý thuyết: kỷ lục sparrow TROUSERS 92,62 %, trung bình 20 phút 91,73 % [TÓM TẮT]. Dù có mật độ 90 %, điểm bị chặn bởi số nguyên: ở n_ub nhỏ, mỗi bộ thừa/thiếu là 8–12 %. Kỳ vọng thực tế của mọi ứng viên dưới đây: **+0,5 đến +1,5 % điểm TB** [SUY LUẬN], chủ yếu ở các test mà mật độ hiện tại sát ngưỡng n+1.

## 1. Bảng nguồn mới (ngoài file cũ)

| Nguồn | Năm | Link | Phương pháp | Kết quả | Mã / giấy phép |
|---|---|---|---|---|---|
| Gardeyn, Vanden Berghe, Wauters, *sparrow* v3 | 2025–02/2026 | https://arxiv.org/abs/2509.13329 | Exploration (shrink 0,1 %/lần, pool nghiệm không khả thi, nhiễu bằng đổi 2 mảnh lớn) + compression (shrink 0,05 %→0,001 %), GLS, poles | 20 phút, 100 lần: TROUSERS 91,73, SHIRTS 89,66, SWIM 78,26; kỷ lục 92,62/90,92/79,83 [TÓM TẮT] | MIT (file cũ) |
| *jagua-rs* | 2025 | https://arxiv.org/abs/2508.08341 | Engine va chạm | không có số liệu trong snippet | MPL-2.0 (file cũ) |
| Fekete, Keldenich, Krupke, Schirra, *Maximum Polygon Packing: CG:SHOP 2024* | 2024 | https://arxiv.org/abs/2403.16203 | Tổng quan cuộc thi knapsack đa giác, CHỈ tịnh tiến, container lồi | mô tả 4 đội đầu | n/a |
| Shadoks (hạng 1 CG:SHOP 2024) | 2024 | https://arxiv.org/abs/2403.20123 | ILP độc lập-tối-đa trên tịnh tiến ngẫu nhiên + greedy "đẩy" + LS fill/dig | ~0,92–0,98 so với tốt nhất cuộc thi [NGUỒN, qua agent đọc] | github.com/gfonsecabr/shadoks-CGSHOP2024; giấy phép chưa kiểm |
| MergeDJD | 2026 | https://arxiv.org/abs/2603.00484 | Gộp cặp mảnh bù nhau trước khi xếp (điểm = đỉnh + chồng biên + lấp chữ nhật) + DJD | thắng DJD 1083/1089, F (JP1) 0,775 vs 0,651 [NGUỒN]; bin packing, không phải may mặc | github.com/hfu622/2DIBPP-MergeDJD (Java); giấy phép chưa kiểm |
| Milenkovic, *Densest translational lattice packing of non-convex polygons*, Comput. Geom. 22(1–3):205–222 | 2002 | https://portal.mardi4nfdi.de/wiki/Publication:1602949 | Lưới tịnh tiến tối ưu cho đa giác lõm | chưa đọc nội dung | chưa kiểm chứng |
| Kuperberg & Kuperberg 1990; Mount 1991; Kallus & Kusner 2015 | — | https://arxiv.org/abs/1509.02241 | Double-lattice cho lồi; tối ưu cục bộ | lý thuyết | n/a |
| Geometry-Aware RL for 2D Irregular Nesting | 06/2026 | https://arxiv.org/abs/2606.10611 | RL + Polygons Transformer | ngang sparrow ở 4 mảnh | chưa kiểm |
| Elkeran, guided cuckoo search + pairwise clustering, EJOR 231 | 2013 | (file cũ) | Ghép cặp + NFP | chưa đọc gốc | — |

Lưu ý độ tin cậy: bản fetch HTML sparrow chỉ cho văn bản nguyên văn tới mục 7; các con số bảng kết quả, tham số GLS, mục hạn chế là **[TÓM TẮT]**, cần mở bài kiểm lại trước khi trích vào báo cáo.

## 2. Ứng viên

### A. Nén dần n+1 bộ (đổi mục tiêu sang chiều dài, kiểu sparrow exploration/compression)

- **(a) Cơ chế.** Thay vì "chèn bộ n+1 vào tấm đã đầy rồi tách", dựng n+1 bộ trong dải cao 1500 và dài L₀ = 6000·(1+δ) (δ ≈ 3–6 %, khả thi nhờ nới), rồi co dải theo bước 0,1 % mỗi lần thành công, mỗi bước chạy separation; khi bước thất bại thì khôi phục nghiệm khả thi cuối và giảm bước (sparrow compression: 0,05 % → 0,001 %). Mục tiêu liên tục (mm còn thiếu) thay cho cờ nhị phân "còn chồng".
- **(b) Vì sao có thể thắng.** Đội đo được phần trống rải đều thành khe ≥ 50 mm; muốn thêm một bộ phải gom ~một bộ diện tích trống về một chỗ. Co dải chính là lực gom trống về một đầu. Chèn n+1 đột ngột không có lực này. Sparrow ở 20 phút hơn bản 2 phút 2–4 % cho thấy trần cao hơn và cách tìm kiếm quan trọng hơn lượng việc (khớp với việc ×10 ngân sách chỉ +0,7 % của đội: thêm việc trong CÙNG cấu trúc không giúp). [SUY LUẬN]
- **(c) Lý do thất bại.** Giai đoạn 2 hiện tại có thể đã làm tương đương (bạn chưa nêu rõ chi tiết ở đây; cần đối chiếu `solver/src/sep.rs`). Ngoài ra ba phương pháp khác nhau cùng dừng ở một n có thể nghĩa là n đó gần trần thật ở 2 phút, chứ không phải thiếu gradient. Khi n+1 cần +8–12 % mật độ thì co dải 3–6 % không bao giờ khả thi.
- **(d) Lợi ích.** Không có số liệu nguồn cho bài toán này. Ước lượng [SUY LUẬN]: 0 đến +1 % TB, tập trung ở test có mật độ gần ngưỡng n+1.
- **(e) Cài đặt.** Dễ–vừa: sep.rs đã có; thêm vòng co dải và khôi phục. Chạy được 2 phút/4 nhân.
- **(f) Thí nghiệm rẻ nhất.** Trên 40 file sàng lọc, e0.1: với test mà tile+tách hiện thất bại ở n+1, chạy A với L₀ = 1,04·6000 khởi từ nghiệm n+1 của tile giãn ra. Đếm số test đạt L ≤ 6000. Dự đoán trước: ≥ 3/40 test được thêm một bộ, nếu < 1 thì hủy.

### B. Pool nghiệm không khả thi + nhiễu "đổi hai mảnh lớn" (quản lý quần thể của sparrow)

- **(a) Cơ chế.** Khi separation kẹt, đưa cực tiểu cục bộ vào pool, lần sau xuất phát từ nghiệm gần khả thi nhất trong pool, nhiễu bằng hoán đổi hai mảnh lớn, dừng theo "strikes" [TÓM TẮT].
- **(b)** Đội đã thử "khởi động lại theo seed" và thất bại, nhưng khởi động lại độc lập khác pool có chọn lọc + nhiễu có cấu trúc. Hoán đổi mảnh lớn thay đổi cấu trúc tô-pô của bố cục, còn các chuyển động đã thử (cửa sổ, xoay) thì cục bộ. [SUY LUẬN]
- **(c) Thất bại:** cùng họ với "restart/seed" đã bỏ; nếu hố hút là một bồn lớn thì nhiễu 2 mảnh quay lại đúng bồn cũ.
- **(d)** Không có số liệu cô lập đóng góp của pool trong bài (chưa thấy ablation trong phần đọc được). Ước lượng [SUY LUẬN]: 0–0,5 %.
- **(e)** Dễ. **(f)** Gắn vào giai đoạn 2 hiện có, đo trên 4 test nhỏ đã dùng trước (tile vs tách).

### C. Gộp cặp tự động theo điểm (MergeDJD) làm "ứng viên khối" cho giai đoạn 1

- **(a)** Thử mọi cặp mảnh × góc xoay × căn đỉnh–đỉnh, nhận cặp nếu không chồng và điểm ≥ ngưỡng; dùng cặp mới làm khối lát.
- **(b)** Mật độ cặp 180° 0,776 → 3 cặp 0,793, tức khối nhỏ đã cho thêm ít; nhưng đội đo rằng mật độ giai đoạn 1 cao hơn bị các giai đoạn sau "hấp thụ". Lý do hợp lý duy nhất là C thay đổi *loại* khối (ghép mảnh bù nhau khác loại), không chỉ mật độ.
- **(c) Thất bại:** chính số "hấp thụ" đó; và khối nhiều bộ cũng đã thất bại. Bài MergeDJD là bin packing cắt, không phải rập may.
- **(d)** Số của bài không áp dụng được. Ước lượng [SUY LUẬN]: ~0.
- **(e)/(f)** Dễ–vừa; rẻ nhất là chạy trên 40 file chỉ để xem có test nào mật độ khối tăng ≥ 2 điểm không. **Khuyến nghị: xếp hạng thấp.**

### D. Lưới tịnh tiến tối ưu chính xác (Milenkovic 2002)

- **(a)** Tính lưới (hai vectơ) dày nhất cho một đa giác lõm. **(b)** Chỉ có nếu lưới hiện tại (tìm tự chế) còn xa tối ưu; đội đo là gần tối ưu. **(c)** Gần như chắc không thêm. **(d)** ~0 [SUY LUẬN]. **(e)** Khó (hình học chính xác, và khối của đội là nhiều mảnh lõm với khe 1 mm). **(f)** Không nên làm; chỉ so lưới hiện tại với một quét lưới mịn gấp 10 trên 5 test (không cần bài báo).

### E. Greedy "đẩy" + LS "dig/fill" của Shadoks

- **(a)** Đẩy mảnh theo hướng cố định tới khi chạm; "dig": chọn điểm v, đẩy mảnh ra xa v, xếp lại quanh v. **(b)** Giống gỡ một cửa sổ rồi xếp lại, đã thử và chồng lấn gấp 2–4 lần. **(c)** Bài chỉ tịnh tiến, không xoay. **(d)** ~0. **Không nên thử.**

## 3. Xếp hạng

| Hạng | Ứng viên | Lợi ích kỳ vọng [SUY LUẬN] | Chi phí | Ghi chú |
|---|---|---|---|---|
| 1 | A: nén dần n+1 theo chiều dài | 0–1 % | 1–2 ngày | Thử trước; đối chiếu sep.rs xem đã làm tương đương chưa |
| 2 | B: pool + nhiễu đổi 2 mảnh lớn | 0–0,5 % | 0,5 ngày | Chỉ khi A không tiến |
| 3 | C | ≈ 0 | 1 ngày | Chỉ nếu muốn thêm loại khối mới |
| — | D, E, RL, tăng tốc CDE | ≈ 0 | — | Không đáng, lý do ở trên |

**Nếu cả A và B đều HOÀN TÁC:** kết luận trung thực là giới hạn của họ phương pháp ở 2 phút/4 nhân đã chạm; phần còn lại (+2–4 % ở 20 phút) cần nhiều thời gian hơn mà đề không cho. Cũng nên kiểm tra khả năng trần thật thấp hơn nghĩ: với n_ub nhỏ, mật độ cần để thêm 1 bộ có thể > 90 %, tức bất khả cho mọi solver.

## 4. Chưa kiểm chứng / không tìm được

- Số liệu sparrow ở 2 phút (bài chỉ vẽ biểu đồ co giãn theo thời gian, không có bảng trong phần đọc được).
- Ablation của pool/GLS; tốc độ mẫu (khoảng 2,4 triệu mẫu/s trên SWIM) [TÓM TẮT].
- Cách dùng đa luồng của sparrow (README chỉ nêu tính năng `simd`, `target-cpu=native`; bản chạy dùng 16 nhân cho 13×8 lần chạy độc lập, mỗi lần dùng 3 worker nội bộ [TÓM TẮT]).
- Giấy phép repo Shadoks, MergeDJD; nội dung bài Milenkovic.
- Công bố công nghiệp về marker making cho tấm cố định / tối đa số bộ: không tìm thấy.
