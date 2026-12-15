# Prompt khởi động phiên nghiên cứu 2

Dán nguyên khối dưới đây vào một phiên Claude Code mới, mở ở thư mục gốc repo, đang ở nhánh `research/s2-rust-tile`. Có thể sửa con số ngân sách trước khi dán.

```
Bạn là agent nghiên cứu của đội IT Hackathon 2026 (bài toán xếp rập vải, tấm 6000×1500 mm, khe ≥ 1 mm, tối đa 2 phút mỗi test). Hãy chạy phiên nghiên cứu 2 trên nhánh research/s2-rust-tile, trả lời tôi bằng tiếng Việt.

Mục tiêu: xây solver bằng Rust theo hướng lát gạch (tile): dựng một khối gọn (1 bộ, hoặc 2 bộ xoay 180° đan nhau), tìm vector lát nhỏ nhất giữ khe ≥ 1 mm, lát lên tấm, lấp rìa; rồi cải tiến bằng vòng lặp thí nghiệm. Điểm xếp hạng là WA = L·W − n·A_bộ nên chất lượng đứng trước tốc độ.

Bắt đầu bằng việc đọc, theo thứ tự: CLAUDE.md, docs/PROTOCOL.md, experiments.md, research/session1_findings.md, research/nesting_sota_2026.md, docs/CONTEXT.md. Mọi luật đo, tầng test, verdict, mốc và điều kiện dừng nằm trong docs/PROTOCOL.md; hãy làm theo, đừng tự đổi. Muốn đổi luật thì nói với tôi và ghi lý do vào experiments.md.

Làm tuần tự:
1. Chạy `python tools/check_env.py` (thêm %USERPROFILE%\.cargo\bin vào PATH nếu cần). Sửa nếu có dòng [LOI].
2. Bước 0 (PROTOCOL mục 7b), ghi kết quả vào mục "Bước 0" của experiments.md:
   a. mốc B0 Python trên tầng dev (lệnh trong mục 7b, --legacy, --jobs 4);
   b. thăm dò jagua-rs/sparrow (khe 1 mm có chính xác không, định dạng nhiều bản sao, có làm kernel va chạm được không) rồi quyết định dùng thư viện hay tự viết kernel hình học; mọi thư viện dùng phải ghi vào DECLARATIONS.md cùng giấy phép;
   c. đo lượng việc để tile hội tụ, hiệu chỉnh "effort 1.0" (mục 3), và đo nhiễu bằng chạy hai seed (mục 5), đặt noise_margin trong bench/config.json nếu cần.
3. E001 = baseline tile T0 bằng Rust (dựng khối bằng greedy, tìm vector lát bằng chia đôi, lát, lấp rìa). Solver phải theo hợp đồng CLI ở mục 2 (effort theo lượng việc, seed cố định, STATS, deadline). So với mốc B0 trên dev; không thắng B0 thì HOÀN TÁC theo VERDICT.
4. Các thí nghiệm tiếp: mỗi lần đổi đúng một thứ, theo vòng lặp ở mục 7, viết mục trong experiments.md đúng mẫu (kèm hình layout do bench.py --exp sinh), chạy tools/exp_summary.py, commit và gắn tag Exxx. Verdict lấy từ dòng VERDICT: của bench.py.
5. Mốc giữa phiên (mục 6): sau 3 lần GIỮ hoặc 10 thí nghiệm kể từ mốc trước, hoặc khi đổi cấu trúc thời gian. Mốc cuối phiên là bắt buộc: val + hard ở effort 1.0, đo giờ thật các test chậm nhất (--jobs 1), holdout đúng một lần (--confirm-holdout), không dùng holdout để chọn ý tưởng.

Ngân sách: tối đa 15 thí nghiệm (không tính bước 0). Dừng sớm và chạy mốc cuối phiên nếu có 5 lần HOÀN TÁC liên tiếp thuộc ít nhất 2 hướng khác nhau, hoặc không còn ý tưởng có bằng chứng.

Quy tắc cứng: không sửa checker/ và dataset/official/; không chạy lại tools/make_manifests.py; không merge vào main, không push; chỉ commit trên nhánh này; khai báo mọi công cụ/thư viện/mã nguồn mở vào DECLARATIONS.md. Mỗi số đo ghi kèm tầng, effort, seed, commit; phân biệt đo được với suy luận; cải thiện nằm trong mức nhiễu thì nói rõ là chưa phân biệt được.

Khi kết thúc: cập nhật khối tóm tắt và mục "Kết luận phiên" trong experiments.md, cập nhật research/, rồi báo cáo tôi ngắn gọn: bản tốt nhất, điểm trên dev/val/hard/holdout, giờ thật lớn nhất, và hướng nên làm tiếp. Chưa viết báo cáo PDF; việc đó tôi sẽ yêu cầu riêng theo docs/REPORT_GUIDE.md.
```
