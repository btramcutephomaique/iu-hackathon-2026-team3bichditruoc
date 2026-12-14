# Nhật ký thí nghiệm

> Agent mới: đọc **mục Tóm tắt** bên dưới trước, chỉ đọc chi tiết các mục E khi cần.
> Mọi quyết định GIỮ/HOÀN TÁC lấy từ dòng `VERDICT:` của `bench.py`, không tự diễn giải.
> **Chống neo:** các phần "Quyết định" là sự thật đo được. Các phần "Ý tưởng ứng viên" và bảng "Hướng đáng thử tiếp" là suy luận của agent cũ, KHÔNG phải đáp án hay hướng đã chốt: đọc bằng chứng, tự đánh giá, đừng làm theo mù quáng.

## Tóm tắt (cập nhật NGAY SAU mỗi thí nghiệm)

- **Bản tốt nhất hiện tại:** _chưa có_ (commit: —)
- **Điểm trên tập `fast` (`python bench.py`):** _chưa có_ — tổng n: —, test hợp lệ: —/—, thời gian TB / lớn nhất: — / — s
- **Điểm trên `std` / `stress` / `holdout` / `full`:** _chưa chạy_ (holdout chỉ chạy ở mốc lớn, không dùng để chọn ý tưởng)
- **Thí nghiệm gần nhất:** —

### Các hướng đã thử (sự thật đo được)

| Mã | Tên | Verdict | Tổng n trước → sau | Token | Ghi chú 1 dòng |
|---|---|---|---|---|---|
| _(trống)_ | | | | | |

### Không nên thử lại

_(Mỗi dòng: hướng + lý do dựa trên số đo + mã E. Lưu ý: "HOÀN TÁC" có thể do cài đặt sai, không hẳn ý tưởng sai; ghi rõ nếu chưa phân biệt được. Chưa có.)_

### Hướng đáng thử tiếp (suy luận, KHÔNG phải đáp án đã chốt)

| Ý tưởng | Bằng chứng ủng hộ | Tự tin | Từ mục |
|---|---|---|---|
| _(trống; gợi ý ban đầu nằm trong `research/nesting_sota_2026.md`)_ | | | |

---

## E000 – Mẫu (đừng sửa số liệu; chép khối này khi tạo thí nghiệm mới)  [GIỮ|HOÀN TÁC|ĐANG CHẠY]  YYYY-MM-DD HH:MM → HH:MM (N phút)  token ~N k (hoặc "không rõ")  commit abc → def

> Cách dùng: mã E tăng dần (E001, E002…). Đặt mục mới nhất ngay dưới đường kẻ này.
> Tiêu đề: ghi **giờ bắt đầu và token đầu ngay khi tạo mục** (trạng thái `ĐANG CHẠY`). Khi bench in VERDICT, điền ngay giờ kết thúc, thời lượng, **token đã dùng cho thí nghiệm này** (token cuối − token đầu; không đọc được thì ghi "không rõ"), trạng thái và commit.
> Nếu hoàn tác, vẫn giữ mục này: nó là bằng chứng "đã thử rồi".

**Ý tưởng và giả thuyết:**
Nguồn ý tưởng (mục paper, kết quả E00x, quan sát từ test nào, ý của người dùng, hay một "ý tưởng ứng viên" của agent trước, nếu vậy nói vì sao bạn thấy nó hợp lý chứ không chỉ vì nó được đề xuất). Giả thuyết viết thành một câu có thể sai: "Nếu làm X thì Y tăng vì Z." Nêu rõ chỉ số dự kiến thay đổi.

**Thay đổi cụ thể:**
File/hàm đã sửa, tham số đã đổi, thuật toán mới làm gì và gắn vào chỗ nào của solver. Đủ để người khác dựng lại mà không cần đọc diff.

**Kết quả và phân tích:**
Lệnh đã chạy (vd `python bench.py --solver "python solver/solve.py"`, tập `fast`).

| Chỉ số | Trước | Sau |
|---|---|---|
| Tổng n | | |
| Test hợp lệ | | |
| Thời gian TB / lớn nhất (s) | | |
| Test tệ đi (nếu có) | | |

Vì sao ra kết quả đó: cải thiện ở loại test nào, tệ đi ở loại nào, giả thuyết đúng hay sai. Phân biệt cái đã đo với cái suy đoán.

**Quyết định:** _(chỉ sự thật đo được)_
Chép nguyên dòng `VERDICT:` của `bench.py`, rồi lý do dựa trên số đo. Nếu HOÀN TÁC: ghi nguyên nhân đã xác định được bằng số đo (nếu chưa xác định được thì ghi "chưa rõ", không đoán).

**Ý tưởng ứng viên:** _(suy luận của agent trong phiên này; KHÔNG phải đáp án hay hướng đã chốt; hãy suy nghĩ trước rồi validate hoặc so sánh xem có better alternatives không, đừng làm theo mù quáng)_

| Ý tưởng | Bằng chứng ủng hộ (số liệu / mục paper / quan sát) | Tự tin (thấp/vừa/cao) |
|---|---|---|
| | | |

Hướng bạn cho là **không nên thử lại** (kèm bằng chứng): …
