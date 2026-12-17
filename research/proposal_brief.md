# Tổng hợp nghiên cứu cho proposal (phiên 1–4, 14–17/12/2026)

Tài liệu đầu vào cho phiên viết proposal. Ghi rõ cái nào **đo được** (có file kết quả) và cái nào **suy luận**.

**Quy ước:**
- Điểm = n / n_ub, với n_ub = floor(6000 · 1500 / diện tích một bộ).
- Mọi số đo dùng seed 1 và đã qua checker của đội: khe ≥ 1 mm, nằm trong tấm, mảnh là bản sao cứng của mảnh gốc.
- **Tầng test** đều lấy từ 1000 file official của BTC:

| Tầng | Số test | Effort |
|---|---|---|
| dev | 40 | e0.1 |
| val | 100 | e1.0 |
| holdout | 100 | e1.0, chỉ chạy một lần |
| hard | 81 | e1.0; gồm 16 official nặng + 65 test tự sinh để thử độ bền |

Nguồn chi tiết:
- `experiments.md` (nhật ký phiên 4, khối tóm tắt);
- `research/session1_findings.md` … `session4_findings.md`;
- `research/nesting_sota_2026.md`;
- `DECLARATIONS.md`.

## 1. Bài toán và chỗ khó

- **Đề:** xếp càng nhiều **bộ rập quần trọn vẹn** càng tốt lên tấm 6000 × 1500 mm.
  - Xoay tự do, không lật, khe ≥ 1 mm.
  - Tối đa 2 phút mỗi test.
- **Điểm theo số nguyên bộ.** Ở test có n_ub 8–12, thiếu 1 bộ là mất 8–12 %. Vì vậy các test "kém" trên dữ liệu thật (0,70–0,75) phần lớn là do làm tròn, không phải xếp hỏng.
- **Bài toán NP-khó.** Không có lời giải tối ưu để so, nên chỉ so được với cận trên n_ub và với các thuật toán hiện đại (sparrow).

## 2. Thuật toán hiện tại (bản S4_E008, Rust, ~2 500 dòng, tự viết)

1. **Giai đoạn 1, lát tuần hoàn (tile):**
   - Dựng "khối": 1 bộ, cặp mảnh xoay 180°, hoặc khung mảnh to rồi lấp mảnh nhỏ.
   - Tìm lưới 2 vectơ, lát khối lên tấm, lấp rìa bằng greedy.
   - Mỗi mảnh dùng 8 hướng: 0/90/180/270° và 4 hướng theo hộp bao nhỏ nhất.
2. **Giai đoạn 1b, nén cột tuần hoàn:** cắt một cột cao 1500 mm có chu kỳ P. Thu P dần, sau mỗi bước tách chồng lấn có tính ảnh tuần hoàn, rồi lát lại.
3. **Giai đoạn 2, tách chồng lấn** (tự viết theo mô tả thuật toán trong bài sparrow, Gardeyn & Wauters 2025):
   - Chèn bộ n+1 lên bố cục, cho phép chồng.
   - Phạt chồng lấn xấp xỉ bằng "poles" (hình tròn nội tiếp); trọng số kiểu guided local search.
   - Dời từng mảnh đang chồng tới vị trí phạt nhỏ nhất. Hết chồng thì kiểm lại chính xác và thử tiếp n+2.
4. **Đa luồng hợp tác:** pha A chạy T luồng độc lập (tile + 1b), lấy kết quả tốt nhất. Ở giai đoạn 2, mỗi vòng mọi luồng cùng thử chèn bộ mới vào chung bố cục tốt nhất; vòng sau xuất phát từ kết quả tốt nhất của vòng trước. Mặc định 2 luồng.
5. **Kỹ thuật nền:**
   - Kernel hình học số thực f64 tự viết: khoảng cách đoạn–đoạn, điểm trong đa giác, hình tròn. Không dùng thư viện hình học ngoài; chỉ có `serde_json` và `cpu-time`.
   - Ngân sách tính bằng "lượng việc" (work), nên kết quả tái lập được theo seed.
   - Có đồng hồ thật `--deadline-s` (mặc định 100 s).
   - Luôn ghi sẵn một file output hợp lệ trước khi làm việc nặng; mỗi khi tìm được bố cục tốt hơn thì ghi đè.

## 3. Tiến trình qua các phiên (đo được)

| Bản | Ý chính | dev e0.1 | val e1.0 | hard e1.0 | holdout e1.0 | Giờ thật lớn nhất (1 mình) |
|---|---|---|---|---|---|---|
| Phiên 1: B0 (Python, greedy bottom-left) | Xếp tham lam từng mảnh | 0,7232 | — | — | — | ~90 s |
| Phiên 2: E010 (Rust, tile) | Lát tuần hoàn khối/cặp 180° | 0,7648 | 0,7856 | 0,7115 | 0,7729 | 38,1 s |
| Phiên 3: S3_E002 (lai) | + tách chồng lấn kiểu sparrow | 0,7809 | 0,8088 | 0,7588 | **0,8094** | 72,3 s |
| Phiên 4: S4_E001 | + nén cột tuần hoàn (1b) | 0,7891 | 0,8160 | 0,7616 | chưa chạy | 73,3 s |
| Phiên 4: S4_E007 | Mặc định 2 luồng | — | **0,8179** | — | — | — |
| Phiên 4: **S4_E008** (bản tốt nhất) | Luồng hợp tác | **0,7938** (4 luồng) | chưa đo riêng | 0,7660 (S4_E006, 4 luồng độc lập) | chưa chạy | chưa đo riêng |

- Tổng cộng: dev 0,7232 → 0,7938 (+7,1 điểm), val 0,7856 → 0,8179.
- Mỗi bước GIỮ đều có CI95 bootstrap dương so với bản trước (xem `experiments.md`).
- Nhóm test tự sinh khó tăng mạnh nhất khi thêm giai đoạn 2 (phiên 3): needles 0,347 → 0,558, concave 0,452 → 0,501.

## 4. Năng lực (capabilities) đo được

- **Chất lượng:**
  - Trên dữ liệu thật của BTC, val e1.0 = 0,818, tức trung bình đạt ~82 % số bộ tối đa theo diện tích.
  - Không có test official nào dưới 0,70 (dev: thấp nhất 0,700; val: thấp nhất 0,727).
- **Hợp lệ:** 100/100 val và 81/81 hard (kể cả 65 test tự sinh kỳ dị: mảnh khổng lồ, kim, lõm sâu, hình tròn) đều hợp lệ, không lỗi, không timeout.
- **Thời gian:**
  - 1 luồng: test chậm nhất 73,3 s (10 test chậm nhất của hard: TB 67,4 s), dưới hạn 120 s.
  - 2 luồng: `set_000863` mất 52 / 64 / 75 s với 1 / 2 / 3 luồng.
  - Có hạn mềm 100 s: khi hết giờ vẫn trả bố cục tốt nhất đang có.
- **So với trạng thái hiện đại (sparrow, KU Leuven 2025, mã MIT)** ở cùng 2 phút, 20 test val/dev: mình 0,802, sparrow ≈ 0,799.
  - Mình hơn ở test dễ (+0,041) và trung bình (+0,013).
  - Sparrow hơn nhẹ ở test khó (+0,014). Hết lợi thế khi dùng số e1.0 của mình cho 6 test khó: 0,794 so với 0,788.
  - Sparrow chỉ xếp được n+1 bộ ở 1/14 test val.
  - *Lưu ý:* điểm sparrow là ước lượng từ mật độ; mỗi test 1 seed; sparrow được 4 luồng.
- **Trần tham khảo:** sparrow chạy **20 phút** trên 6 test khó đạt mật độ 0,796–0,834. Không test nào đạt 0,85.
- **Mở rộng theo phần cứng:**
  - 40 file, e1.0, hạn 1000 s để giả lập máy mạnh: 1 luồng 0,8118 → 4 luồng hợp tác 0,8194 (7 test tăng / 0 giảm).
  - *Suy luận:* trên máy ≥ 8 nhân, bản 4 luồng chạy trong ~cùng giờ thật với bản 1 luồng và cho thêm ~+0,5–1 %.
- **Bão hòa theo thời gian tính (đo 17/12, 40 file, 1 luồng):** effort 1.0 → 2.0 chỉ thêm 4 bộ (722 → 726, 0,8118 → 0,8152, 0 file giảm). Effort 2.0 không vừa 2 phút. Hệ quả: tăng tốc lõi hay dùng thêm thời gian chỉ được cỡ +0,3 %. Thêm nhân chạy hợp tác (4 luồng: +0,76 %) hiệu quả gấp đôi.
- **Tái lập:** kết quả xác định theo (work, seed). Nhiễu giữa hai seed trên dev ~0,002; 18/40 file dao động n ↔ n+1 theo seed ở e0.1.

## 5. Học được gì (đo được, dùng cho phần "phương pháp nghiên cứu")

1. **Cấu trúc thắng tinh chỉnh.** Các bước tăng lớn đều là thay đổi cấu trúc: lát tuần hoàn, rồi tách chồng lấn, rồi nén cột, rồi đa luồng hợp tác. Hơn 15 biến thể chỉnh tham số hoặc vá cục bộ đều nằm trong nhiễu.
2. **Lai hai trường phái là chìa khóa.**
   - Lát tuần hoàn mạnh ở test có cấu trúc lặp (dễ, trung bình).
   - Tách chồng lấn kiểu sparrow mạnh khi xuất phát gần lời giải.
   - Ghép hai cái lại thì hơn từng cái riêng ở giới hạn 2 phút.
3. **Tách chồng lấn mạnh khi khởi đầu tốt, yếu khi dựng lại từ đầu.** Mọi cách gỡ một phần rồi xếp lại đều thua giữ nguyên bố cục rồi dồn cả tấm: gỡ k bộ, gỡ một cửa sổ, dựng ô tuần hoàn mới (S4_E003–E005, thử 17/12).
4. **Chỗ mất mật độ là mật độ cục bộ.**
   - Khớp tấm gần 0 mất mát; dò lưới kỹ hơn chỉ +0,3 %.
   - Phần trống nằm ở khe rộng ≥ 50 mm, rải đều bên trong bố cục.
5. **Ba phương pháp hội tụ cùng n.** Tile + tách, tách từ tấm trống, và sparrow 2 phút cho cùng số bộ trên test khó. Ở giới hạn 2 phút, n hiện tại có lẽ gần trần của nhóm phương pháp này. Phần còn lại cần thêm thời gian hoặc luồng.
6. **Lợi thế xoay tự do của sparrow không chuyển sang bố cục lặp.** Ba lần thử xoay lệch trục (±1–30°) đều nằm trong nhiễu.
7. **Quy trình đo:**
   - Vòng nhanh: sàng lọc 40 file chưa dùng × 3 seed (~5 phút), rồi dev e0.1 cho verdict.
   - Tập đo lớn (val/hard/holdout e1.0) chỉ chạy một lần ở cuối.
   - Verdict lấy từ bootstrap CI95 và noise margin, không tự diễn giải.
   - Holdout không dùng để chọn ý tưởng.

## 6. Các hướng đã thử và thất bại (đáng nêu ngắn, thể hiện độ phủ)

Đọc theo dạng: hướng → cách thử → kết quả sàng lọc (nền 2150 bộ).

- Khởi động lại theo seed → chia ngân sách thành nhiều vòng ngắn → val −0,003.
- Dựng ô tuần hoàn bằng sparrow, thay cho nén cột → 2135–2146.
- Gỡ k bộ / gỡ một cửa sổ rồi xếp lại → 2141–2144; bản cửa sổ chồng lấn gấp 2–4 lần.
- Khối nhiều bộ ở giai đoạn 1 → 2148.
- Xoay lệch trục → 2145–2151.
- Xếp tự do từ tấm trống → cùng n với tile trên 4 test, ở cả e0.1 và e0.5.
- Từ phiên 3: chỉnh tham số tách, thu dải kiểu sparrow, 16 góc đều toàn cục → đều trong ±2 bộ trên 40 test.

## 7. Chưa đo / cần lưu ý khi viết

- **Chưa có số chính thức của S4_E008** trên val, hard, holdout, giờ thật (đã dừng lượt đo 17/12 theo quyết định đo trên 1000 test). Holdout của phiên 4 còn nguyên; số holdout gần nhất là 0,8094 của S3_E002.
- **Đo trên 1000 test official của BTC chưa làm.** Ước thời gian:
  - đúng cấu hình nộp (2 luồng, 1 test mỗi lúc): ~23 giờ máy trên laptop, ~12 giờ nếu chia với máy bàn;
  - 1 luồng, 3 test song song: ~6–7 giờ, điểm thấp hơn ~0,3–0,5 %.
  - Tập 1000 chứa cả test đã dùng để chọn ý tưởng, nên có thể hơi lạc quan.
- **Bộ chấm thật** có thể dùng đường viền hoặc khoảng giá trị khác (README BTC). Bằng chứng về độ bền: hard 81/81 hợp lệ, kể cả hình kỳ dị. Điểm ở các nhóm hình kỳ dị thấp (concave 0,51, needles 0,56), nhưng đó không phải rập quần thật.
- **Số luồng cho máy chấm chưa chốt.**
  - Laptop 4 nhân: 4 luồng làm 85/100 test val chạm hạn 100 s.
  - 2 luồng: an toàn, 5/100 chạm hạn.
  - Nên ghi trong proposal: số luồng chỉnh được (`--threads`), mặc định 2.
- **Khai báo:** sparrow và jagua-rs chỉ dùng **ngoại tuyến để đo trần**, không nằm trong solver nộp. Giai đoạn 2 viết theo mô tả bài báo, không chép mã. AI (Claude) dùng cho hạ tầng đo, mã solver và nhật ký (xem `DECLARATIONS.md`).

## 8. Gợi ý ý chính cho proposal (suy luận)

- **Thông điệp:** solver lai "lát tuần hoàn + tách chồng lấn" chuyên cho rập quần. Ở giới hạn 2 phút nó **ngang hoặc hơn thuật toán nesting hiện đại nhất** (sparrow); toàn bộ thiết kế được chọn bằng thí nghiệm có kiểm soát (≈ 30 thí nghiệm qua 4 phiên + nhiều lượt sàng lọc, verdict thống kê).
- **Điểm mạnh:**
  - hợp lệ tuyệt đối, có checker riêng;
  - luôn trả lời trong hạn giờ;
  - tái lập được;
  - mở rộng theo số nhân CPU, có số liệu giả lập.
- **Giới hạn trung thực:** trần ~0,83 ngay cả với sparrow 20 phút; test có n_ub nhỏ bị lượng tử hóa theo bộ.
