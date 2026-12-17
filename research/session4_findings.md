# Kiến thức phiên 4 (giai đoạn 1b nén cột tuần hoàn; S4_E001–S4_E002, 16/12/2026), cô đọng

Nguồn đầy đủ: `experiments.md` (phiên 4). Mọi số đo dùng seed 1; tầng và effort ghi ở từng dòng. "Đo được" là số lấy từ `experiments/S4_*` hoặc từ sàng lọc `out/s4/` (40 file official chưa dùng). "Suy luận" được ghi rõ ở chỗ dùng.

## Chốt phiên 4 (17/12/2026)

- **Bản tốt nhất cuối phiên: S4_E008** (luồng hợp tác, mặc định 2 luồng, tag `S4_E008`). dev e0.1 0,7938; val e1.0 0,8179 (bản 2 luồng S4_E007); hard e1.0 0,7660 (S4_E006). Holdout chưa chạy; mốc cuối phiên dừng theo quyết định người dùng.
- Dùng 10/15 suất. Sau S4_E010 có thêm các lần thử không tính suất, đều bỏ: gỡ cửa sổ; xếp từ tấm trống; effort 2.0 (+4 bộ/40 file); nhiễu đổi 2 mảnh lớn từ khảo sát tài liệu (2159 so với 2161).
- Khảo sát tài liệu (`research/literature_candidates.md`) không tìm ra hướng mới chưa đo. Nén dải (ứng viên A) đã thua hai lần; B thua ở sàng lọc; C, D, E được chính tài liệu xếp ≈ 0.
- Kết luận: "tile + vá bằng tách chồng lấn" đã chạm trần ở 2 phút trên laptop. Hướng còn lại: nhiều nhân hơn, hoặc bộ xếp tự do mạnh hơn cho test n_ub nhỏ (đồng đội báo 8/10 ở `set_000968`, chưa kiểm).

Phần dưới là ghi chép theo thời gian của phiên (giữ nguyên).

- **Bản tốt nhất: S4_E001** (tag `S4_E001`, mã `8ba61c6`). Thành phần:
  - tile E010 (giai đoạn 1);
  - **giai đoạn 1b** (`solver/src/pblock.rs`), ngân sách √effort × 4·10⁸ work;
  - giai đoạn 2 tách chồng lấn kiểu sparrow của S3_E002 (`sep.rs`). Các lượt chẵn xuất phát từ bố cục tile, lượt lẻ từ bố cục tốt nhất.
- **Giai đoạn 1b, cách hoạt động:**
  1. Lát khối tốt nhất lên tấm.
  2. Cắt một cột cao đúng W, tuần hoàn theo x với chu kỳ P = ax.
  3. Thu P từng bước, từ 1 % xuống 0,1 %. Sau mỗi bước, tách chồng lấn có tính ảnh ±P.
  4. Mỗi bước thành công: lát lại cột (8 độ dời), lấp rìa, rồi `offer`.

  Chọn 2 cột ít mảnh nhất trong 4 khối đầu. Bản đầu tuần hoàn cả theo y bị loại vì khối tràn mép trên/dưới tấm.
- **S4_E001 (đo được):**
  - dev e0.1: 0,7809 → **0,7891** (+0,0081, CI95 [+0,0014; +0,0170]).
  - val e1.0: 0,8088 → **0,8160** (+0,0072, CI95 [+0,0031; +0,0121], 16/84/0).
  - hard e1.0: 0,7588 → **0,7616** (ĐẠT, 5/75/1).
  - holdout e1.0: 0,8094 (S3_E002) → **chưa chạy (dừng theo yêu cầu người dùng ở ~40/100 test, không xem kết quả; suất holdout còn nguyên)**.
  - Giờ thật một mình, 10 test chậm nhất của hard: TB 67,4 s, **lớn nhất 73,3 s**.
  - Thắng ở **test bộ to** (n_ub nhỏ, mỗi bộ chiếm 5–10 % tấm), là chỗ giai đoạn 2 của phiên 3 gần như không tăng.
- **Độ thu của cột phụ thuộc số mảnh (đo được):**

  | Cột | Số mảnh | Thu |
  |---|---|---|
  | `extra_017` | 8 | 28 % |
  | `set_000127` (cột nhỏ) | 40 | 12 % |
  | `set_000943` | 52 | 8,4 % |
  | | 50–70 | 5–7 % |
  | `set_000127` (cột lớn) | 240 | 3,9 % |
  | `set_000263` | 120 (3 hàng) | 0–1 % |
  | `set_000782` | 156 (6 hàng) | 0 %, kể cả với ngân sách ×10 |
- **S4_E002, khởi động lại nhiều vòng: HOÀN TÁC (đo được).**
  - Cách làm: ở effort 1.0, chia ngân sách thành 6 vòng ngắn, mỗi vòng một seed, giữ vòng tốt nhất.
  - Kết quả val e1.0 dừng sớm ở 33 test: 0/28/5, −0,0028, CI95 [−0,0063; −0,0003].
  - Vòng ngắn mất chuỗi dài của giai đoạn 2 (nối tiếp n+1, n+2 từ bố cục tốt nhất).
  - Dev không đo được: ở effort 0.1 chỉ có 1 vòng, nên đầu ra trùng S4_E001.
- **Sàng lọc không vượt nhiễu** (40 file, effort 0.1, 3 seed; nền S4_E001 = 718 + 716 + 716 = 2150 bộ):

  | Biến thể | Tổng bộ |
  |---|---|
  | Xoay tinh cục bộ ±1,2° / ±2–6° | 2146–2148 |
  | Thu cột kiểu sparrow | 2151 |
  | Nhiều cột hơn | 716 (1 seed) |
  | Ước lượng knapsack cột | 685 (1 seed), bằng tile + rìa: không có tiềm năng |
  | Giai đoạn 2 dạng dải | 2129 |
  | **Ô 2D cho khối nhiều hàng** | **2142** (0 tốt hơn / 8 kém hơn) |

  Ô 2D thu được 2–3 % diện tích ô ở những cột thu 0 %, nhưng không thêm bộ nào, và lấy mất suất của cột nhỏ.
- **Bão hòa (đo được, 40 file):**
  - Ngân sách ×10 (effort 0.1 → 1.0): 717 → 722 bộ.
  - Ở effort 0.1, 18/40 file dao động n ↔ n+1 theo seed; tốt nhất của 11 lần chạy là 725.
  - Một lần chạy dài đã hấp thụ phần lớn dao động đó (S4_E002 cho thấy).
- **Thời gian khi chạy song song:** chạy 3 luồng làm CPU mỗi test tăng ~35 % so với chạy một mình. Val e1.0 có 30/100 test chạm hạn 100 s (kết quả bị cắt, vẫn hợp lệ), nên điểm 3 luồng có thể hơi thấp hơn khi chạy một mình.
- **Bài học quy trình:** luôn ghi `--effort 1.0` cho val/hard/holdout, vì mặc định của tầng val là 0.3. Một lần val chạy nhầm effort 0.3 đã phải bỏ (~25 phút máy). Kiểm dòng `effort` ở đầu log trước khi để bench chạy dài.
- **Dùng 2/15 suất.** Phiên dừng vì hết ý tưởng có bằng chứng (PROTOCOL mục 8); người dùng chọn chốt phiên.

## Bài học quy trình (nhận xét của người dùng cuối phiên 4)

Phiên 4 chỉ có **2 thí nghiệm**, nhưng tốn thời gian ngang một phiên 10 thí nghiệm. Lý do: gần như luôn đo thorough (val/hard/giờ thật ở effort 1.0), trong khi mức tăng thực tế chỉ ~0,9 % tương đối (val 0,8088 → 0,8160).

Giờ máy ước tính từ log (suy luận, chưa cộng chính xác):

| Hạng mục | Giờ máy |
|---|---|
| M1 giữa phiên cho S4_E001: val e1.0 | ~50 phút |
| M1: hard e1.0 (lần đầu dừng ở 43/81 vì máy ngủ, chạy lại cả) | ~35 phút + ~20 phút bỏ |
| M1: đo giờ thật `--jobs 1` | ~12 phút |
| S4_E002: val chạy nhầm effort 0.3 (bỏ) | ~25 phút |
| S4_E002: val effort 1.0 (dừng sớm 33/100) | ~18 phút |
| Holdout (dừng ở ~40/100) | ~20 phút |
| **Tổng** | **≈ 3 giờ** |

Toàn bộ sàng lọc 40 file (7 biến thể, nhiều seed) chỉ ~1 giờ. Mốc thorough được chạy ngay đầu phiên, sau thí nghiệm đầu tiên; sau đó phiên kết thúc chỉ hai thí nghiệm sau.

**Rút ra cho phiên sau:**
1. **Thorough chỉ khi đáng:** val/hard/giờ thật/holdout effort 1.0 chỉ chạy một lần ở cuối phiên, cho bản tốt nhất cuối cùng. Không chạy mốc giữa phiên khi mức tăng còn < 1 %.
2. **Vòng nhanh là chính:** sàng lọc 40 file (~5 phút, 3 seed) → dev e0.1 (~5–10 phút) cho verdict. Chỉ đưa lên val khi tăng rõ (≥ ~10 bộ/40 file, hoặc ≥ +0,01 trên dev).
3. **Thay đổi chỉ thấy ở effort 1.0** (như S4_E002) thì sàng lọc 40 file ở effort 1.0 với 1 luồng trước; không bỏ thẳng một lần val.
4. **Kiểm dòng `effort` ở đầu log** trước khi để bench dài chạy (mặc định tầng val là 0.3).
5. **Ưu tiên số thí nghiệm có tính thăm dò cấu trúc** hơn là đo kỹ một thay đổi nhỏ: phiên 4 có 13 suất không dùng.

## Sau khi mở lại: hướng "dựng khung bằng sparrow" (S4_E003–E004, đo được, sàng lọc 40 file × 3 seed, e0.1)

- S4_E003: ô tuần hoàn tự do (cột cao W hoặc ô 2D, k bộ), đặt ngẫu nhiên rồi tách và nén, thay 1b: 2135–2143 (nền 2150).
  - Mật độ ô đạt 0,79–0,80, ngang hoặc hơn tile, nhưng ô không khớp tấm (ô 2D cao 626 → 2 hàng; cột 744 > 726 cần cho 8 cột).
  - Chia nửa ngân sách với 1b: 2142.
- S4_E004: một cột khớp tấm (k chọn theo đích n+1), toàn bộ ngân sách: 2146, 5 file tăng / 9 giảm.
  - Bổ sung cho 1b ở vài file, nhưng trần nếu chọn đúng bản cho từng file chỉ là 2158 (+8).
- S4_E005 (giai đoạn 2 gỡ k bộ bên phải rồi chèn lại k+1): 2144 (gỡ 10 %), 2141 (gỡ 20 %). Mất ở các test mà giai đoạn 2 vốn chèn được bộ vào bố cục chặt (`set_000782`, `set_000263`).
- Kết luận: mật độ ô không phải nút thắt. Cột cắt từ tile (1b) xuất phát gần đích và khớp tấm sẵn, nên vẫn tốt hơn ô dựng từ đầu ở e0.1. Hướng đóng sau 2/3 lượt. Chung cho E003–E005: tách chồng lấn kiểu sparrow mạnh khi xuất phát gần lời giải (1b, giai đoạn 2), yếu khi phải dựng lại bố cục ở e0.1. Phiên dừng ở 5/15 suất, bản tốt nhất vẫn là S4_E001.

## Hướng tiếp (suy luận, chưa có bằng chứng đo)

- **Cái đã bão hòa là "vá quanh khung tile", không phải cả hướng tile + sparrow.** Tách chồng lấn kiểu sparrow là phần mạnh (phiên 3, S4_E001). Mật độ còn chênh giữa các test (`set_000943` 79 %, `set_000707` 87 %), nên test mật độ thấp có thể do khối lát chưa tốt. Đổi vai trò: dùng sparrow để **dựng** khung (khối + lưới), tile chỉ để lát. Muốn biết trần thực tế: chạy sparrow thuần thật lâu trên vài test và so mật độ.
- Giới hạn nằm ở **cấu trúc khối lát của giai đoạn 1** (khối 1 bộ / cặp 180°, lưới 2 vector). Giai đoạn 1b và 2 chỉ vá quanh cấu trúc này, và mọi biến thể vá thêm đều nằm trong nhiễu.
- Ứng viên 1: tìm khối và lưới từ đầu bằng tách chồng lấn trên ô tuần hoàn tự do, nhiều bộ mỗi ô, không cắt từ bố cục tile. Nên thử trước trên test bộ to.
- Ứng viên 2: sparrow thuần trên toàn tấm, xuất phát từ greedy, cho test có n_ub nhỏ.
- Ứng viên 3 (chưa thử): gỡ bớt k bộ rồi tách lại n+1 cho test bộ to.
- Không nên: thêm biến thể của 1b/giai đoạn 2/seed (xem bảng sàng lọc ở trên).

## Chẩn đoán trần bằng sparrow gốc (16/12/2026, không tính suất)

Sparrow 0.3.0 chạy ngoại tuyến trên 6 test, k = ceil(0,85·n_ub) bộ, dải cao 1500, xoay liên tục, khe 1,0005 (1 hạt, 4 luồng, 2' và 20'; 12 lời giải đều VALID qua `checker/`). Mật độ 0,78–0,80 ở 2' và 0,796–0,834 ở 20'; không test nào có L* ≤ 6000, tức **không đạt 0,85 ở cả hai mốc**. Ở 20' sparrow hơn S4_E001 (n/n_ub ≈ 0,81 so với 0,75 trên 6 test, suy luận từ mật độ), ở 2' hơn chỉ ~+0,02 (trong nhiễu). Bảng và lưu ý (khe 0,99969 ở một lời giải, một hạt) trong `experiments.md`. Hệ quả: dựng khung bằng sparrow rồi lát không có trần dư địa lớn hơn ~0,83; 0,85 đòi hỏi cấu trúc tốt hơn cả sparrow 20'.

## Đa luồng (S4_E006–E008, 16–17/12/2026, đo được)

- 4 luồng độc lập (E006): sàng lọc 2150 → 2169, dev +0,0060 (GIỮ); val e1.0 HOÀN TÁC vì trên laptop 4 nhân vật lý 85/100 test chạm hạn 100 s.
- Mặc định 2 luồng (E007): val e1.0 0,8160 → 0,8179 (7/93/0), 5/100 chạm hạn.
- Luồng hợp tác (E008: giai đoạn 2 theo vòng, mọi luồng chèn n+1 trên cùng bố cục tốt nhất): sàng lọc 2164 (≈ độc lập ở e0.1), dev 0,7938 (GIỮ). Giả lập máy mạnh (e1.0, 4 luồng, hạn 1000 s, 40 file): 722 → 729 bộ, 0,8118 → 0,8194, 7 tăng / 0 giảm.
- Suy luận: trên máy ≥ 8 nhân, 4 luồng hợp tác giữ giờ thật ≈ bản 1 luồng; ước val ~0,82–0,825. Đa luồng không đưa được lên 0,83; nút thắt vẫn là cấu trúc khối/lưới của tile.

## Chẩn đoán cấu trúc lát (S4_E009, 17/12/2026, đo được trên dev 40 test e0.1)

- Khớp tấm 6000×1500: n lát ≈ floor(mật độ lưới × tấm / A_bộ); mất mát ≈ 0. Khối tốt nhất cao 1500/k, hàng không đan.
- Lưới: dò chung (ax, bx) chỉ +0,3 % mật độ.
- Mật độ lưới theo khối: 1 bộ 0,726; cặp 180° 0,776; khối 2–4 bộ thường 0,733; khối 2/3 lần cặp 0,788/0,793. Nhưng thêm khối nhiều lần cặp (S4_E009) cho sàng lọc 2148 so với 2150: 1b + giai đoạn 2 đã bù phần mật độ này.
- Suy luận: giới hạn hiện là mật độ cục bộ của hình mảnh (trần sparrow 20' 0,80–0,83), không còn ở cách lát lên tấm.


## So sánh với sparrow 2 phút trên val (17/12/2026, không tính suất)

Sparrow 2' (4 luồng, 1 hạt) với k = n(S4_E007)+1 trên 14 test val trải điểm 0,795–0,889: chỉ set_000266 có L* ≤ 6000 (xếp được n+1 = 17, k = 18 không đạt); 13/14 không xếp nổi n+1. Gộp 20 test (6 dev khó đã đo trước): điểm mình 0,802, sparrow 2' ước 0,799 (suy luận từ mật độ). Theo nhóm: khó −/+ (mình 0,774, sparrow 0,788, +0,014; hết lợi thế nếu dùng mình e1.0 cho 6 test dev: 0,794 so với 0,788), trung bình −0,013, dễ −0,041. Sparrow phẳng (mật độ 0,79–0,83 mọi test), mình mạnh ở test dễ nhờ tuần hoàn. Phần B (6 test khó, hình trong `experiments/diag_sparrow/`): sparrow (1) không có đơn vị lặp, mọi mảnh có góc riêng (~25 góc/loại, mình ~4), (2) xoay liên tục quanh 4 trục (80 % góc lẻ, dồn quanh trục), mật độ cửa sổ đều hơn (độ lệch chuẩn 0,02, nhỏ nhất 0,76 so với 0,04 và 0,66 của mình), (3) trộn mảnh các bộ để lấp khe, không bị lượng tử hóa theo cả bộ. Chi tiết và lưu ý công bằng (luồng, hạt) trong `experiments.md`.

Phần C (17/12/2026): đo vùng mất mật độ trên 6 bố cục khó. Phần trống của mình (17–29 % vùng dùng) ở test yếu (968/362/207) nằm chủ yếu trong **khe rộng ≥ 50 mm** (61/34/44 % phần trống, sparrow 2' 22–25 %; 968 còn 23 % trong khe ≥ 100 mm). Không phải đuôi dải (≤ 2,4 % tấm) và không phải mép/hai đầu (ngang sparrow). Suy luận: hướng đáng thử là lấp khe rộng, không phải vá rìa khối. Chi tiết trong `experiments.md`.
