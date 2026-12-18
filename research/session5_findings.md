# Kiến thức phiên 5 (kết hợp block_solver của anh Nguyễn Gia Bình với S4_E008; 17–18/12/2026), cô đọng

Nguồn đầy đủ: `experiments.md` (phiên 5), `experiments/S5_*`. Mọi số đo seed 1, `--jobs 1` ở e1.0. "Đo được" là số từ `experiments/S5_*`; "suy luận" ghi rõ.

## Chốt phiên 5

- **Bản tốt nhất vẫn là S4_E008** (tag `S4_E008`). 4 thí nghiệm, 0 GIỮ. Holdout/val/hard không chạy (không có bản mới); suất holdout còn nguyên.
- Mã đồng đội đưa vào `solver_cpp/` (nguyên văn từ b9c0bdd, thêm `atomic_write.hpp` để ghi đè file trên Windows). Khai báo trong `DECLARATIONS.md`. Bao combo: `solver_combo/combo.py` (bản song song E001; bản nối tiếp/`--init` ở tag S5_E002, S5_E003).
- Mốc mới `bench/baseline/dev_e1.json` = S4_E008 `--threads 4`, dev e1.0, jobs 1: **0,8102** (39/40 test chạm hạn 100 s, CPU 357 s/test).

## Số đo chính

| Mã | Cấu hình | Tầng | Điểm | Δ [CI95] | T/B/G | Giờ thật TB · max (s) |
|---|---|---|---|---|---|---|
| S5_E001 | ta 2 luồng ∥ block 2 luồng | dev e0.1 | 0,7935 | −0,0003 [−0,0019, +0,0009] | 1/38/1 | 19,2 · 22,3 |
| S5_E002 | ta 4 luồng → block `--init` | dev e0.1 | 0,7963 | +0,0026 [+0,0000, +0,0071] | 2/38/0 | 36,2 · 48,9 |
| S5_E003 | ta 50 s → block `--init` 50 s | dev e1.0 | 0,8175 | +0,0073 [+0,0016, +0,0156] | 9/30/1 | 99,9 · 101,5 |
| S5_E004 | block một mình 100 s | dev e1.0 | 0,8189 | +0,0087 [−0,0001, +0,0195] | 11/23/6 | 100,1 · 100,1 |

## Bài học

1. **e0.1 không đo được block_solver** (đo được): nó chạy theo giờ thật (10 s ở e0.1), còn ta theo lượng việc. So hai solver khác kiểu ngân sách phải ở e1.0, jobs 1.
2. **Ở 100 s, block_solver ≈ ta** (đo được): +0,9 điểm %, CI chạm 0. Thắng ở test bộ vừa (n_ub 8–36: `set_000791`, `000139`, `000900`, `000753`…), thua rải rác (n_ub 17–43).
3. **`--init` từ bố cục của ta vô ích** (đo được): mọi test combo E003 thắng đều là test block_solver một mình cũng thắng; combo chỉ mất nửa giờ của block_solver.
4. **Trần chọn-theo-test** (đo được trên dev, lạc quan vì chọn sau khi biết kết quả): max(ta, block) = 0,8218 (+1,2 điểm %).
5. **Ta bị cắt ở giờ thật** (đo được): 4 luồng trên laptop 4 nhân chạm hạn 100 s ở 39/40 test. Máy chấm nhiều nhân hơn sẽ có lợi cho cả hai.
6. **Đọc mã** (suy luận): ý chính của block_solver (khối tuần hoàn m=1..4 bộ tối ưu bằng tách, init n+1 bằng co giãn x, khởi động lại từ bố cục gần khả thi, chèn mảnh nhỏ sau) trùng phần lớn với ý ta đã thử và thua ở phiên 3–4. Khác biệt có thể là lõi tách C++ nhanh hơn và 720 góc/họ.
7. Lưu ý đo: `cpu_s` của block_solver là giờ thật (`clock()` trên Windows), `deadline_hit` ghi cứng false.

## Hướng còn lại (chưa đo)

- Chọn bản nộp: S4_E008 và block_solver nằm trong khoảng nhiễu của nhau trên dev. Cần val e1.0 4 luồng cho cả hai (≈ 2 × 3 giờ) hoặc thêm seed trước khi chọn; thuộc hướng combo đã hết suất, cần người dùng mở lại.
- Chọn solver theo đặc trưng test (n_ub, per_set): trần +1,2 điểm % trên dev; phải học trên tập khác dev để không quá khớp.
- Nhiều nhân hơn ở máy chấm.
