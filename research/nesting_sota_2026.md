# Nghiên cứu các phương pháp 2D irregular nesting (xếp rập) – cập nhật đến 12/2026

Ngày nghiên cứu: 14/12/2026. Ngôn ngữ: tiếng Việt, giải thích thuật ngữ khi xuất hiện lần đầu.

**Quy ước độ chắc chắn** (dùng xuyên suốt):
- **[ĐÃ ĐỌC GỐC]** = tôi đã mở và đọc trang gốc (arXiv/GitHub) trong phiên này. Nội dung vẫn là *tuyên bố của tác giả* nếu là kết quả thực nghiệm.
- **[TUYÊN BỐ]** = chỉ đọc abstract/snippet, hoặc là tuyên bố của bài báo, chưa ai độc lập kiểm chứng.
- **[SUY LUẬN]** = suy luận/đề xuất của tôi, KHÔNG có nguồn trực tiếp. Phải tự thử nghiệm.
- **[KHÔNG XÁC MINH ĐƯỢC]** = không tìm thấy nguồn.

Lưu ý: chưa có trường hợp nào tôi *tự chạy lại* kết quả của bài báo. Không có thông tin nào về đội/dự án được gửi ra ngoài, chỉ dùng từ khóa kỹ thuật khi tìm kiếm.

---

## 0. Thuật ngữ nhanh

- **Nesting / marker making**: xếp các mảnh hình đa giác bất kỳ (rập) lên vải sao cho không chồng nhau.
- **Irregular**: mảnh có hình dạng bất kỳ (không phải chữ nhật). **Concave (lõm)**: đa giác có "hõm vào", ví dụ chữ L.
- **Strip packing (SPP)**: tấm vải rộng cố định, dài tùy ý; mục tiêu là *rút ngắn chiều dài* dùng. Đây là bài toán mà phần lớn nghiên cứu giải.
- **Knapsack (cái túi)**: tấm cố định; chọn tập mảnh xếp vào được để *tối đa giá trị*. Bài của đội gần với dạng này, nhưng "giá trị" = số *bộ hoàn chỉnh*.
- **Bin packing**: nhiều tấm cố định, dùng ít tấm nhất.
- **NFP (no-fit polygon)**: một đa giác đặc biệt mô tả "mọi vị trí mà mảnh B không được đặt để khỏi đè lên mảnh A". Chính xác nhưng tính rất nặng khi cho xoay tự do (mỗi góc xoay cần một NFP).
- **Overlap minimization (cực tiểu hóa chồng lấn)**: cho phép các mảnh tạm thời chồng nhau, rồi dịch chuyển để giảm mức chồng cho tới 0. Khác với "đặt từng mảnh sao cho không đè".
- **Guided local search (GLS)**: tìm kiếm cục bộ có "trí nhớ phạt": cặp mảnh nào cứ chồng mãi thì bị tăng trọng số phạt, ép thuật toán thoát khỏi chỗ kẹt.
- **Collision detection engine (CDE)**: module trả lời nhanh "đặt mảnh này ở đây có va chạm không?".
- **Anytime algorithm**: chạy lúc nào dừng cũng có đáp án hợp lệ tốt nhất hiện có; càng chạy lâu càng tốt.
- **Density (mật độ)**: diện tích mảnh / diện tích vải dùng (%).
- **ESICUP**: nhóm nghiên cứu châu Âu giữ bộ dữ liệu chuẩn (swim, shirts, trousers, albano, dagli, ...) để so sánh thuật toán.

---

## 1. Tóm tắt điều hành

1. **State-of-the-art hiện nay cho strip packing là `sparrow`** (Gardeyn, Vanden Berghe, Wauters; arXiv 2509.13329, v1 9/2025, v4 10/2026). Rust, giấy phép MIT, chạy trên engine va chạm `jagua-rs`. Tác giả báo cáo vượt các phương pháp trước trên hầu hết bộ ESICUP, có chỗ hơn rất nhiều (SWIM: 78,26% so với 74,66% của đối thủ tốt nhất trong bảng của họ). [ĐÃ ĐỌC GỐC; số liệu là tuyên bố của tác giả, chạy 20 phút x 100 lần]. Một bài 2026 của nhóm khác (ITOR) cũng gọi sparrow là "leading method" cho SPP [TUYÊN BỐ, chỉ đọc snippet].
2. **Không tìm thấy** bài báo hay code mã nguồn mở nào giải đúng bài "tấm cố định, tối đa số bộ hoàn chỉnh". Gần nhất: knapsack (RKO 2026, GeoNest 2026 cho container tròn), xếp "bộ" giày trên da (MDPI 2025), và chính bài sparrow nói tự nhận có thể mở rộng sang knapsack/bin packing nhưng chưa thử. `jagua-rs` ghi knapsack là "todo". [ĐÃ ĐỌC GỐC]
3. **Điểm yếu đã được tác giả sparrow thừa nhận**: với tập mảnh đồng nhất/lặp lại (đúng trường hợp "n bộ giống nhau"), sparrow không có cơ chế lặp lại một cụm compact, nên chưa khai thác được tính đều đặn; tác giả "tin chắc có thể đạt kết quả vượt trội hơn nhiều" (instance GARDEYN4, 5, 7). [ĐÃ ĐỌC GỐC, §12]. Đây là cơ hội trực tiếp cho đội: tiling/cluster.
4. **Cách chuyển đổi hợp lý (SUY LUẬN, chưa có nguồn kiểm chứng):** với n cố định, tạo instance gồm n bản sao của bộ, dựng strip rộng 1500, chạy sparrow, kiểm tra chiều dài đạt ≤ 6000; tăng/giảm n (tìm kiếm nhị phân hoặc tăng dần). Tốt hơn: sửa sparrow để chạy "feasibility ở chiều dài cố định 6000" thay vì thu ngắn.
5. **Khe 1 mm, xoay tự do, mảnh lõm**: sparrow/jagua-rs hỗ trợ cả ba (xoay `continuous`, `min_item_separation`, đa giác lõm không lỗ). [ĐÃ ĐỌC GỐC README]. Mảnh không được có lỗ (holes) trong item.
6. Giới hạn thời gian 2 phút là rủi ro lớn: sparrow được chỉnh/đo ở 20 phút x 3 luồng. Bài báo chỉ nói là "gần chất lượng 20 phút khá nhanh", không đưa số cho 1-2 phút. [ĐÃ ĐỌC GỐC; số cụ thể KHÔNG XÁC MINH ĐƯỢC].
7. Các hướng "học máy" (RL, Transformer) 2026 **chưa** cạnh tranh được sparrow ở quy mô lớn; không nên chọn cho hackathon 5 ngày.

---

## 2. State-of-the-art 2024-2026

### 2.1 sparrow (arXiv 2509.13329) – ứng viên số 1

- **Nguồn**: https://arxiv.org/abs/2509.13329 (v1 5/9/2025, v2 7/11/2025, v3 11/2/2026, v4 6/10/2026; ghi là preprint cs.CG, không thấy tạp chí chính thức trên trang arXiv; một snippet cho rằng nhắm EJOR, KHÔNG XÁC MINH). Repo: https://github.com/JeroenGar/sparrow – MIT, Rust (>= 1.90), 488 sao, 629 commit, version 0.3.0 trong README. [ĐÃ ĐỌC GỐC]
- **Ý chính**: biến bài toán "rút ngắn strip" thành *chuỗi bài toán khả thi (feasibility)*: thu ngắn strip một chút, các mảnh bị chồng lấn tạm thời, rồi cố gắng "tách" (separate) các mảnh ra cho hết chồng. Nếu tách được thì lưu lời giải rồi thu ngắn tiếp.
- **Các bước**:
  1. Dựng nghiệm đầu bằng bottom-left-fill (đặt lần lượt từng mảnh vào góc dưới-trái còn trống).
  2. **Exploration (80% thời gian)**: mỗi lần tách thành công thì thu strip R_x = 0,1%. Nếu tách thất bại, nghiệm "gần khả thi" vào một hồ chứa; lần sau bốc từ hồ, hoán đổi 2 mảnh lớn để xáo trộn rồi thử lại.
  3. **Compression (20% thời gian)**: từ nghiệm tốt nhất, thu strip nhỏ dần (0,05% giảm tuyến tính xuống 0,001%) để vắt thêm.
  4. **Separation** (trái tim thuật toán): lặp, mỗi lượt di chuyển từng mảnh đang chồng (thứ tự ngẫu nhiên) tới vị trí mới làm giảm "mức phạt chồng". Vị trí mới tìm bằng *lấy mẫu*: một phần mẫu rải đều toàn strip, một phần quanh vị trí hiện tại, rồi tinh chỉnh các mẫu tốt nhất bằng *coordinate descent* (dịch từng trục, giảm bước dần). Có 3 worker song song thử các thứ tự khác nhau, giữ kết quả tốt nhất.
  5. **Hàm phạt chồng lấn**: không tính diện tích chồng chính xác (quá đắt). Mỗi mảnh xấp xỉ bằng tập "poles" (hình tròn nội tiếp lớn nhất); độ chồng ~ tổng độ xuyên sâu giữa các cặp tròn, có thêm thành phần suy giảm (epsilon = 1% đường kính) để mảnh chồng rất ít vẫn nhận tín hiệu. Phạt nhân thêm theo căn bậc hai diện tích bao lồi của mảnh (để mảnh lớn/lõm bị đẩy ra trước).
  6. **GLS**: mỗi cặp mảnh có trọng số (khởi tạo 1), cặp nào cứ chồng thì nhân (tối đa x2, tối thiểu x1,2), khi tách ra thì giảm (x0,95) về 1.
- **Tham số quan trọng (Table 1 của bài)**: eps ratio 1%; trọng số (2,0 / 1,2 / 0,95); N_WORKERS = 3; separation: exploration (K=3 lần thất bại, N=200 lượt không cải thiện), compression (5, 100); R_x = 0,1%; compression 0,05% -> 0,001%; tổng 20 phút (80/20). Tham số được chỉnh bằng tay + hyper-parameter optimization trên tập học thuật rồi cố định. [ĐÃ ĐỌC GỐC]
- **Độ phức tạp**: bài báo không đưa big-O. Thực nghiệm: ~2,4 triệu lần đánh giá mẫu/giây trên SWIM (instance phức tạp nhất) trên Ryzen 9 7950X. [ĐÃ ĐỌC GỐC]
- **Kết quả (mật độ kỳ vọng, trung bình 100 lần chạy x 20 phút, 3 luồng; bảng 2 của bài)**:

| Instance | sparrow | ROMA (Sato 2019) | GCS (Elkeran 2013) | FLD (Wang 2017) | ELS (Leung 2012) | PS (Fontan 2023) |
|---|---|---|---|---|---|---|
| SWIM | 78,26 | 74,29 | 74,49 | 74,66 | 74,10 | 71,44 |
| SHIRTS | 89,66 | 87,62 | 87,59 | 88,21 | 87,20 | 85,99 |
| TROUSERS | 91,73 | 90,48 | 89,02 | 89,17 | 88,29 | 89,30 |
| ALBANO | 89,47 | 87,55 | 87,47 | 88,01 | 87,38 | 84,95 |
| DAGLI | 89,26 | 87,50 | 87,06 | 87,14 | 86,27 | 84,17 |
| FU | 92,24 | 91,95 | 90,68 | 91,17 | 90,00 | 90,39 |
| MAO | 86,14 | 83,76 | 82,93 | 82,28 | 82,57 | 75,94 |
| MARQUES | 90,93 | 89,97 | 89,40 | 88,38 | 88,32 | 85,48 |

  Kỷ lục từng đạt (Table 3, so với kỷ lục cũ trong ngoặc): SWIM 79,83 (75,94), SHIRTS 90,92 (88,96), TROUSERS 92,62 (91,06), DAGLI 90,17 (89,51), MAO 86,87 (86,05), MARQUES 92,02 (91,02). Hòa nhưng không hơn: FU, JAKOBS2, SHAPES1. [ĐÃ ĐỌC GỐC; đây là số của tác giả. Số của đối thủ lấy từ bài của họ, không phải do tác giả sparrow chạy lại – tôi không xác minh được điều đó.]
  Ghi chú: phiên bản dữ liệu ESICUP thường cho phép xoay 0/180 hoặc 0/90/180/270 tùy instance; bài báo (phần tôi đọc) không nêu cấu hình xoay từng instance [KHÔNG XÁC MINH ĐƯỢC]. Vì vậy các con số này *không* trực tiếp là xoay tự do.
- **10 instance mới GARDEYN0-9**: 0-3 từ dữ liệu thời trang Lectra (Lallier 2022), 4-8 kim loại/đóng tàu, 9 in DTF. Mỗi cái có bản xoay 90° và bản xoay liên tục. Bài không đưa bảng kết quả cho chúng. [ĐÃ ĐỌC GỐC]
- **Tiện ích đã công bố trong issue tracker**: có người đang đánh giá sparrow cho rập may (Seamly2D) và đề xuất "mảnh dính mép gấp vải"; tác giả không định đưa vào lõi (issue #180); PR "lỗ cố định" (#168) bị đóng chưa merge (9/2026). Hàm ý: lõi sparrow *không* hỗ trợ vật cản cố định/mảnh khóa vị trí. [ĐÃ ĐỌC GỐC]
- **Độ trưởng thành**: cao so với lĩnh vực này (open source, có CLI, TUI, sparrow/studio chạy trong trình duyệt, có người dùng thực tế), nhưng vẫn là code nghiên cứu ("an academic nesting algorithm, not an end-user application" – lời tác giả trên issue #180).

### 2.2 jagua-rs (engine hình học)

- **Nguồn**: bài báo https://arxiv.org/abs/2508.08341 (v1 8/2025, v4 10/2025), tạp chí INFORMS Journal on Computing (DOI 10.1287/ijoc.2024.1025 – tôi thấy DOI trên arXiv nhưng không tự mở trang tạp chí, nên độ chắc về "đã xuất bản" ở mức TUYÊN BỐ). Repo https://github.com/JeroenGar/jagua-rs – **MPL-2.0**, Rust, 236 sao; crate trên crates.io. [ĐÃ ĐỌC GỐC]
- **Ý chính**: tách "hình học" khỏi "tối ưu". Engine trả lời "mảnh này đặt ở đây có va chạm không", hỗ trợ xoay liên tục, tịnh tiến, (tuỳ chọn) lật.
- **Kỹ thuật**: (a) quadtree phân cấp chứa các "hazard" (vật cản, mảnh khác, biên); (b) *surrogate* = poles (hình tròn nằm trọn trong mảnh) + piers (đoạn thẳng nằm trọn trong mảnh, bắt các chỗ dài hẹp) – nếu surrogate va chạm thì chắc chắn va chạm, tránh kiểm tra cạnh nặng; (c) đơn giản hóa đa giác có kiểm soát (mảnh được "phồng" lên, container "co" lại để an toàn; ví dụ 107 cạnh còn 13 cạnh ở sai số 1% diện tích); (d) nguyên tắc an toàn: thà báo nhầm va chạm còn hơn bỏ sót (cho phép false positive, không cho phép false negative). Dùng ray-casting và giao cạnh, hỗ trợ đa giác lõm nhưng **không hỗ trợ item có lỗ**.
- **Khe tối thiểu**: README liệt kê "minimum separation distance between an item and any hazard"; sparrow README: tham số `min_item_separation` trong file instance, mặc định 0. Bài báo jagua-rs (phần tôi đọc) không mô tả cơ chế offset cụ thể [KHÔNG XÁC MINH ĐƯỢC cơ chế nội bộ]. Nên kiểm tra lại bằng validator riêng.
- **Hiệu năng**: "hàng triệu truy vấn/giây" (tuyên bố; bài không đưa bảng số).
- **Biến thể**: strip packing (`spp`) và bin packing (`bpp`) có; **knapsack: "todo"**. [ĐÃ ĐỌC GỐC README]
- Phiên bản: README sparrow 0.3.0 dùng jagua-rs 1.0.0 (định dạng JSON mới: bắt buộc `orientation.rotation` ∈ {discrete, stepped, continuous}); docs.rs có bản 0.7.2 trong kết quả tìm kiếm – tức API đã đổi nhiều lần, cần khóa version. [ĐÃ ĐỌC GỐC]

### 2.3 Thế hệ trước (sparrow so sánh với)

Chỉ biết qua bảng của bài sparrow (không đọc bài gốc, nên độ chắc là TUYÊN BỐ gián tiếp): ROMA (Sato, Martins, Gomes, Tsuzuki 2019, EJOR 279(2):657-671, "raster penetration map" – lưới raster đo độ xuyên sâu); GCS (Elkeran 2013, guided cuckoo search + pairwise clustering, EJOR 231:757-769); FLD (Wang 2017); ELS (Leung 2012); PS (Fontan 2023, được sparrow gọi là có mã nguồn mở nhưng tôi không tìm được bài gốc để xác minh tên/giấy phép/repo). Bài sparrow nhận xét: trước sparrow *không có* thuật toán cạnh tranh học thuật nào có mã nguồn công khai. [ĐÃ ĐỌC GỐC, qua snippet kết quả tìm kiếm]

### 2.4 Các bài 2026 khác (đều chưa vượt sparrow trên SPP)

| Bài | Nội dung | Mức xác minh |
|---|---|---|
| **MergeDJD** – arXiv 2603.00484 (2/2026, v3 11/2026) | Bin packing (nhiều tấm cố định) đa giác. Tiền xử lý *gộp nhóm mảnh khớp nhau thành mảnh lớn đều hơn* rồi xếp bằng DJD cải tiến. Tuyên bố thắng DJD ở 1083/1089 instance, 515 kỷ lục mới. | [ĐÃ ĐỌC abstract]; số liệu là TUYÊN BỐ. Chủ yếu instance cắt (cutting), không phải rập may. Không tìm thấy repo. |
| **Random-Key Optimization (RKO) for 2D irregular packing with reusable area evaluation** – Optimization Online 7/2026, ITOR 10.1111/itor.70246 | Bài toán "diện tích liền mạch tái dùng lớn nhất" (MRCAP) trên 15 instance knapsack; hòa 11, hơn 4 so với thuật toán tốt nhất hiện có; bộ giải mã chọn quy tắc đặt từ 11 heuristic. Nói sparrow vẫn là SOTA cho SPP, nhưng RKO cho MCA cao hơn. | [TUYÊN BỐ, snippet]. Không biết có code. Ít liên quan trực tiếp. |
| **GeoNest** – arXiv 2609.38863 (9/2026) | Knapsack đa giác trong container *tròn* cố định; LNS dẫn bằng chính sách RL; +0,9% sử dụng so với một solver "state-of-the-art" không rõ tên. | [ĐÃ ĐỌC abstract]. Không link code. Không áp dụng trực tiếp (container tròn, cần huấn luyện). |
| **Geometry-Aware RL for 2D Irregular Nesting** – arXiv 2606.10611 (6/2026) | RL + Polygons Transformer. 4 mảnh: nhỉnh hơn sparrow; 8 mảnh: thua rõ. | [ĐÃ ĐỌC abstract]. Không phù hợp 8-40 mảnh. |
| **FittedGenes** – arXiv 2611.28022 (9/2026, VMV 2026) | GA cho rập may, cho phép *biến đổi hình rập* trong biên thiết kế. Code: github.com/fittedgenes/GarmentCode-Nesting. | [ĐÃ ĐỌC abstract]. Không so sánh với sparrow; không cho phép đổi hình rập trong bài của đội. |
| **DE-DCILS (PCB panelization)** – arXiv 2612.15566 (9/2026) | Panel hóa PCB (một biến thể packing); tuyên bố vượt "sparrow trong 21/22 ca" theo snippet tìm kiếm, nhưng trang tóm tắt tôi mở **không** nhắc sparrow. | MÂU THUẪN giữa hai nguồn -> KHÔNG tin con số này. Không có code. |
| **GFPack++** – arXiv 2406.07579 (2024) | Học trường gradient (diffusion) cho packing 2D. | Chỉ thấy tên trong kết quả tìm kiếm, chưa đọc. [KHÔNG XÁC MINH ĐƯỢC] |

Kết luận mục này: không có công trình nào đã được xác minh là vượt sparrow trên strip packing ESICUP; các hướng học máy còn ở quy mô nhỏ.

---

## 3. Từ strip packing sang "tấm cố định, tối đa số bộ hoàn chỉnh"

### 3.1 Những gì có nguồn

- Bài sparrow §13: các thành phần của nó (giải bài khả thi với chồng lấn tạm thời) có thể chuyển sang knapsack và bin packing; **chưa có thí nghiệm**. [ĐÃ ĐỌC GỐC]
- jagua-rs: knapsack "todo"; có PR cho hazard cố định (#103 jagua-rs; #168 sparrow đóng không merge). [ĐÃ ĐỌC GỐC]
- Bài giày da (Appl. Sci. 15(1):320, 1/2025, MDPI): coi *bộ* là đơn vị, mục tiêu "nhiều bộ nhất trên miếng da"; hai bước: (1) Jaya tìm vị trí tương đối của các mảnh trong một bộ, (2) NFP đặt nhiều bộ như khối lên da. Số liệu trung bình: Jaya+NFP 15 bộ/3,9 s; NFP thuần 16 bộ/13,7 s; chuyên gia thủ công 16,7 bộ/~225 s. [ĐÃ ĐỌC GỐC; là TUYÊN BỐ, chỉ 3 miếng da x 3 ca, miếng da rất nhỏ, quy mô khác xa rập quần.] Đây là tiền lệ tốt nhất cho tư duy "gói bộ thành khối rồi lặp".
- Kết quả tìm kiếm không thấy bài nào "tối đa số bộ hoàn chỉnh trên tấm cố định" cho may mặc. [KHÔNG XÁC MINH ĐƯỢC rằng nó không tồn tại; chỉ là tôi không tìm thấy.] Gợi ý từ khóa nên thử thêm: "kitting", "set-based nesting", "multi-set marker".

### 3.2 Đề xuất của tôi [SUY LUẬN – chưa có nguồn kiểm chứng, cần thử nghiệm]

Ký hiệu: tấm L=6000 x H=1500, một bộ có diện tích A_set, n = số bộ.

- **Cận trên nhanh**: n <= floor(0,92 x 6000 x 1500 / A_set) (mật độ 92% ~ kỷ lục TROUSERS 92,62% của sparrow; thực tế đừng kỳ vọng cao hơn ~88-90% ở 2 phút).
- **Cách A – bọc ngoài (wrapper) quanh strip solver**: tạo instance n bản sao, strip cao 1500, chạy solver; thành công nếu chiều dài tìm được <= 6000. Tìm n lớn nhất bằng: khởi tạo n0 từ ước lượng diện tích; nếu thành công, thử n0+1 bằng *khởi động ấm* (giữ nghiệm cũ, thêm một bộ ở vùng dư bên phải, để thuật toán separate sắp xếp lại). Nếu thất bại, lùi.
- **Cách B – feasibility trực tiếp ở độ dài cố định**: sửa sparrow bỏ phần thu strip, giữ container 6000x1500 cố định, chạy *separation* tới khi hết chồng; thành công thì n+1. Hợp với anytime: luôn giữ n tốt nhất đã khả thi. Cần sửa Rust (hoặc viết lại phần separation).
- **Ngân sách 2 phút**: cần dự trữ thời gian cho n cuối cùng; không nên lãng phí vào n quá cao. Chiến lược: nghiệm constructive nhanh cho n_low trong vài giây (đảm bảo có đáp án), rồi leo n.
- **Hậu xử lý (bắt buộc)**: viết một validator riêng (Shapely) kiểm tra từng cặp: không chồng và khoảng cách >= 1 mm, mọi mảnh nằm trong tấm. Không tin hoàn toàn vào engine (engine có đơn giản hóa polygon).

### 3.3 Pair clustering / tiling cho rập quần áo

- **Pair clustering (ghép cặp)**: ghép hai mảnh khớp nhau (ví dụ ống quần trái/phải, thân trước/sau) thành *một mảnh phức hợp* trước khi xếp, vì hai mảnh có thể khít nhau (cạnh cong của mảnh này lõm đúng chỗ lồi mảnh kia). Nguồn: Adamowicz (năm/đồng tác giả không xác minh) – ý tưởng "clustering rồi nesting" qua mô tả trong một survey, Elkeran (EJOR 2013) kết hợp "pairwise clustering" với cuckoo search. [TUYÊN BỐ, tôi chỉ thấy trích dẫn gián tiếp trong snippet; chưa đọc bài gốc.] Nhận xét từ survey: gộp >2 mảnh khó hơn vì thứ tự gộp ảnh hưởng kết quả.
- **MergeDJD (2026)** chính là một dạng clustering tự động cho bin packing (gộp các mảnh khớp liền nhau). [TUYÊN BỐ]
- **Tiling (lát gạch)** [SUY LUẬN, có tiền lệ từ bài giày da và nhận xét §12 của sparrow]: vì n bộ *giống hệt nhau*, tìm một "khối" gọn (1 bộ, hoặc 2 bộ xoay 180° đan nhau) rồi lặp theo vector tịnh tiến (lát chu kỳ) kèm tối ưu rìa. Số bộ ~ số khối x số mảnh/khối. Ưu: không gian tìm kiếm nhỏ hơn rất nhiều so với xếp 40n mảnh độc lập; thường vượt trội ở số lượng n lớn.
- **Cách tạo mảnh phức hợp với khe 1 mm** [SUY LUẬN]: (1) xếp 2 mảnh sát nhau với khe đúng 1 mm (dùng thuật toán tách của sparrow hoặc quét góc xoay + tịnh tiến để tối thiểu diện tích bao lồi của cặp); (2) tạo đa giác đơn *không lỗ* bằng hợp hai mảnh rồi "đóng" (closing) khe hẹp bằng buffer(+d).buffer(-d) – khe sẽ bị lấp nên cụm là một đa giác đơn có khe nằm bên trong; (3) bỏ cụm vào solver như một item. Chú ý: khi lấp khe, có thể tạo lỗ kín bên trong nếu cặp ôm nhau -> jagua-rs không chấp nhận item có lỗ, cần lấp lỗ (chỉ lấp phần nhỏ). Có thể tăng giá trị khi phần lấp rất ít.
- Cần đánh giá: chỉ giữ cặp nào cho "mật độ cặp" (diện tích 2 mảnh / diện tích bao lồi cặp) cao hơn hẳn mật độ chung.

---

## 4. Xoay tự do, khe 1 mm, mảnh lõm, lồng mảnh nhỏ

| Vấn đề | Cách xử lý đã có nguồn | Ghi chú / đề xuất [SUY LUẬN] |
|---|---|---|
| Xoay tự do | jagua-rs/sparrow dùng kiểm tra va chạm trực tiếp bằng lượng giác (không NFP) nên xoay liên tục "miễn phí" về mặt cấu trúc dữ liệu; sparrow lấy mẫu góc ngẫu nhiên. [ĐÃ ĐỌC GỐC]. Bài jagua-rs lập luận NFP khó mở rộng cho xoay tự do. | Với code tự viết: dùng tập góc rời rạc (ví dụ bước 5-15°, thêm góc căn chỉnh theo cạnh dài mảnh kề), sau đó tinh chỉnh liên tục ở giai đoạn cuối. Chưa có nguồn đo ảnh hưởng ở rập quần. |
| Khe >= 1 mm | sparrow: `min_item_separation` [ĐÃ ĐỌC GỐC README]. Cách chuẩn khác: mỗi mảnh *phồng* (buffer) 0,5 mm rồi đòi hỏi chỉ không chồng; tấm mở rộng 0,5 mm mỗi biên nếu không đòi khe với biên. | Tính bằng Shapely `buffer(0.5+eps, join_style='mitre'|'round')`. `round` an toàn nhưng tăng số đỉnh (tham số `quad_segs`); `mitre` giữ ít đỉnh nhưng góc nhọn có thể chọc dài (dùng `mitre_limit`). Dung sai số thực: chọn eps ~ 1e-3 mm và kiểm tra lại độc lập. Cần xác nhận quy tắc đề bài về khe với biên tấm. |
| Mảnh lõm | CDE xử lý đa giác đơn lõm (không lỗ) bằng giao cạnh + ray casting; poles/piers biểu diễn gần đúng. Sparrow phạt thêm theo diện tích bao lồi để không bỏ chồng ở mảnh lõm. [ĐÃ ĐỌC GỐC] | Không ràng buộc phải phân rã lồi. |
| Lồng mảnh nhỏ vào chỗ lõm | Không có thuật toán riêng; xảy ra như hệ quả của tối ưu chồng lấn + lấy mẫu vị trí (sparrow đạt ~89-92% trên TROUSERS/SHIRTS/DAGLI/ALBANO). [ĐÃ ĐỌC GỐC cho mật độ; "lồng nhờ lấy mẫu" là SUY LUẬN của tôi, bài không nói rõ] | Ý tưởng bổ sung: *sinh ứng viên theo chỗ trống* – phát hiện hõm (bao lồi trừ mảnh), thử đặt mảnh nhỏ nhất vào đó với nhiều góc xoay. Chỉ là ý tưởng. |

---

## 5. Mã nguồn mở và thư viện hình học

### 5.1 Code giải bài toán

| Repo | Giấy phép | Ngôn ngữ | Mức trưởng thành | Ghi chú |
|---|---|---|---|---|
| **sparrow** (JeroenGar/sparrow) | MIT | Rust | Cao (nghiên cứu): 629 commit, 488 sao, CLI, SVG/JSON output, TUI, có bản chạy trình duyệt sparrow/studio | Strip packing; xoay liên tục + `min_item_separation` có. Demand/số lượng bản sao: README không nói – kiểm tra định dạng JSON jagua-rs (nếu không có, nhân bản item). Không có vật cản cố định, không knapsack. [ĐÃ ĐỌC GỐC] |
| **jagua-rs** (JeroenGar/jagua-rs) | MPL-2.0 | Rust | Khá cao; README nói độ phủ test cần mở rộng; API đổi giữa các version (0.2 -> 0.7 -> 1.0) | spp/bpp có, knapsack "todo", có crate; có `lbf` (xếp trái-dưới cơ sở, "chỉ để tham khảo"). [ĐÃ ĐỌC GỐC] |
| sparrow-python-demo (Yifuwei) | Không rõ | Python | "chỉ để demo" theo README tự mô tả | Chỉ thấy trong kết quả tìm kiếm; KHÔNG XÁC MINH. Có thể là cách gọi sparrow từ Python. |
| **fittedgenes/GarmentCode-Nesting** | Không rõ | Không rõ | Mới (9/2026), code kèm bài VMV | Chưa kiểm tra repo. |
| SVGnest / Deepnest | Giấy phép không thống nhất giữa nguồn (MIT hoặc GPL tuỳ fork) – phải xem file LICENSE | JavaScript (+C) | Cũ, cộng đồng | Hướng laser/CNC, NFP + GA, không được báo cáo trong các bài so sánh học thuật mà tôi đọc. [KHÔNG XÁC MINH hiệu năng]. Không khuyến nghị. |
| Phần mềm thương mại: Lectra, Fraunhofer AutoNester-T, Lescut | Đóng | – | Cao | Chỉ để tham khảo tính năng (mirror, fold, half-piece sharing); không dùng được. |

Rủi ro chung: **luật cuộc thi** có cho dùng thư viện/ngôn ngữ ngoài không (Rust, gọi subprocess) – tôi không biết; cần đội kiểm tra đề.

### 5.2 Thư viện hình học

| Thư viện | Dùng để | Giấy phép / ghi chú |
|---|---|---|
| **Shapely (Python, trên GEOS)** | buffer (phồng/co), union, distance, intersects, validator | `buffer` = tổng Minkowski với hình tròn; tham số `quad_segs` (mặc định 8), `join_style`, `mitre_limit`. [ĐÃ ĐỌC GỐC docs]. Giấy phép: BSD-3 (từ kiến thức nền, KHÔNG xác minh trong phiên này); GEOS LGPL (nền). Chậm nếu dùng làm lõi kiểm tra va chạm hàng triệu lần. |
| **pyclipper / Clipper2** | offset đa giác, hợp/giao/hiệu nhanh với toạ độ số nguyên | Clipper2: Boost (BSL-1.0), C++/C#/Delphi, ports Rust/Go/Java/WASM...; repo gốc ghi *archived*, phát triển chuyển sang repo mới. Không thấy port Python chính thức trong README. `InflatePaths` có join round/…; không nhắc Minkowski. [ĐÃ ĐỌC GỐC]. pyclipper (binding Python của Clipper 1) – tôi không mở trang; ghi nhớ nền: MIT/Boost – KHÔNG xác minh. |
| **CGAL** | Minkowski sum 2D, offset chính xác, inset | Có `approximated_offset_2`, `offset_polygon_2` (chính xác, cần Core), `approximated_inset_2`. [ĐÃ ĐỌC GỐC docs]. Giấy phép: trang không nêu (CGAL thường GPL/LGPL tuỳ gói – cần kiểm tra); C++ nặng, tích hợp Python khó. Dùng nếu cần NFP chính xác. |
| **geo / i_overlay (Rust)** | hình học trong hệ sinh thái Rust | không kiểm tra. |

Gợi ý kiến trúc [SUY LUẬN]: lõi tìm kiếm bằng sparrow/jagua-rs (Rust); Python + Shapely chỉ làm tiền xử lý (buffer, đơn giản hóa, cluster) và validator cuối.

---

## 6. Bảng so sánh cuối

| Phương pháp | Bài toán gốc | Tương thích đề (xoay tự do, khe, lõm) | Kết quả mạnh | Dùng được trong 2 phút? | Code | Độ chắc | Rủi ro chính |
|---|---|---|---|---|---|---|---|
| sparrow + jagua-rs | SPP | Có cả ba | SOTA ESICUP (tuyên bố, 20 phút x 3 luồng) | Chưa rõ, cần đo | Rust, MIT/MPL | Cao cho hiệu quả SPP [TUYÊN BỐ tác giả], rất cao cho sự tồn tại code | Thiết kế cho 20 phút; không có knapsack; build Rust; luật cuộc thi |
| sparrow + wrapper n bộ (Cách A) | tổng hợp | Có | Không có số liệu | Khả thi | cần tự viết | SUY LUẬN | Mỗi lần thử n tốn trọn một lượt chạy |
| sparrow sửa thành fixed-container feasibility (Cách B) | tổng hợp | Có | Không có số liệu | Tốt nhất về mặt lý thuyết | cần sửa Rust | SUY LUẬN | Phải hiểu mã sparrow; mất 1-2 ngày |
| Cluster cặp + tiling + sparrow/NFP | tổng hợp | Có | Tiền lệ: giày da 2025 (nhỏ); sparrow §12 nêu điểm yếu | Rất hợp (không gian nhỏ) | tự viết (Shapely) | Ý tưởng có nguồn nhẹ; hiệu quả = SUY LUẬN | Cụm có lỗ/khe; không chắc thắng trên rập quần |
| NFP + constructive (cổ điển, kiểu giày da) | SPP/knapsack | Xoay tự do kém | 15-16 bộ ở 3-14 s (da, nhỏ) | Có nếu ít góc xoay | tự viết/CGAL | TUYÊN BỐ | NFP nhiều góc rất nặng, khó cài đặt vững |
| ROMA/GCS/FLD/ELS (thế hệ cũ) | SPP | Tuỳ | Thua sparrow 1-4,5 điểm % | – | Không có code công khai (theo sparrow) | TUYÊN BỐ gián tiếp | Không dùng được |
| MergeDJD | bin packing | Chưa kiểm tra | 515 kỷ lục (instance cắt) | Nhanh (tuyên bố) | Chưa thấy repo | TUYÊN BỐ | Không phải rập may |
| RKO (2026) | knapsack + MRCAP | Chưa rõ | hòa 11/hơn 4 trên 15 instance | Chưa rõ | Chưa thấy | TUYÊN BỐ | Mục tiêu khác |
| RL / Transformer (2606.10611, GeoNest...) | nhỏ / container tròn | Không | Thua sparrow ở 8 mảnh | Không | Không rõ | ĐÃ ĐỌC abstract | Không mở rộng được, cần huấn luyện |
| FittedGenes (GA đổi hình rập) | rập may | Không (đổi hình) | "tốt hơn GA thuần" | Không | Có repo | ĐÃ ĐỌC abstract | Khác bài toán |

---

## 7. Xếp hạng "đáng thử nhất" cho đội 3 người, 5 ngày

**Hạng 1 – Pipeline: Python tiền xử lý + sparrow (Cách A) làm baseline mạnh, rồi nâng cấp lên Cách B.**
- Ngày 1: (người 1) build sparrow/jagua-rs, chuyển dữ liệu đề -> JSON jagua-rs, chạy n bản sao, đo ngay chất lượng/độ ổn định ở 20/60/120 s trên dữ liệu BTC trong repo. (người 2) viết validator Shapely độc lập (chồng, khe >= 1 mm, trong tấm) và hàm tính A_set, cận trên n. (người 3) viết constructive fallback Python đơn giản (bottom-left + vài góc xoay) để chắc chắn luôn có đáp án.
- Ngày 2-3: vòng lặp n (anytime), warm-start thêm một bộ; thiết lập ngân sách 2 phút.
- Ngày 3-4: thử cluster cặp/tiling (hạng 2) – chỉ giữ nếu n tăng thật.
- Ngày 4-5: (nếu kịp) sửa sparrow thành fixed-container (Cách B); đóng băng, kiểm thử, sửa lỗi biên.
- Rủi ro: (1) 2 phút quá ngắn so với 20 phút của bài; (2) Rust/Windows build; (3) luật cuộc thi về công cụ ngoài; (4) khe 1 mm: engine có thể cho khe nhỏ hơn do đơn giản hóa -> luôn validator và tăng eps; (5) API jagua-rs/sparrow thay đổi giữa version -> khóa commit; (6) kết quả của bài là cho strip packing, *không* đảm bảo cho số bộ n nguyên.

**Hạng 2 – Cluster cặp + tiling một khối lặp.** Chi phí thấp (Shapely), khai thác đúng điểm yếu mà tác giả sparrow nêu, và có tiền lệ "xếp theo bộ" (giày da 2025). Nguy cơ: hiệu quả trên rập quần chưa có số liệu; cụm phức hợp có lỗ không đưa vào jagua-rs được; tính chu kỳ gây lãng phí ở hai đầu tấm.

**Hạng 3 – Fallback tự viết thuần Python (Shapely) bằng constructive + local search trên thứ tự/góc xoay.** Chắc chắn chạy được nhưng thường kém sparrow nhiều điểm %; dùng khi hạng 1 bị chặn bởi luật hoặc môi trường.

**Không nên làm trong 5 ngày**: viết lại thuật toán overlap-minimization tương tự sparrow từ đầu bằng Python (quá chậm, chính bài báo cần ~2,4 triệu mẫu/giây), huấn luyện RL, đổi hình rập (FittedGenes), CGAL NFP đầy đủ.

---

## 8. Những điều tôi KHÔNG xác minh được (cần đội kiểm tra)

- Hiệu năng sparrow ở 1-2 phút (bài chỉ có đồ thị, không có số trong văn bản).
- Cơ chế chính xác `min_item_separation` trong jagua-rs, và định dạng "demand" trong JSON jagua-rs 1.0.
- Cấu hình xoay cụ thể từng instance ESICUP trong bài sparrow.
- Giấy phép Shapely, pyclipper, CGAL (chỉ ghi nhớ nền hoặc trang không nêu).
- Bài gốc của Fontan 2023 ("PS"), Elkeran 2013, Sato 2019, Wang 2017, Leung 2012 (chỉ qua bảng/snippet).
- Một số arXiv ID 2026 và ngày tháng có metadata không nhất quán trong công cụ tìm kiếm; ngày ghi ở trên lấy từ trang arXiv tôi đã mở (abs) khi có.
- Không tìm thấy bài nào về "tối đa số bộ hoàn chỉnh trên tấm cố định" cho rập may.

## 9. Danh mục nguồn chính

- sparrow: https://arxiv.org/abs/2509.13329 ; https://github.com/JeroenGar/sparrow ; issue #180 https://github.com/JeroenGar/sparrow/issues/180 ; PR #168 https://github.com/JeroenGar/sparrow/pull/168
- jagua-rs: https://arxiv.org/abs/2508.08341 ; https://github.com/JeroenGar/jagua-rs
- MergeDJD: https://arxiv.org/abs/2603.00484
- RKO: https://optimization-online.org/2026/07/random-key-optimization-for-2d-irregular-packing-with-reusable-area-evaluation/ ; https://onlinelibrary.wiley.com/doi/10.1111/itor.70246
- GeoNest: https://arxiv.org/abs/2609.38863 ; Geometry-Aware RL: https://arxiv.org/abs/2606.10611
- FittedGenes: https://arxiv.org/abs/2611.28022 ; PCB DE-DCILS: https://arxiv.org/abs/2612.15566
- Giày da (xếp theo bộ): https://www.mdpi.com/2076-3417/15/1/320
- Sato 2019 (ROMA): https://ideas.repec.org/a/eee/ejores/v279y2019i2p657-671.html
- Survey hình học nesting (Bennell & Oliveira, EJOR 2008): https://www.sciencedirect.com/science/article/abs/pii/S0377221706012379 (chưa đọc nội dung)
- Clipper2: https://github.com/AngusJohnson/Clipper2 ; Shapely buffer: https://shapely.readthedocs.io/en/stable/reference/shapely.buffer.html ; CGAL Minkowski: https://doc.cgal.org/latest/Minkowski_sum_2/index.html
