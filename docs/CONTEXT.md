# CONTEXT rút gọn – IT Hackathon 2026 (ĐH Quốc tế – ĐHQG TP.HCM)

Bản tóm tắt đề thi để bắt đầu nhanh. Bản đầy đủ của BTC: [`De_thi_IT_Hackathon_2026.docx`](De_thi_IT_Hackathon_2026.docx). Khi hai bản khác nhau, đề của BTC là chuẩn.

- Checker, SVG viewer và dataset chính thức: https://it-hackathon-2026.vercel.app/ và https://github.com/miqua2308/ITHackathon.git
- Nhà tài trợ là công ty may mặc nên đề bài là bài toán cắt vải.

## Bài toán

**Nesting 2D / lập sơ đồ cắt vải.** Tấm vải hình chữ nhật L × W cố định: **L = 6000 mm, W = 1500 mm**. Một **bộ** gồm nhiều loại mảnh rập, mỗi loại có `quantity` mảnh. Mỗi mảnh là đa giác đơn (có thể lõm, không lỗ) hoặc hình tròn. Cần xếp được **nhiều bộ hoàn chỉnh nhất** (n lớn nhất) lên một tấm vải.

- `WA = L×W − n × A_bộ` (mm²), `A_bộ` là tổng diện tích các mảnh trong một bộ. WA nhỏ nhất ⇔ n lớn nhất. Tỉ lệ sử dụng = n × A_bộ / (L×W).
- Xếp hạng: WA nhỏ nhất thắng; hai WA chênh < 0,01 mm² coi là bằng nhau, khi đó **chạy nhanh hơn** thắng.

## Ràng buộc đặt mảnh

- Xoay **tự do** (góc bất kỳ), đặt vị trí bất kỳ, **không được lật** (mảnh đối xứng trái/phải là hai loại riêng trong dữ liệu).
- Mảnh nằm trọn trong [0,L]×[0,W]; được chạm mép vải.
- **Khe cắt g = 1 mm**: khoảng cách Euclid nhỏ nhất giữa mọi cặp mảnh (kể cả cùng bộ) ≥ 1 mm. Không áp dụng giữa mảnh và mép vải. Giao, chạm hay nằm trong nhau = khoảng cách 0 = vi phạm. Mảnh nhỏ được nằm trong chỗ lõm của mảnh khác nếu vẫn cách ≥ 1 mm.
- Mỗi bộ phải đủ mọi loại mảnh với đúng `quantity`; bộ thiếu mảnh không được tính. Danh sách rỗng hợp lệ (n = 0).
- Giới hạn: ≤ 30 loại mảnh và ≤ 40 mảnh mỗi bộ; mỗi đa giác 3–256 đỉnh.
- **Thời gian chạy tối đa 2 phút cho mỗi test.** Quá giờ hoặc bố cục không hợp lệ thì test đó tính WA = L×W (mất hết).
- Đề nói "chỉ một vi phạm khe là lời giải bị tính n = 0" nên nên giữ biên an toàn (khe 1,0005–1,001 mm) khi xuất kết quả.

## Định dạng

Input (`vertices` ngược chiều kim đồng hồ, tọa độ riêng của mảnh; `radius` là số nguyên ≥ 1 cho hình tròn):

```json
{"L": 6000, "W": 1500, "pieces": [
  {"id": "R1", "quantity": 2, "vertices": [[0,0],[60,0],[60,80],[0,80]]},
  {"id": "C1", "quantity": 1, "radius": 50}]}
```

Output (`vertices` là vị trí cuối cùng, cùng số lượng và thứ tự đỉnh với input; hình tròn chỉ cần `center`; không cần ghi góc xoay; không nộp ảnh/SVG):

```json
{"placements": [
  {"set_id": 1, "piece_id": "R1", "vertices": [[0,0],[60,0],[60,80],[0,80]]},
  {"set_id": 1, "piece_id": "C1", "center": [260, 50]}
]}
```

## Cách checker chính thức hoạt động

1. Hệ tọa độ: x sang phải theo L, y hướng lên theo W, gốc (0,0) ở góc dưới-trái; góc dương ngược chiều kim đồng hồ.
2. Mỗi mảnh nộp phải là **bản sao cứng** của mảnh gốc (chỉ xoay + dời, không lật, không đổi kích thước); mọi đỉnh lệch bản khớp ≤ ε = 1e-6 mm. Các kiểm tra sau làm trên bản khớp đó.
3. Trong vải: toàn hình trong [−ε, L+ε]×[−ε, W+ε]. Khe cắt: khoảng cách ≥ g − ε với mọi cặp.
4. Số thực double, ε = 1e-6 mm: nên in ≥ 9 chữ số thập phân.
5. Checker chỉ dùng hình học vector chính xác, không dùng ảnh. Bitmap 1 mm/pixel có thể sai quá khe 1 mm nên luôn kiểm lại bằng hình học vector.

## Quy tắc

- Được đổi input sang mọi biểu diễn nội bộ (SVG, lưới ô, đa giác xấp xỉ, Shapely...). Kết quả chính thức chỉ do checker quyết định.
- **Cấm**: nhận diện bộ test (tên file, hash, kích thước) để trả bố cục dựng sẵn; truy cập mạng khi chạy. Bố cục phải tính từ dữ liệu đầu vào.
- Được dùng công cụ AI nhưng phải khai báo trung thực và phải hiểu, giải thích được mã do AI sinh.

## Dữ liệu huấn luyện

1000 file `set_000000.json … set_000999.json` cùng định dạng input. Mảnh là đường viền rập quần thật: 6–16 loại mảnh, 8–40 mảnh mỗi bộ, đa giác 4–96 đỉnh. Bộ test chấm có thể dùng đường viền hoặc khoảng giá trị khác nên solver phải tổng quát hóa, đừng overfit. Xem [`../dataset/README.md`](../dataset/README.md).
