# Kiến thức phiên 3 (lai tile + tách chồng lấn kiểu sparrow; S3_E001–S3_E002, 15–16/12/2026), cô đọng

Nguồn đầy đủ: `experiments.md` (phiên 3). Số đo: seed 1; tầng/effort ghi từng dòng. "Đo được" = số từ `experiments/S3_*`; "suy luận" ghi rõ.

- **Bản tốt nhất: S3_E002** (`da14106`) = tile E010 (giai đoạn 1, ngân sách không đổi) + giai đoạn 2 tách chồng lấn kiểu sparrow (`solver/src/sep.rs`) với ngân sách riêng effort × 1,2·10⁹ work, + sửa lỗi chèn mảnh ra ngoài tấm.
- **Giai đoạn 2 (tự viết theo mô tả bài sparrow):** thêm bộ n+1 lên bố cục tile (cho phép chồng); phạt cặp = 0 nếu kernel chính xác nói cách ≥ 1,0005 mm, ngược lại xấp xỉ độ xuyên sâu bằng poles (≤ 12 hình tròn nội tiếp mỗi loại); dời từng mảnh đang chồng tới mẫu có phạt nhỏ nhất (50 mẫu toàn tấm + 25 quanh chỗ cũ, 8 hướng, coordinate descent); GLS ×1,2–2,0 / ×0,95. Hết chồng ⇒ kiểm lại toàn bộ ở 1,0002 mm, ghi file, thử n+2.
- **S3_E001 (đo được):** dev e0.1 0,7648 → **0,7809** (+0,0161, CI95 [+0,0072; +0,0264], 16/24/0); val e1.0 0,7856 → **0,8079** (+0,0223, 51/49/0); hard e1.0 0,7115 → **0,7588** (31/50/0). Nhóm yếu tăng mạnh nhất: needles 0,347 → 0,558; many_vertices 0,556 → 0,639; concave 0,452 → 0,501.
- **Lợi ích nằm ở bộ nhỏ:** test có n_ub lớn (mỗi bộ ~3 % tấm) dễ thêm bộ; test bộ to (n_ub ≤ 20, mỗi bộ 5–10 % tấm) gần như không tăng ở effort 0.1.
- **Thời gian:** chạy một mình, 10 test chậm nhất của hard: 55–85 s ở M1, 50–72 s ở M2 sau khi sửa lỗi (E010: ≤ 38 s). Chạy 4 luồng song song: 47/100 test val chạm hạn 100 s (kết quả bị cắt, vẫn hợp lệ). Bench effort 1.0 nên chạy ≤ 3 luồng.
- **Lỗi đã sửa (S3_E002):** mảnh cao > 1500 mm ở hướng 0° được chèn ra ngoài tấm với phạt 0, vòng tách báo thành công, kiểm tra cuối thất bại, lặp tới hạn 100 s (`extra_015_tiny_huge_2`). Bài học: phạt phải bao gồm ràng buộc trong tấm, hoặc mọi vị trí phải được ép vào tấm ngay từ đầu.
- **Giới hạn đo được:** tăng ngân sách giai đoạn 2 gấp 5 (1,2·10⁸ → 6·10⁸, 40 file official chưa dùng) chỉ thêm 7 bộ (+27 → +34). Các biến thể (thu dần dải kiểu sparrow, kiểm poles trước, lần tách ngắn hơn, giữ mảnh dở của lấp rìa, CD 1 mẫu, 16 góc đều) đều nằm trong ±2 bộ trên 40 test: không phân biệt được với nhiễu.
- **Mốc cuối phiên M2 (S3_E002, effort 1.0, seed 1, 3 luồng; đo được):** val **0,8088** (1952 bộ, so S3_E001 +0,0008, 1/99/0: test tăng là test M1 bị cắt khi chạy 4 luồng); hard **0,7588 ĐẠT** (81/81, 0 chạm hạn); holdout **0,8094** (chạy một lần; E010: 0,7729); giờ thật một mình, 10 test chậm nhất: TB 55,5 s, **lớn nhất 72,3 s** (`extra_017_many_vertices_0`).
- **Dùng 2/15 suất;** dừng vì hết ý tưởng có bằng chứng (PROTOCOL mục 8). Chi tiết: `experiments.md` mục "Mốc" (M2) và "Kết luận phiên".

## Hướng tiếp (suy luận, chưa có bằng chứng đo)

- Xoay liên tục cục bộ (±1–5° quanh hướng hiện tại) cho mảnh đang chồng, thay cho tập 8 hướng cố định; 16 góc đều toàn cục thì không giúp.
- Gỡ bớt bộ rồi tách lại cả n+1 (khởi động lại giai đoạn 2 từ bố cục kém đặc hơn) cho test bộ to.
- Điểm xuất phát khác tile cho test có n_ub nhỏ (ví dụ sparrow thuần từ greedy).
- Đưa ràng buộc trong-tấm vào hàm phạt thay vì chỉ kẹp vị trí.
- Không nên: chỉ tăng ngân sách giai đoạn 2, thu dải kiểu sparrow, chỉnh tham số tách nhỏ (đều trong nhiễu).
