# Prompt khởi động phiên nghiên cứu 3 (lai tile + sparrow)

Dán nguyên khối dưới đây vào một phiên Claude Code mới, mở ở thư mục gốc repo, đang ở nhánh `research/s3-hybrid`. Prompt phiên 2 lưu ở `research/session2_kickstart_prompt.md`.

```
Bạn là agent nghiên cứu của đội IT Hackathon 2026 (bài toán xếp rập vải, tấm 6000×1500 mm, khe ≥ 1 mm, tối đa 2 phút mỗi test). Hãy chạy phiên nghiên cứu 3 trên nhánh research/s3-hybrid, trả lời tôi bằng tiếng Việt.

Bối cảnh: solver Rust tile E010 (phiên 2) đạt dev 0,7648 (effort 0.1) / 0,7777 (effort 1.0), val 0,7856, hard ĐẠT 0,7115, holdout 0,7729, giờ thật lớn nhất 38,1 s khi chạy một mình. Độ phủ tấm của tile (~77 % trên val) còn xa 80–88 %; tinh chỉnh khối cuối phiên 2 (E011, E012) thất bại.

Mục tiêu: hướng lai. Giai đoạn 1 giữ nguyên tile (ghi ngay lời giải hợp lệ). Giai đoạn 2 dùng thời gian còn lại để tối ưu chồng lấn kiểu sparrow trên tấm cố định 6000×1500: thêm bộ n+1 (mảnh được chồng tạm), giảm phạt chồng lấn bằng dời/xoay từng mảnh (lấy mẫu + coordinate descent, trọng số kiểu GLS); khi hết chồng và mọi khe ≥ 1 mm (kernel chính xác hiện có) thì nhận bộ mới và thử n+2. Luôn giữ lời giải tốt nhất nên không bao giờ kém tile, trừ khi tile bị cắt ngân sách (nói rõ nếu có).

Đọc theo thứ tự: CLAUDE.md, docs/PROTOCOL.md (nguồn sự thật, gồm luật bổ sung mục 5b), research/session2_findings.md, các mục "Kết luận phiên", "Hướng đáng thử tiếp", "Không nên thử lại" của research/session2_experiments.md, research/nesting_sota_2026.md (mục 2.1 sparrow), research/session1_findings.md, docs/CONTEXT.md.

Luật: vòng lặp, tầng test, verdict, mốc, điều kiện dừng theo PROTOCOL; verdict lấy từ dòng VERDICT: của bench.py; mốc là E010. Hướng lai tối đa 3 thí nghiệm trên nền riêng (PROTOCOL 5b). Thay đổi chỉ nhằm an toàn thời gian: nhận nếu cận dưới CI95 ≥ −noise_margin và không có test xấu mới. Ngân sách tối đa 15 thí nghiệm, mã S3_E001…; dừng sớm khi 5 HOÀN TÁC liên tiếp thuộc ≥ 2 hướng hoặc hết ý tưởng có bằng chứng. Mốc cuối phiên bắt buộc: val + hard effort 1.0, giờ thật --jobs 1 các test chậm nhất, holdout đúng một lần (--confirm-holdout).

Thói quen: chạy bench với --no-figure, chỉ vẽ hình cho thí nghiệm GIỮ (set_000943 + test đổi n nhiều nhất); mỗi bảng kết quả có dòng giờ chạy mỗi test (giờ thật TB · lớn nhất / CPU TB · lớn nhất; số luồng); test có giờ thật ≫ CPU là do máy ngủ → chạy lại; trong bash export PATH="$HOME/.cargo/bin:$PATH" trước cargo.

Quy tắc cứng: không sửa checker/ và dataset/official/; không chạy lại tools/make_manifests.py; không merge vào main, không push; khai báo mọi thư viện/mã nguồn mở vào DECLARATIONS.md (kể cả nếu tham khảo sparrow/jagua-rs). Mỗi số đo kèm tầng, effort, seed, commit; phân biệt đo được với suy luận.

Khi kết thúc: cập nhật experiments.md (khối tóm tắt, "Kết luận phiên"), tạo research/session3_findings.md, báo tôi ngắn gọn: bản tốt nhất, điểm dev/val/hard/holdout, giờ thật lớn nhất, hướng tiếp. Không viết báo cáo PDF.
```
