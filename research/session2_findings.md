# Kiến thức phiên 2 (tile, Rust; E001–E012, 15/12/2026), cô đọng

Nguồn đầy đủ: `experiments.md`. Số đo: tầng dev, effort 0.1, seed 1 (trừ khi ghi khác).

- **Bản tốt nhất E010:** dev 0,7648 (B0 Python 0,7232). Thuật toán: khối 1 bộ / khối 2 bộ từ cặp mảnh xoay 180° / "khung" chỉ gồm mảnh lớn (≥ 0,2 × mảnh lớn nhất); lưới 2 vector tìm bằng quét + chia đôi; gom mọi mảnh nằm trọn trong tấm; lấp rìa greedy (mảnh nhỏ vào khe); 8 hướng xoay (0/90/180/270 + 4 hướng theo hộp bao nhỏ nhất). Kernel hình học f64 tự viết (không dùng jagua-rs: f32, offset round-join xấp xỉ, không có hình tròn).
- **Ba bước tăng:** cặp 180° (+0,025 so nền tile), khung + mảnh nhỏ lấp khe (+0,010), hướng theo hộp bao nhỏ nhất (+0,018).
- **Không giúp:** ghép hai lưới theo chiều dài (giới hạn là mật độ khối, không phải đuôi tấm), thứ tự lấp khung, hướng theo hộp bao của cặp, nén khối bằng dựng lại.
- **Thời gian:** effort 1.0 = 7·10⁸ work (đếm cả duyệt lưới và sinh mảnh khi lát). E010 chạy một mình: CPU lớn nhất 50,9 s. Effort 1.0 so với 0.1 trên dev: +0,0129 (8/0), nên còn chỗ dùng thêm thời gian.
- **Nhiễu:** hai seed trên dev: |Δ| 0,0019, 8/40 test đổi n; noise_margin 0,002.
- **Chưa làm:** mốc cuối phiên của E010 (val e1.0, hard, giờ thật, holdout). Holdout chưa chạy lần nào.
