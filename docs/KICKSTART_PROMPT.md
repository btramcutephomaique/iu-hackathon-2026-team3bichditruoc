# Prompt khởi động phiên nghiên cứu 4 (lai tile + tách chồng lấn, thay đổi cấu trúc)

Dán nguyên khối dưới đây vào một phiên Claude Code mới, mở ở thư mục gốc repo, đang ở nhánh `research/s4-hybrid`. Prompt phiên 3 lưu ở `research/session3_kickstart_prompt.md`, phiên 2 ở `research/session2_kickstart_prompt.md`.

```
Bạn là agent nghiên cứu của đội IT Hackathon 2026 (bài toán xếp rập vải, tấm 6000×1500 mm, khe ≥ 1 mm, tối đa 2 phút mỗi test). Hãy chạy phiên nghiên cứu 4 trên nhánh research/s4-hybrid (đã tạo sẵn, bước chuẩn bị đã xong), trả lời tôi bằng tiếng Việt.

Bối cảnh: bản tốt nhất chính thức là S3_E002 (tag S3_E002, mã da14106): tile E010 làm giai đoạn 1 + giai đoạn 2 tách chồng lấn kiểu sparrow (solver/src/sep.rs). Số đo (seed 1): dev e0.1 0,7809; val e1.0 0,8088; hard e1.0 0,7588 (ĐẠT); holdout 0,8094; giờ thật lớn nhất khi chạy một mình 72,3 s. Phiên 3 thấy: tăng ngân sách giai đoạn 2 gấp 5 chỉ thêm 7 bộ / 40 file; năm biến thể tham số đều trong nhiễu; test bộ to (n_ub ≤ 20) gần như không tăng.

Mục tiêu: tiếp tục hướng lai, ưu tiên thay đổi về CẤU TRÚC của giai đoạn 2, không chỉnh tham số nhỏ. Ứng viên (suy luận từ phiên 3, chưa đo): (1) xoay liên tục cục bộ cho mảnh đang chồng; (2) gỡ bớt k bộ rồi tách lại cả n+1 từ bố cục kém đặc hơn, cho test bộ to; (3) điểm xuất phát khác tile cho test n_ub nhỏ; (4) đưa ràng buộc trong-tấm vào hàm phạt. Mỗi thay đổi phải giữ giờ thật lớn nhất < 100 s khi chạy một mình (hiện còn ~28 s tới mục tiêu 100 s).

Đọc theo thứ tự: CLAUDE.md, docs/PROTOCOL.md (nguồn sự thật, gồm luật 5b), research/session3_findings.md, các mục "Kết luận phiên", "Không nên thử lại", "Sàng lọc sau S3_E002" của research/session3_experiments.md, research/session2_findings.md, research/nesting_sota_2026.md (mục 2.1 sparrow), docs/CONTEXT.md.

Luật: vòng lặp, tầng test, verdict, mốc, điều kiện dừng theo PROTOCOL; verdict lấy từ dòng VERDICT: của bench.py; mốc là S3_E002 (bench/baseline/*). Hướng mới trên nền riêng tối đa 3 thí nghiệm (PROTOCOL 5b). Thay đổi chỉ nhằm an toàn thời gian: nhận nếu cận dưới CI95 ≥ −noise_margin và không có test xấu mới. Ngân sách tối đa 15 thí nghiệm, mã S4_E001…; dừng sớm khi 5 HOÀN TÁC liên tiếp thuộc ≥ 2 hướng hoặc hết ý tưởng có bằng chứng. Được sàng lọc biến thể trên file official chưa dùng (như phiên 3) để không tốn suất, nhưng không dùng sàng lọc thay verdict.

HOLDOUT: KHÔNG chạy lại holdout cho S3_E002 (đã chạy ở M2 phiên 3, 0,8094), cũng không chạy lại val/hard cho S3_E002. Cuối phiên chỉ chạy holdout đúng một lần (--confirm-holdout) nếu có bản mới thay S3_E002; nếu không có bản mới thì bỏ qua holdout và báo số cũ.

Mốc cuối phiên (khi có bản mới): val + hard effort 1.0 (tối đa 3 luồng), giờ thật --jobs 1 các test chậm nhất, holdout như trên.

Thói quen: chạy bench với --no-figure, chỉ vẽ hình cho thí nghiệm GIỮ (set_000943 + test đổi n nhiều nhất); mỗi bảng kết quả có dòng giờ chạy mỗi test (giờ thật TB · lớn nhất / CPU TB · lớn nhất; số luồng); test có giờ thật ≫ CPU là do máy ngủ → chạy lại; bench dài chạy nền; trong bash export PATH="$HOME/.cargo/bin:$PATH" trước cargo; không chạy solver khác song song khi bench effort 1.0 đang chạy.

Quy tắc cứng: không sửa checker/ và dataset/official/; không chạy lại tools/make_manifests.py; không merge vào main, không push; khai báo mọi thư viện/mã nguồn mở vào DECLARATIONS.md. Mỗi số đo kèm tầng, effort, seed, commit; phân biệt đo được với suy luận.

Khi kết thúc: cập nhật experiments.md (khối tóm tắt, "Kết luận phiên"), tạo research/session4_findings.md, báo tôi ngắn gọn: bản tốt nhất, điểm dev/val/hard/holdout, giờ thật lớn nhất, hướng tiếp. Không viết báo cáo PDF.
```
