# P003: thử 6 hướng cải thiện và so sánh trên 40 file train

Ngày 17/12/2026. Máy đo: Intel i5-5257U, 2 nhân / 4 luồng, macOS 12.

## Kết quả chính

Trên 40 file train (tầng `dev`), `block_solver` xếp được **832 bộ, bản cũ `periodic_solver` được 819 bộ: hơn 13 bộ (+1,6%)**.

| | Bản cũ | Bản mới |
|---|---|---|
| Tổng số bộ n | 819 | **832** |
| So với tổng cận trên (993) | 82,5% | **83,8%** |
| Bố cục hợp lệ | 40/40 | 40/40 |
| Thời gian trung bình mỗi file | **58,3 s** | 100,2 s |
| Thời gian lâu nhất | 101,8 s | 103,2 s |

- Bản mới tăng ở 14 file, bằng ở 24 file, giảm ở 2 file (`set_000330` và `set_000400`, mỗi file kém 1 bộ). Kiểm định dấu hai phía: p ≈ 0,004, nên mức hơn này khó là do may rủi.
- 40 file này không trùng với 12 file `tune` dùng để chọn cấu hình.
- Mức tăng gồm cả phần do dùng nhiều tài nguyên hơn: bản cũ chạy 1 luồng và dừng khi hết hạn mức công việc, bản mới dùng 4 luồng và chạy đủ 100 s. Chưa tách riêng hai phần này.

| Cỡ bài (cận trên) | Số file | Cũ | Mới | Tăng / giảm |
|---|---|---|---|---|
| Tối đa 15 bộ | 10 | 92 | 93 | 1 / 0 |
| 16 đến 25 bộ | 10 | 153 | 158 | 5 / 0 |
| Từ 26 bộ | 20 | 574 | 581 | 8 / 2 |

## Từng hướng đã thử

"Tắt đi" nghĩa là bỏ đúng một thành phần, giữ nguyên phần còn lại. Phép đo: 12 file `tune`, 50 s mỗi file, seed 1; cấu hình mặc định đạt 218 bộ. Mọi bố cục đều hợp lệ.

| Hướng | Đã làm | Số đo | Kết luận |
|---|---|---|---|
| 1. Cận trên n_max | Nới mỗi mảnh 0,5 mm để tính cả khe, chia diện tích tấm 6001×1501 | Tổng cận trên 993 trên 40 file | Dùng để biết còn cách bao xa; không tự làm tăng n |
| 2. Khối lặp nhiều bộ, ép chặt | Khối 1 đến 4 bộ lặp tuần hoàn theo x, ép trực tiếp chu kỳ | Tắt khối: 215 (kém ở 3 file, không hơn file nào) | **Có ích** |
| 2b. Ghép cặp mảnh xoay 180° | Khởi tạo khối bằng các cặp 180° | Tắt: vẫn 218; mật độ khối 0,8193 so với 0,8241 khi bật | Khối chặt hơn một chút, chưa đổi thành thêm bộ |
| 3. Lát gạch so le, quét góc nghiêng | Lệch nửa chiều cao giữa các cột, quét góc của khối | Bật: 219, nhưng bố cục kiểu gạch không lần nào vượt kết quả cuối | Không thấy lợi, để tắt |
| 4. Nhắm n+1 bằng `separate()` | Xếp chồng n+1 bộ rồi gỡ chồng lấn | Là bước cho ra kết quả cuối ở một số lượt; chưa có phép đo tắt riêng | Giữ, chưa định lượng được |
| 5. Nhét mảnh nhỏ vào khe sau cùng | Xếp mảnh lớn trước, mảnh nhỏ vào khe | Tắt: 220. Đo lại trên 13 lượt seed khác: bằng nhau 286 | Không thấy lợi |
| 6. Chạy song song, dùng hết giờ | 4 luồng chạy nhiều cấu hình, lấy n lớn nhất | 1 luồng: 216 (kém ở 2 file, không hơn file nào) | **Có ích** |

Chênh lệch 1 đến 3 bộ trong bảng này nằm trong mức dao động giữa các seed. Hướng 2 và 6 được xem là có ích vì số đo nghiêng hẳn về một phía và mật độ khối cũng tăng theo, nhưng mẫu chỉ có 12 file, 1 seed. Lượt đo lại bằng seed khác (6 file, seed 2 đến 4) dừng sớm ở khoảng 78/108 lượt và không phân biệt được các cấu hình nhỏ còn lại.

## Hạn chế và rủi ro

1. **Thua khi hòa.** Theo đề, nếu WA bằng nhau thì bài chạy nhanh hơn thắng. Bản mới luôn chạy đủ khoảng 100 s, nên ở 24 file hòa nó đều chậm hơn bản cũ.
2. **Phụ thuộc máy chấm.** Bản mới cần nhiều luồng để đạt mức này. Makefile dùng `-march=native`, nên phải biên dịch ngay trên máy chấm; chép file chạy sang CPU khác có thể không chạy được.
3. **Mỗi file chỉ chạy 1 seed**, nên kết quả từng file có thể lệch 1 bộ khi đổi seed. Nên đọc theo tổng, không theo từng file.
4. Mới chạy 40 trên 1000 file train. Chạy hết bản mới cần khoảng 28 giờ.
5. Cận trên chỉ tính theo diện tích nên thường không thể đạt tới. 83,8% không có nghĩa là còn 16,2% để lấy.

Về độ bền: 81/81 test khó (tầng `hard`, effort 0,1) cho bố cục hợp lệ.

## Đề xuất

1. Dùng `block_solver` để nộp, vì số bộ được xét trước thời gian.
2. Làm tiếp phần dừng sớm khi lâu không cải thiện, để bớt thua ở các bài hòa. Cần đo để chắc rằng không mất bộ nào.
3. Hỏi BTC số nhân CPU và cách biên dịch trên máy chấm.

## Chi tiết 40 file

| File | Cận trên | Cũ | Mới | Chênh | Cũ (s) | Mới (s) |
|---|---|---|---|---|---|---|
| set_000000 | 35 | 30 | 30 | 0 | 53 | 100 |
| set_000004 | 17 | 13 | 13 | 0 | 57 | 100 |
| set_000015 | 12 | 10 | 10 | 0 | 58 | 100 |
| set_000061 | 16 | 13 | 13 | 0 | 51 | 100 |
| set_000096 | 7 | 6 | 6 | 0 | 84 | 100 |
| set_000107 | 37 | 30 | 31 | +1 | 48 | 100 |
| set_000136 | 34 | 28 | 29 | +1 | 52 | 100 |
| set_000139 | 16 | 13 | 14 | +1 | 48 | 100 |
| set_000158 | 34 | 27 | 29 | +2 | 52 | 100 |
| set_000207 | 23 | 18 | 19 | +1 | 57 | 100 |
| set_000250 | 41 | 35 | 35 | 0 | 58 | 100 |
| set_000251 | 30 | 25 | 25 | 0 | 58 | 100 |
| set_000253 | 28 | 22 | 23 | +1 | 56 | 100 |
| set_000260 | 31 | 25 | 26 | +1 | 51 | 100 |
| set_000284 | 28 | 22 | 23 | +1 | 51 | 100 |
| set_000297 | 21 | 17 | 17 | 0 | 49 | 100 |
| set_000330 | 35 | 30 | 29 | -1 | 55 | 100 |
| set_000341 | 10 | 8 | 8 | 0 | 70 | 101 |
| set_000350 | 11 | 9 | 9 | 0 | 53 | 100 |
| set_000352 | 42 | 34 | 34 | 0 | 62 | 100 |
| set_000362 | 11 | 9 | 9 | 0 | 55 | 100 |
| set_000376 | 43 | 37 | 38 | +1 | 102 | 103 |
| set_000400 | 36 | 30 | 29 | -1 | 62 | 100 |
| set_000405 | 15 | 13 | 13 | 0 | 51 | 100 |
| set_000638 | 21 | 17 | 18 | +1 | 55 | 100 |
| set_000664 | 16 | 13 | 13 | 0 | 52 | 100 |
| set_000678 | 43 | 34 | 34 | 0 | 58 | 100 |
| set_000681 | 32 | 26 | 27 | +1 | 57 | 100 |
| set_000707 | 39 | 35 | 35 | 0 | 100 | 100 |
| set_000711 | 32 | 27 | 27 | 0 | 55 | 100 |
| set_000746 | 36 | 30 | 30 | 0 | 54 | 100 |
| set_000753 | 27 | 23 | 23 | 0 | 50 | 100 |
| set_000791 | 8 | 7 | 7 | 0 | 52 | 100 |
| set_000869 | 29 | 24 | 24 | 0 | 62 | 100 |
| set_000876 | 15 | 13 | 13 | 0 | 64 | 100 |
| set_000900 | 20 | 16 | 17 | +1 | 55 | 100 |
| set_000912 | 13 | 10 | 10 | 0 | 50 | 100 |
| set_000943 | 19 | 16 | 16 | 0 | 55 | 100 |
| set_000961 | 21 | 17 | 18 | +1 | 50 | 100 |
| set_000968 | 9 | 7 | 8 | +1 | 72 | 100 |

## Chạy lại

```
make -C solver
python3 tools/run_case.py dataset/official/train/set_000002.json --svg
```

Bản cũ và script so sánh `tools/so_sanh.py` nằm ở tag `P002-ban-cu`. Số liệu gốc: `so_sanh_dev.json`, `ablation.json`, `ablation_seeds.json` trong cùng thư mục. Hai bản được chạy ở effort 1, seed 1, hạn nội bộ 100 s, chấm bằng `checker/checker.py`.

Khai báo AI: `block_solver`, các script đo và báo cáo này được viết với sự hỗ trợ của Claude Code.
