# Lịch sử và thuật toán của từng nhánh

Tài liệu này cho biết mỗi nhánh trong repo đã thử gì, solver của nhánh hoạt động ra sao và đạt kết quả thế nào. Cập nhật ngày 18/12/2026.

Nhánh `main` không có solver, chỉ có đề bài, checker và dữ liệu. Đề bài và các ràng buộc nằm ở [`docs/CONTEXT.md`](docs/CONTEXT.md).

## Tóm tắt

| Nhánh | Ngày | Ngôn ngữ | Ý tưởng chính | Bản tốt nhất |
|---|---|---|---|---|
| [`research/e001-e006-target-blf`](../../tree/research/e001-e006-target-blf) | 14–15/12 | Python | Xếp tham lam từng mảnh vào chỗ trái nhất | E006 |
| [`research/s2-rust-tile`](../../tree/research/s2-rust-tile) | 15/12 | Rust | Xếp chặt một khối nhỏ rồi lát khối đó lên tấm vải | E010 |
| [`research/s3-hybrid`](../../tree/research/s3-hybrid) | 15–16/12 | Rust | Lát khối, sau đó ép thêm bộ bằng cách gỡ chồng lấn | S3_E002 |
| [`research/s4-hybrid`](../../tree/research/s4-hybrid) | 16–17/12 | Rust | Như phiên 3, thêm bước nén cột tuần hoàn và chạy đa luồng | S4_E008 |
| [`experiment/periodic-block-compression`](../../tree/experiment/periodic-block-compression) | 17/12 | C++ | Nén khối 1–4 bộ, lát xen kẽ khối xoay 180°, rồi nén cả tấm | P002 (bản đầu) |

Nhánh `experiment/periodic-block-compression` và bản `-v2` được tính là một. Tài liệu này chỉ giải thích **bản đầu tiên** của nhánh đó; bản hiện tại sẽ được bổ sung sau.

## Các nhánh nối với nhau thế nào

```mermaid
flowchart LR
    A[Phiên 1: Python<br/>e001-e006-target-blf] -->|"viết lại bằng Rust, đổi hướng"| B[Phiên 2: lát khối<br/>s2-rust-tile]
    B -->|"thêm gỡ chồng lấn"| C[Phiên 3<br/>s3-hybrid]
    C -->|"thêm nén cột, đa luồng"| D[Phiên 4<br/>s4-hybrid]
    M[main] -->|"viết mới bằng C++"| E[periodic-block-compression]
```

Phiên 2, 3 và 4 nối tiếp nhau, mỗi phiên bắt đầu từ bản tốt nhất của phiên trước. Nhánh C++ tách riêng từ `main`.

## Kết quả trên cùng 40 file

Số liệu lấy từ file kết quả lưu trong từng nhánh, đo trên tập `dev` (40 file của BTC). Mọi bố cục đều hợp lệ theo checker của nhóm.

| Bản | Tổng số bộ n | Điểm dev |
|---|---|---|
| Phiên 1, solver Python (B0) | 742 | 0,7232 |
| Phiên 2, E010 | 784 | 0,7648 |
| Phiên 3, S3_E002 | 802 | 0,7809 |
| C++ bản đầu, P002 | 804 | 0,7886 |
| Phiên 4, S4_E008 | 815 | 0,7938 |

*Điểm* là trung bình có trọng số của n / cận trên, với cận trên tính theo diện tích. File đại diện cho nhiều bài giống nhau có trọng số lớn hơn.

**Chỉ nên đọc bảng này để thấy xu hướng.** Các bản không dùng cùng thời gian: bản Python chạy đủ 90 s, các bản khác chạy ở chế độ rút gọn (effort 0.1) với ngân sách riêng của từng bản, và S4_E008 dùng 4 luồng. Khi chạy đủ ngân sách (effort 1.0), P002 đạt 819 bộ trên 40 file này.

## 1. `research/e001-e006-target-blf`: xếp tham lam

**Ý tưởng.** Đặt lần lượt từng mảnh vào vị trí hợp lệ có mép phải nhỏ nhất, tức dồn mọi thứ về bên trái. Cách này thường gọi là Bottom-Left Fill (BLF).

**Cách hoạt động:**

1. Sắp các mảnh của một bộ từ lớn đến nhỏ.
2. Với mỗi mảnh, thử 4 góc 0/90/180/270° và nhiều độ cao y. Mảnh nhỏ có thể chui vào lỗ trống do mảnh trước để lại.
3. Xếp hết bộ này đến bộ khác. Bộ nào không đặt đủ mảnh thì bỏ và dừng.
4. Khi đã có n bộ, thử lại với **mục tiêu n+1**: gộp mảnh của mọi bộ, xếp mảnh lớn của tất cả các bộ trước, mảnh nhỏ sau.
5. Lặp lại với nhiều số độ cao y khác nhau cho đến khi hết 90 s.

**Quá trình cải thiện** (tổng số bộ trên 33 file `fast`):

| Mã | Thay đổi | Tổng n |
|---|---|---|
| E001 | Bản gốc | 513 |
| E002 | Quét tiếp từ chỗ lần trước dừng, nhanh hơn khoảng 9 lần | 538 |
| E003 | Thử 24 độ cao y thay vì 12 | 548 |
| E004 | Chạy lại nhiều lần với số độ cao y khác nhau | 556 |
| E005 | Nhắm n+1, xếp mảnh lớn của mọi bộ trước | 564 |
| E006 | Dành thời gian cho việc thử n+1 trước | 566 |

**Bài học.** Mức tăng giảm dần, và +2 của E006 có thể chỉ là nhiễu. Cách này không tận dụng được việc mọi bộ giống hệt nhau, nên phiên sau đổi hướng.

Đọc thêm trong nhánh: `docs/BAO_CAO_THI_NGHIEM.pdf`, `experiments.md`, `solver/solve.py`.

## 2. `research/s2-rust-tile`: lát khối

**Ý tưởng.** Mọi bộ giống nhau, nên chỉ cần xếp thật chặt một khối nhỏ rồi lặp lại khối đó, giống như lát gạch.

**Cách hoạt động:**

1. Dựng nhiều khối ứng viên:
   - khối 1 bộ;
   - khối 2 bộ ghép từ các **cặp mảnh xoay 180°**;
   - khối "khung" chỉ gồm mảnh lớn, chừa mảnh nhỏ lại.
2. Tìm hai vector lát ngắn nhất mà các khối vẫn cách nhau đủ 1 mm.
3. Lát khối kín tấm và giữ mọi mảnh nằm trọn trong vải, kể cả mảnh thuộc khối bị mép cắt.
4. Lấp phần rìa và khe hở bằng cách xếp tham lam.

Mỗi mảnh có 8 góc: 0/90/180/270° và 4 góc làm hình chữ nhật bao quanh mảnh nhỏ nhất.

**Điều có ích** (điểm dev):

| Mã | Thay đổi | Mức tăng |
|---|---|---|
| E002 | Ghép cặp xoay 180° | 0,7097 → 0,7349 |
| E004 | Khung mảnh lớn, mảnh nhỏ lấp khe | 0,7349 → 0,7452 |
| E010 | Thêm 4 góc theo hình chữ nhật bao nhỏ nhất | 0,7470 → 0,7648 |

**Điều không có ích:** ghép hai kiểu lát theo chiều dài (E003), đổi thứ tự lấp khung (E006, E007, E009), thêm góc theo hình bao của cặp (E011), dựng lại khối để nén (E012).

**Bài học.** Giới hạn nằm ở độ chặt của khối, không phải ở phần vải thừa cuối tấm.

Đọc thêm trong nhánh: `research/session2_findings.md`, `experiments.md`, `solver/src/tile.rs`.

## 3. `research/s3-hybrid`: lát khối và gỡ chồng lấn

**Ý tưởng.** Giữ nguyên cách lát của phiên 2, rồi cố nhét thêm một bộ. Các mảnh được phép tạm chồng lên nhau, sau đó được dời dần cho đến khi hết chồng. Cách này dựa theo bài báo về thuật toán *sparrow*, mã do nhóm tự viết.

**Cách hoạt động (giai đoạn 2, chạy sau khi lát):**

1. Thêm các mảnh của bộ n+1 vào chỗ ít chồng lấn nhất.
2. Lần lượt dời từng mảnh đang chồng: thử 50 vị trí trên cả tấm và 25 vị trí quanh chỗ cũ, rồi tinh chỉnh vị trí tốt nhất.
3. Cặp nào chồng mãi thì tăng trọng số phạt, để buộc chúng tách ra.
4. Khi hết chồng, kiểm tra lại toàn bộ bố cục, ghi kết quả và thử n+2.

Độ sâu chồng lấn được ước lượng bằng tối đa 12 hình tròn nội tiếp trong mỗi mảnh. Việc hai mảnh có vi phạm khe hay không vẫn được tính chính xác trên đa giác.

**Kết quả:**

| Tập test | Phiên 2 (E010) | Phiên 3 (S3_E002) |
|---|---|---|
| `dev`, rút gọn | 0,7648 | 0,7809 |
| `val`, đủ ngân sách | 0,7856 | 0,8088 |
| `hard`, đủ ngân sách | 0,7115 | 0,7588 |
| `holdout`, đủ ngân sách | 0,7729 | 0,8094 |

S3_E001 là bản thêm giai đoạn 2. S3_E002 sửa lỗi chèn mảnh ra ngoài tấm, vốn làm một test chạy hết 100 s.

**Bài học.** Bài có bộ nhỏ dễ thêm bộ; bài có bộ lớn gần như không tăng. Cho giai đoạn 2 gấp 5 lần ngân sách cũng chỉ thêm 7 bộ trên 40 file.

Đọc thêm trong nhánh: `research/session3_findings.md`, `solver/src/sep.rs`.

## 4. `research/s4-hybrid`: nén cột tuần hoàn và đa luồng

**Ý tưởng.** Với bài có bộ lớn, thêm cả một bộ là bước quá lớn. Vì vậy cần làm chính khối lát chặt hơn trước khi thử n+1.

**Cách hoạt động:** giữ giai đoạn 1 và 2 của phiên 3, thêm hai phần:

- **Giai đoạn 1b, nén cột tuần hoàn (S4_E001).** Cắt từ bố cục đã lát một cột cao bằng khổ vải, trong đó mảnh ra ở mép phải thì vào lại ở mép trái. Thu hẹp cột từng bước 1% xuống 0,1%, gỡ chồng lấn sau mỗi bước, rồi lát lại cột lên tấm.
- **Luồng hợp tác (S4_E008).** Các luồng chia sẻ bố cục tốt nhất. Mỗi vòng, tất cả cùng thử n+1 từ bố cục đó với seed khác nhau.

**Kết quả:**

| Thay đổi | Tập test | Điểm |
|---|---|---|
| Nén cột (S4_E001) | `val`, đủ ngân sách | 0,8088 → 0,8160 |
| Chạy 2 luồng độc lập (S4_E007) | `val`, đủ ngân sách | 0,8160 → 0,8179 |
| Luồng hợp tác, 4 luồng (S4_E008) | `dev`, rút gọn | 0,7891 → 0,7938 |

Bản chốt S4_E008 **chưa được đo** trên `val`, `hard` và `holdout` với đủ ngân sách.

**Điều không có ích:** khởi động lại nhiều vòng (E002), dựng ô tuần hoàn từ đầu (E003, E004), gỡ vài bộ rồi xếp lại (E005), khối nhiều cặp 180° (E009), thêm góc lệch trục (E010). Các mã này đều có tiền tố `S4_`.

**Bài học.** Nhóm kết luận hướng "lát rồi vá bằng gỡ chồng lấn" đã gần chạm trần trong 2 phút trên laptop. Hai hướng còn lại là dùng nhiều nhân CPU hơn, hoặc một cách xếp tự do mạnh hơn cho bài có bộ lớn.

Đọc thêm trong nhánh: `research/session4_findings.md`, `research/proposal_brief.md`, `solver/src/pblock.rs`.

## 5. `experiment/periodic-block-compression`: bản đầu tiên (P002)

**Ý tưởng.** Cũng lặp lại một khối, nhưng khối gồm **1 đến 4 bộ**, cao bằng khổ vải, và được nén chặt trước khi lát. Sau khi lát, biên giữa các khối bị xóa bỏ để nén tiếp cả tấm.

Solver của bản này tên là `periodic_solver`, viết bằng C++ và chạy 1 luồng.

**Cách hoạt động:**

1. **Dựng và nén khối.** Với mỗi cỡ 1, 2, 3, 4 bộ, xếp tham lam theo vài cách rồi lấy khối ngắn nhất. Khối chẵn có thêm cách xếp theo cặp mảnh xoay 180°. Sau đó thu ngắn khối dần bằng cách gỡ chồng lấn.
2. **Lát khối theo chiều dài vải**, theo hai kiểu:
   - lặp cùng một khối: B, B, B, …
   - xen kẽ khối và bản xoay 180° của nó: B, B₁₈₀, B, … (*double lattice*, Costa 2009).

   Khoảng cách giữa hai khối được thu nhỏ đến mức chúng lồng vào nhau mà vẫn đủ khe.
3. **Nén cả tấm.** Lấy 2 bố cục tốt nhất, dồn mảnh sang trái, nén toàn bộ như một dải, rồi lấp phần vải trống bên phải.
4. **Thử n+1.** Thêm mảnh của một bộ rồi gỡ chồng lấn trên cả tấm, lặp lại đến khi hết ngân sách.

**Kết quả** trên 40 file `dev`, đủ ngân sách: **819 bộ**, 40/40 hợp lệ, trung bình 58,3 s và lâu nhất 101,8 s mỗi file.

**Xem mã.** Mã của bản này đã được dọn khỏi nhánh, nhưng vẫn xem được ở commit [`b9c0bdd`](../../blob/b9c0bdd/solver/main.cpp):

```
git show b9c0bdd:solver/main.cpp
```

## Lưu ý khi đọc các nhánh

- **Mã thí nghiệm bị trùng.** E001–E006 ở phiên 1 khác hẳn E001–E006 ở phiên 2. Các tag `E001`–`E012` trong repo thuộc **phiên 2**.
- **README của phiên 2, 3 và 4 chưa được cập nhật.** Cả ba vẫn ghi solver "mới là khung". Hãy đọc `experiments.md` và `research/session*_findings.md`.
- **Checker trong repo do nhóm tự viết.** Trước khi nộp vẫn cần kiểm tra lại bằng checker chính thức của BTC.

Khai báo AI: tài liệu này được tổng hợp từ lịch sử git, mã nguồn và nhật ký của các nhánh với sự hỗ trợ của Claude Code.
