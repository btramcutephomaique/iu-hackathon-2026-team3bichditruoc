# Thuật toán: sparrow theo khối + khối tuần hoàn (E18)

Tài liệu mô tả thuật toán của `solver/py/sparrow_block5.py`, kèm bản vá sparrow ở `solver/patches/`. Đây là cấu hình tốt nhất đo được trên dev40 của nhóm: **853 bộ, vải dùng trung bình 82,15%, tối đa 100 s/file, 0/40 lỗi** theo `checker/checker.py` ở chế độ strict.

Quy ước ghi chú: **(a)** là đề bài hoặc tài liệu nói vậy, **(b)** là số đo được, **(c)** là nhận định chưa kiểm chứng.

---

## 1. Bài toán

**(a) Đề bài:**
- Vải dài L = 6000 mm, rộng W = 1500 mm.
- Một bộ gồm `quantity` mảnh của mỗi loại `pieces[k]`.
- Cần xếp nhiều **bộ đầy đủ** nhất (n). Các mảnh không chồng nhau và cách nhau ≥ 1 mm.
- Mảnh được xoay tự do nhưng không được lật.
- Thời gian 120 s mỗi test.

Ký hiệu dùng trong tài liệu:
- A: diện tích một bộ.
- n_ub = ⌊L·W / A⌋: cận trên thô.
- n_gap = ⌊(L+1)(W+1) / A_nở⌋: cận trên có tính khe, trong đó A_nở là diện tích mảnh sau khi nới 0,5 mm (`solver/py/ub_gap.py`).

**Engine:** sparrow ([arXiv 2509.13329](https://arxiv.org/abs/2509.13329), MIT) chạy trên jagua-rs ([arXiv 2508.08341](https://arxiv.org/abs/2508.08341), MPL-2.0). sparrow giải bài **strip packing**: xếp hết một danh sách mảnh vào dải có chiều cao cố định sao cho **chiều dài dải nhỏ nhất**. Bài của mình lại là **max-n**, nên cần một lớp bọc bên ngoài để chuyển đổi.

## 2. Ý tưởng chính

1. **Giải một khối nhỏ rồi lát.** Thay vì để sparrow xếp cả n bộ cùng lúc (khoảng 900 mảnh, không kịp trong 2 phút), ta giải một **khối** gồm m ∈ {1, 2, 3} bộ, rồi lặp khối đó dọc vải. Khối nhỏ hội tụ nhanh hơn nhiều.
2. **Dùng hết thời gian để nén khối.** Khối được lặp 12–30 lần, nên làm khối ngắn đi 1 mm là tiết kiệm được 12–30 mm vải.
   - **(b)** Ví dụ file 352: thêm được 1 bộ cần khối 3 bộ ngắn đi khoảng 1,5%.
   - **(b)** Hai seed khác nhau của sparrow cho kết quả lệch nhau tới 1,6%. Vì vậy ta chạy **nhiều lượt song song** và lấy khối tốt nhất.
3. **Khối tuần hoàn.** Mép trái và mép phải của khối thường là "tường" thẳng, nên mảnh không cài được vào khối kế bên. Bản vá cho sparrow coi mép phải dính liền mép trái (như mặt trụ). Nhờ vậy mảnh được phép vắt qua chỗ nối và cài răng lược với bản sao kế tiếp.

## 3. Luồng chạy (mỗi file, ngân sách B = 105 s)

```
T0 = now; DEAD = T0 + B - 6                 # dừng sparrow sớm 6 s để kịp ghép + kiểm + ghi file
khởi chạy song song: Rust BLF (cấu hình nhanh, nice 10) → nghiệm dự phòng
LANES = max(2, min(8, số_lõi // 2))        # mỗi lượt là 1 thread, gọi sparrow --workers 2
mỗi lượt li (song song, seed khác nhau):
    # (1) screen
    for m in 1, 2, 3:  sparrow(khối m bộ, 10 s) → lời giải có tường, chiều dài P_m
    # (2) nén có tường: 50% thời gian còn lại
    lặp: m* = argmin_m (P_m − khe)/m;  sparrow(warm start từ lời giải m*, ≤ 25 s)
    # (3) nén tuần hoàn: 50% còn lại
    đổi lời giải m* thành khối tuần hoàn (mục 5), rồi lặp sparrow tuần hoàn (warm start, ≤ 25 s)
    sau mỗi lần: quét cửa sổ (mục 6) → n_tuần_hoàn
gộp: mỗi cỡ m lấy khối có tường ngắn nhất qua mọi lượt → tiling trộn cỡ (mục 4) → n_có_tường
kết quả = max(n_có_tường, n_tuần_hoàn, n_Rust); mọi ứng viên đều được kiểm bằng checker Rust
```

**Warm start:** sparrow nhận file `final_*.json` (gồm cả instance và solution) làm điểm bắt đầu qua `-i`.
- **(b)** Chạy 18 s rồi warm start thêm 22 s cho kết quả ngang một lần chạy 40 s liền: 475,7 so với 475,5 mm. Nhờ vậy có thể cắt thời gian thành nhiều đoạn và lưu lời giải sau mỗi đoạn.

## 4. Khối có tường và tiling trộn cỡ

**Bẫy hình học 1:** `min_item_separation = s` trong jagua-rs làm hai việc cùng lúc:
- nới mỗi mảnh thêm s/2,
- thu dải vào s/2 ở mỗi mép.

Vì vậy mảnh luôn cách **mép dải** ≥ s. Cách xử lý:
- Đặt chiều cao dải H = W + 2s − 0,002.
- Sau khi giải, dịch toạ độ đi −(s − 0,001).

**Bẫy 2:** toạ độ và góc trong jagua-rs là `f32`, sai số khoảng 0,0005 mm quanh x ≈ 6000. Vì vậy chọn s = **1,002** mm. Khi xuất kết quả, phép biến đổi được áp lại bằng `f64` lên các đỉnh gốc.

**Khoảng cách giữa các khối:** khối có chiều dài P chứa các mảnh trong khoảng [s, P − s]. Lặp khối với bước P − s thì hai bản sao liền kề cách nhau đúng s.

**Tiling trộn cỡ:** chọn số khối c_m ≥ 0 của từng cỡ m sao cho

  tối đa Σ c_m·m   với ràng buộc   Σ c_m·(P_m − s) ≤ L + s.

Bài này được giải bằng duyệt vét (chỉ có 3 cỡ). Khối lớn đặt trước, khối nhỏ đặt cuối vải.

## 5. Khối tuần hoàn (bản vá sparrow)

Bản vá chỉ bật khi có biến môi trường `SPARROW_PERIODIC=<ext>`, được viết trong `src/periodic.rs` của sparrow.

- **Hình học:**
  - Dải rộng W_d = S + ext. Chu kỳ (bước lát) là S = (W_d − s/2) − ext. Trong code: `outer_cd.bbox.x_max − ext`.
  - Mảnh được phép nằm trong [0, S + ext]. Phần [S, S + ext] là **vùng vắt**: mảnh ở đây trùng vị trí với phần đầu của bản sao kế tiếp.
- **Kiểm va chạm** (`eval/sep_evaluator.rs` và `quantify/tracker.rs`):
  - Mỗi lần đánh giá một vị trí của mảnh i, ngoài truy vấn thường còn truy vấn thêm **i dịch +S** và **i dịch −S**, bỏ qua mép dải (lọc `NoExterior`).
  - Lý do: overlap(i + S, j) = overlap(i, j − S), nên không cần đặt "bản sao ma" của j vào cấu trúc dữ liệu.
  - Loss của va chạm qua chỗ nối được cộng vào cặp (i, j) và dùng chung trọng số GLS của sparrow.
- **Mảnh dài hơn chu kỳ:** nếu bề ngang mảnh > S thì mảnh có thể đè lên chính bản sao của nó, nên bị phạt như va chạm với mép.
  - Lỗi này lộ ra ở lần thử đầu: khối 2 bộ báo 144,7 mm/bộ (mật độ 94%), nhưng checker phát hiện chồng lấn.
- **Khởi tạo:** luôn **bắt đầu từ khối có tường** tốt nhất, với W_d = P − s/2 + ext + 0,002. Khi đó S = P − s + 0,002, tức đúng bằng tiling có tường cộng 0,002 mm, nên lời giải khả thi ngay từ đầu. Sau đó sparrow chỉ có thể nén thêm.
  - **(b)** Chạy tuần hoàn từ đầu 40 s cho 160,5 mm/bộ, kém bản có tường (158,2).
  - Bản vá cũng xử lý trường hợp khởi tạo bằng LBF: nới dải thêm ext sau bước LBF.
- **Khám phá (exploration):** khi bật chế độ tuần hoàn (hoặc `SPARROW_STOP_FIRST`), lần đầu tiên tách hết chồng lấn ở chiều dài ban đầu cũng được ghi nhận là lời giải khả thi. Lý do: lời giải khởi tạo có thể chưa khả thi.
- **Tham số:** ext = max(20 mm, 0,1·(P − s)).
  - **(b)** Đo trên 352 (khối 3 bộ dài 474,5 mm, nén thêm 30 s):
    - khối có tường: ngắn thêm 0,27%;
    - tuần hoàn ext 20: 0,31%;
    - tuần hoàn ext 40: **0,86%**;
    - tuần hoàn ext 100: 0,48%.

## 6. Cắt cửa sổ 6000 mm từ dải tuần hoàn (`solver/py/periodic_lib.py: best_window`)

Từ một chu kỳ (các mảnh p với khoảng x là [lo_p, hi_p]), ta dựng dải vô hạn gồm các bản sao p + k·S. Với mỗi điểm cắt a ∈ [0, S) (bước 0,25 mm):

  giữ mảnh nếu lo_p + kS − a ≥ ε  và  hi_p + kS − a ≤ L − ε
  n(a) = min_k ⌊ số mảnh loại k được giữ / quantity_k ⌋

Chọn a có n(a) lớn nhất. Sau đó lấy đúng n·quantity_k mảnh mỗi loại và gán `set_id` theo thứ tự.
- Cách này tự xử lý hai đầu cuộn: mảnh vắt ở đầu bị bỏ, phần dư ở cuối được tận dụng nếu đủ một bộ.
- Chạy bằng numpy, mất khoảng 0,01–0,03 s.

## 7. Kiểm tra và an toàn

- **Kiểm mọi ứng viên trước khi ghi ra:** checker Rust (`nesting check`) kiểm bằng vector chính xác. Mảnh phải là bản sao cứng của hình gốc và không bị lật, nằm trong vải, đủ bộ, và mọi cặp mảnh cách nhau ≥ 1 mm.
  - **(b)** Checker Rust khớp `checker.py` của nhóm 231/231 trường hợp.
- **Nghiệm dự phòng:** nghiệm Rust BLF luôn có sẵn. Nếu sparrow lỗi hoặc hết giờ thì vẫn có file hợp lệ.
- **Thời gian:** sparrow phải dừng trước T0 + B − 6 s. Nếu một tiến trình sparrow chạy quá `tl + 10` s (bản tuần hoàn là `tl + 15` s) thì bị kill.

## 8. Kết quả (dev40 của nhóm, máy 4 lõi)

| Cấu hình | Tổng bộ | Vải dùng TB | Ghi chú |
|---|---|---|---|
| P003 `block_solver` (nhóm) | 832 | 80,19% | đối chiếu |
| E14: 1 lượt, dùng hết thời gian | 843 | 80,96% | |
| E16: 2 lượt song song | 850 | 81,62% | |
| **E18: + khối tuần hoàn** | **853** | **82,15%** | tuần hoàn thắng ở 8 file, ví dụ 943: 17 so với 16, 746: 31 so với 30 |
| E19: + đuôi khối có tường | 852 | 81,86% | |
| E20: lượt chuyên vai | 851 | 81,73% | |

**Đọc số liệu cho đúng:**
- **(b)** Kết quả dao động giữa các lần chạy khoảng ±3 bộ. Lấy kết quả tốt nhất ở từng file qua 4 lần chạy (E16, E18, E19, E20) được 858 bộ.
- **(c)** Vì vậy khoảng chênh giữa E18, E19 và E20 chưa có ý nghĩa thống kê. Muốn khẳng định cần chạy lặp mỗi cấu hình.

## 9. Hướng đã thử và bỏ

- **(b) Dig + fill kiểu Shadoks (E15):** thả thêm 1 bộ vào layout rồi để separator đẩy mảnh cũ ra.
  - Thử cả cuộn, cửa sổ cuối, và chèn từng mảnh: tất cả đều kẹt.
  - Ví dụ, mảnh lớn nhất của file 352 không chèn được.
- **(b) Gom các khối cuối rồi xếp lại n+1 bộ:** còn thiếu 3–4% chiều dài.
- **(b) Khối lớn hơn (4 hoặc 6 bộ) cùng thời gian:** không chặt hơn khối 3 bộ.
- **(b) Dừng sớm khi chạm n_gap:** không file nào trong dev40 chạm cận trên, nên bỏ qua.

## 10. Giới hạn và việc còn mở

- **(c) Số lõi máy chấm:** chưa biết. Nếu ít hơn 4 lõi thì 2 lượt song song sẽ chậm hơn mức đã đo.
- **Thời gian:** ngân sách 105 s vượt hạn nội bộ ~90 s của repo. Lâm đã đồng ý dùng gần sát 120 s. Có thể đổi bằng `BUDGET`.
- **Hình tròn:** được thay bằng đa giác 48 cạnh ngoại tiếp. Train không có hình tròn, nên chưa được kiểm trên dev40.
- **(c) Việc nên làm tiếp:**
  - Chạy lặp 2–3 lần mỗi cấu hình để đo nhiễu.
  - Nhắm thẳng vào chiều dài cần cho n+1 thay vì nén tới đâu hay tới đó.
  - Chỉnh tham số sparrow cho mức 100 s.
