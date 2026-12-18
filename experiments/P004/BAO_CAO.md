# P004: model nhỏ chọn cấu hình cho `block_solver`

Ngày 18/12/2026. Máy đo: Intel i5-5257U, 2 nhân / 4 luồng, macOS 12.

## Kết quả chính

**Model đã tích hợp và chạy an toàn, nhưng chưa thấy có ích.** Trên 60 file giữ riêng, bản có model hơn bản không model 3 bộ và chậm hơn khoảng 14 giây mỗi file. Hai cấu hình cố định, không cần model, cho n giống hệt.

| Phương án | Tổng n | File tăng | Giây trung bình |
|---|---|---|---|
| Không model (mặc định 90 s) | 1195 | – | 90,2 |
| Có model | 1198 | 3 | 103,8 (lâu nhất 105,7) |
| Cặp cấu hình cố định | 1198 | 3 | xấp xỉ bản có model |
| Chạy thêm seed | 1195 | 0 | xấp xỉ bản có model |

Mọi bố cục đều hợp lệ (60/60). Khoảng 95% của mức tăng so với bản không model là [0, +7]. Mức này không thể âm, vì chương trình luôn giữ kết quả lớn hơn.

## Cách hoạt động

`solver/block_solver_ml.py` giải một bài như sau:

1. Tính đặc trưng hình học của bài và cho model chọn 2 trong 8 cấu hình.
2. Chạy thử 2 cấu hình đó trong 12 s, mỗi lượt 1 luồng.
3. Chạy `block_solver` mặc định 90 s với mọi luồng, như khi không có model.
4. Giữ kết quả có n cao hơn và kiểm tra bằng checker.

Nếu model hỏng hoặc thiếu file, bước 3 vẫn chạy. Model là LightGBM nhỏ, lưu dạng JSON (`solver/model.json`), nên máy chạy không cần cài LightGBM.

Solver có thêm công tắc `--set ang=2`: mỗi mảnh chỉ dùng thế đứng và bản xoay 180° làm góc gốc. Mặc định là 8 góc như trước.

## Train

- **Nhãn:** 300 file train × 10 lượt × 12 s (8 cấu hình và 2 lượt mặc định), tổng 3000 lượt.
- **Kiểm tra chéo:** so với cặp cố định, model hơn 4 bộ khi chia ngẫu nhiên (khoảng 95% [−7, +15]) và 3 bộ khi chia theo nhóm hình dạng ([−9, +15]).
- **Thử thêm 8 cách train khác** (đổi mục tiêu, thêm đặc trưng, học xếp hạng, ridge, kNN, extra trees): không cách nào hơn rõ khi gặp dạng hình lạ.

## Vì sao không có ích

- Chọn đúng cấu hình cho mọi file cũng chỉ hơn cặp cố định khoảng 37 bộ trên 300 file, tính cả phần may rủi.
- Lượt mặc định 90 s tự tìm ra hầu hết các bộ mà lượt 12 s tìm được.

## Thời điểm n tăng lần cuối

Chạy đủ 100 s trên 40 file `dev`: nếu dừng ở giây 50 thì mất 3 bộ, ở giây 60 mất 2 bộ, ở giây 90 không mất bộ nào. Phép đo này chỉ để tham khảo: từ khoảng file thứ 16 máy bận và có lúc ngủ, nên tổng n chỉ được 823, so với 832 ở P003.

## Độ bền với bài lạ

Cả 45 file trong `dataset/extra` đều hợp lệ khi chạy rút ngắn (effort 0,04). Bảy bài kỳ dị chạy đủ giờ cũng hợp lệ và mất 102–105 s:

| Bài | n | Giây |
|---|---|---|
| `extra_026_single_piece_0` | 1648 | 103,8 |
| `extra_017_many_vertices_0` | 3 | 103,2 |
| `extra_015_tiny_huge_2` | 0 | 102,4 |
| `extra_001_circles_only_1` | 12 | 102,4 |
| `extra_036_needles_2` | 41 | 105,2 |
| `extra_008_concave_0` | 11 | 102,9 |
| `tile_005_all_distinct_1` | 8 | 104,1 |

Ở cả bảy bài, kết quả cuối đều bằng lượt mặc định: lượt thử do model chọn không thêm được bộ nào.

## Hạn chế

- Mỗi cấu hình chỉ chạy 1 seed. Trên 24 file, chỉ đổi seed đã làm tổng n dao động từ 368 đến 373.
- Dữ liệu của BTC không có hình tròn, nên model không học được gì về loại mảnh này.
- Lượt mặc định ở đây là 90 s, không phải 100 s như P003. Hai bản chưa được so trực tiếp.

## Chạy lại

```
make -C solver
python3 solver/block_solver_ml.py input.json output.json
python3 experiments/P004/do_thoi_diem_dung.py --xem
```

Để train lại, mở `config_selector.ipynb` trong môi trường có `numpy pandas scikit-learn lightgbm`. Notebook tự dùng nhãn trong `nhan.csv`, không phải sinh lại.

| File | Nội dung |
|---|---|
| `config_selector.ipynb` | Sinh nhãn, train, đánh giá |
| `nhan.csv` | 3000 lượt chạy dùng làm nhãn |
| `danh_gia.csv` | Kết quả từng file giữ riêng |
| `moc_thoi_gian.jsonl` | Các thời điểm n tăng, đo bằng `do_thoi_diem_dung.py` |

Khai báo AI: mã, notebook và báo cáo này được viết với sự hỗ trợ của Claude Code.
