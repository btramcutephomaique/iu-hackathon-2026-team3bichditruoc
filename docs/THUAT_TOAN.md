# Thuật toán của `block_solver`

Tài liệu này giải thích cách solver đang dùng để nộp tìm ra bố cục, và lý do của từng bước. Đề bài và ràng buộc xem ở [`CONTEXT.md`](CONTEXT.md); số đo xem ở [báo cáo P003](../experiments/P003/BAO_CAO.md).

## Tóm tắt

Solver xếp thật chặt một **khối** nhỏ gồm 1 đến 4 bộ, lặp khối đó dọc theo tấm vải, rồi tìm cách nhét thêm từng bộ một. Nhiều luồng thử song song cho đến khi hết giờ, và bố cục nhiều bộ nhất được giữ lại.

Đây là **metaheuristic**: lời giải được kiểm tra hợp lệ, nhưng không được chứng minh là tối ưu. Solver không dùng machine learning.

```mermaid
flowchart TD
    A[Đọc input, đơn giản hóa mảnh] --> B[Bước 1: lời giải khởi đầu]
    A --> C[Bước 2: nén khối tuần hoàn]
    C --> D[Bước 3: lát khối lên tấm vải]
    B --> K[(Bố cục tốt nhất: n bộ)]
    D --> K
    K --> E[Bước 4: thử n+1 bộ]
    C --> E
    E -->|gỡ hết chồng lấn| K
    E -->|chưa gỡ hết| E
    K --> F[Hết giờ hoặc chạm cận trên: dừng]
```

Bố cục chỉ được ghi ra file sau khi qua bước kiểm tra cuối (xem mục "Vì sao bố cục hợp lệ").

## Vì sao dùng khối lặp

Một tấm vải có thể chứa hàng trăm mảnh, nhưng chúng chỉ là một bộ được lặp lại nhiều lần. Xếp chặt 1 đến 4 bộ dễ hơn nhiều so với xếp cả tấm cùng lúc.

Khối được nén trong miền **tuần hoàn theo x**: mảnh đi ra ở mép phải thì đi vào lại ở mép trái. Nhờ vậy:

- hai khối cạnh nhau lồng vào nhau được, không có đường biên thẳng giữa chúng;
- đại lượng được tối ưu là **chu kỳ P**, tức chiều dài vải mà mỗi lần lặp thật sự tốn.

Khối tốt là khối có P/m nhỏ, với m là số bộ trong khối.

## Các bước

Thời gian dưới đây ứng với cấu hình mặc định: hạn nội bộ 100 s, 4 luồng.

### Chuẩn bị

Với mỗi loại mảnh, solver tính sẵn:

- **Đa giác đơn giản hóa** ít đỉnh hơn, luôn bao trùm mảnh gốc. Nếu hình đơn giản không vi phạm khe thì mảnh gốc cũng không vi phạm.
- **Tối đa 8 hình tròn nội tiếp**, gọi là các cực, dùng để ước lượng nhanh mức chồng lấn.
- **Bảng góc xoay** bước 0,5°, tính từ hai mốc: hướng gốc của mảnh, và hướng làm hộp bao của mảnh nhỏ nhất. Tổng cộng 1440 góc mỗi loại. Hình của một góc chỉ được dựng khi cần đến.

Solver cũng tính cận trên của n theo diện tích để biết khi nào có thể dừng.

### Bước 1: Lời giải khởi đầu (luồng 0, khoảng 4 s)

Thuật toán của bản cũ chạy với 4% khối lượng công việc để sớm có một bố cục hợp lệ. Nó xếp tham lam, nén dải, lát khối (kể cả xen kẽ khối xoay 180°), dồn trái rồi lấp phần vải dư. Log gọi bước này là `legacy`.

### Bước 2: Nén khối tuần hoàn (đến khoảng giây 40)

Mỗi luồng làm hai lượt, mỗi lượt một khối. Với 4 luồng, cỡ khối m là 2, 4, 3, 2 rồi 4, 3, 1, 2.

1. Đặt mảnh từ lớn đến nhỏ vào miền có chu kỳ P khá rộng. Một nửa số khối chẵn đặt mảnh theo **cặp xoay 180°** đã ghép chặt sẵn.
2. Gỡ chồng lấn. Nếu không gỡ được thì nới P thêm 5% và làm lại.
3. Khi đã hợp lệ, thu P lại (tối đa 2% mỗi lần) rồi gỡ chồng lấn tiếp.
4. Nếu thất bại, giảm mức thu. Từ lần thất bại thứ hai liên tiếp, đổi chỗ vài mảnh lớn để thoát khỏi cách xếp đang kẹt.

### Bước 3: Lát khối lên tấm vải

Khối được lặp lại theo x với khoảng cách P. Solver thử 60 điểm bắt đầu khác nhau, bỏ những mảnh bị mép vải cắt, và chọn điểm cho nhiều bộ đủ nhất.

### Bước 4: Thử thêm một bộ (thời gian còn lại)

Khi đang có n bộ, mọi luồng cùng nhắm n+1. Mỗi lượt thử:

1. **Chọn điểm xuất phát**, một trong ba loại:
   - một trong các khối tốt nhất, co giãn theo x để n+1 bộ vừa chiều dài tấm;
   - bố cục n bộ hiện tại, chèn thêm mảnh của một bộ;
   - một trong 4 lần thử trước còn ít chồng lấn nhất, có thể đổi chỗ vài mảnh lớn. Loại này được ưu tiên với xác suất 70% sau lượt đầu, nếu có sẵn.
2. **Gỡ chồng lấn** trên cả tấm. Khoảng một nửa số lượt không xuất phát từ lần thử cũ sẽ xếp mảnh lớn trước, rồi mới chèn mảnh nhỏ.
3. Nếu gỡ hết, n tăng lên 1 và các luồng chuyển sang mục tiêu mới. Nếu không, thử điểm xuất phát khác.

## Trái tim của solver: gỡ chồng lấn

Bước 2 và bước 4 dùng chung hàm `separate()`. Đây là **guided local search** theo hướng của Sparrow (Gardeyn và cộng sự, 2025). Ý tưởng là cho phép các mảnh tạm chồng lên nhau, rồi dời dần từng mảnh cho đến khi hết vi phạm.

**Hàm phạt.** Mỗi cặp mảnh vi phạm khe có một mức phạt. Các cực lún vào nhau càng sâu thì phạt càng lớn, và mảnh lớn bị phạt nặng hơn mảnh nhỏ. Tổng có trọng số là:

$$F = \sum_{(i,j)\ \text{vi phạm}} w_{ij} \cdot \text{phạt}(i,j)$$

Các cực chỉ dùng để đo *mức độ* chồng lấn. Việc hai mảnh *có* vi phạm hay không được xác định bằng khoảng cách giữa các cạnh đa giác, trừ khi hai cực đã quá gần nhau thì kết luận được ngay.

**Mỗi lượt quét:**

1. Lấy các mảnh đang vi phạm, theo thứ tự ngẫu nhiên.
2. Với từng mảnh, thử khoảng 40 vị trí bất kỳ và 25 vị trí quanh chỗ cũ, kèm các góc xoay khác nhau.
3. Lấy 3 vị trí tốt nhất, tinh chỉnh từng chút theo x, y, đường chéo và góc xoay.
4. Chuyển mảnh đến chỗ tốt nhất nếu mức phạt không tăng.
5. Cập nhật trọng số: cặp còn vi phạm được nhân khoảng 1,2 đến 2 lần, các cặp khác giảm dần về 1.

**Vì sao cần trọng số.** Nếu chỉ giảm tổng chồng lấn, quá trình dễ kẹt ở chỗ dời mảnh nào cũng tệ hơn. Khi một cặp vi phạm mãi, trọng số của nó tăng đến lúc việc tách cặp đó ra có lợi, dù tạm thời gây chồng lấn ở nơi khác.

Hàm dừng khi hết vi phạm, hết giờ, hoặc nhiều lượt liền không tiến bộ. Ở bước 4, nó cũng dừng khi luồng khác đã đạt mục tiêu.

**Chọn góc xoay.** Khi thử vị trí bất kỳ, khoảng 70% số lần dùng 8 hướng cơ sở (hai mốc, mỗi mốc 4 hướng vuông góc), 30% dùng góc ngẫu nhiên trong bảng. Khi thử quanh chỗ cũ, solver chủ yếu giữ góc, lệch vài độ hoặc xoay 180°. Solver không lật mảnh.

## Vì sao bố cục hợp lệ

- Khi tìm kiếm, solver giữ khe 1,0005 mm thay vì 1 mm để chừa chỗ cho sai số làm tròn.
- Trước khi ghi file, mọi mảnh được dựng lại từ **đa giác gốc**. Solver kiểm tra mảnh nằm trong tấm và khe giữa các mảnh ít nhất 1,0002 mm.
- Bố cục không qua kiểm tra thì bị bỏ. Bố cục tốt hơn được ghi vào file tạm rồi mới đổi tên, nên file kết quả không bị ghi dở.
- `checker/checker.py` chấm lại độc lập khi đo. Cả 40 file `dev` và 81 test khó đều hợp lệ.

## Ví dụ

`set_000447`, hạn 50 s, seed 1, cận trên 36 bộ:

| Thời điểm | Số bộ | Nhờ bước |
|---|---|---|
| 4,2 s | 27 | 1: lời giải khởi đầu |
| 10,1 s | 29 | 3: lát khối m = 2 |
| 10,1 s | 30 | 3: lát khối m = 3 |

Sau đó bước 4 thử 31 bộ đến hết giờ nhưng không thành công.

Trên 12 file `tune` (cùng hạn 50 s), kết quả cuối đến từ bước 1 ở 5 file, bước 3 ở 5 file và bước 4 ở 2 file. Với 5 file đầu, các bước sau không tìm được thêm bộ nào.

## Giới hạn

- **Không chứng minh tối ưu.** Không tìm được n+1 không có nghĩa là n+1 bất khả thi. Chỉ khi n chạm cận trên mới chắc chắn tối ưu, và chưa file `dev` nào đạt điều này.
- **Kết quả có thể thay đổi** theo seed, tốc độ máy và số luồng, kể cả khi chạy lại cùng seed, vì solver dừng theo đồng hồ và các luồng chia sẻ kết quả.
- **Thường dùng hết 100 s**, vì solver chỉ dừng sớm trong vài trường hợp như khi chạm cận trên. Đây là bất lợi khi hai đội bằng WA và phải so thời gian.
- **Khối lặp không phải lúc nào cũng hợp.** Khi mảnh lớn và n nhỏ, phần vải thừa ở hai đầu chiếm tỉ lệ đáng kể.

## Đọc mã ở đâu

| Nội dung | File | Hàm |
|---|---|---|
| Điều phối các bước, đa luồng | `solver/block_solver.cpp` | `worker` |
| Nén khối | `solver/block_solver.cpp` | `seed_items`, `optimize_block` |
| Lát khối | `solver/block_solver.cpp` | `tile`, `offer_tiles` |
| Thử n+1 bộ | `solver/block_solver.cpp` | `init_from_block`, `attempt` |
| Kiểm tra cuối và ghi file | `solver/block_solver.cpp` | `offer`, `valid`, `write` |
| Gỡ chồng lấn | `solver/engine.hpp` | `separate`, `move_item`, `update_weights` |
| Hàm phạt, kiểm tra khe | `solver/engine.hpp` | `pole_loss`, `too_close` |
| Lời giải khởi đầu | `solver/seed_solver.hpp`, `solver/sparrow.hpp` | `solve_all` |

Các thành phần có thể bật tắt bằng `--set khoá=giá_trị`; danh sách nằm ở đầu `block_solver.cpp`. Kiểu lát gạch so le (`brick`) có trong mã nhưng mặc định tắt vì chưa thấy lợi.

Khai báo AI: solver và tài liệu này được viết với sự hỗ trợ của Claude Code.
