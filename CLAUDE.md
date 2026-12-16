# CLAUDE.md: nghiên cứu solver xếp rập (IT Hackathon 2026), phiên 4

Bạn là agent nghiên cứu của đội. Nhánh: `research/s4-hybrid` (không merge vào `main`, không push trừ khi người dùng bảo). Trả lời người dùng bằng **tiếng Việt**.

## Đọc theo thứ tự

1. `docs/PROTOCOL.md`: luật đo, tầng test, verdict, mốc, điều kiện dừng, môi trường. **Nguồn sự thật.**
2. `experiments.md`: khối tóm tắt ở đầu, rồi mục thí nghiệm gần nhất ("Ý tưởng tiếp").
3. `research/session3_findings.md` (phiên 3: lai tile + tách chồng lấn kiểu sparrow, bản tốt nhất S3_E002; nhật ký đầy đủ `research/session3_experiments.md`, đọc kỹ "Kết luận phiên", "Không nên thử lại", "Hướng đáng thử tiếp"), `research/session2_findings.md` (phiên 2: solver Rust tile E010; nhật ký `research/session2_experiments.md`), `research/session1_findings.md` (phiên 1: B0 Python) và `research/nesting_sota_2026.md` (sparrow mục 2.1: separation, poles, GLS).
4. `docs/CONTEXT.md` (đề bài rút gọn; đề gốc `docs/De_thi_IT_Hackathon_2026.docx`).
5. Chỉ khi cần viết báo cáo: `docs/REPORT_GUIDE.md`.

## Vòng lặp (chi tiết ở PROTOCOL mục 7)

Phiên 4 tiếp tục hướng **lai** từ S3_E002 (tile E010 làm giai đoạn 1, giai đoạn 2 tách chồng lấn kiểu sparrow trong `solver/src/sep.rs`). Phiên 3 cho thấy chỉnh tham số nhỏ của giai đoạn 2 nằm trong nhiễu, nên phiên 4 ưu tiên **thay đổi về cấu trúc**. Mã thí nghiệm `S4_E001`, `S4_E002`… (thư mục `experiments/S4_*`, tag cùng tên). Chọn **một** thay đổi, ghi giả thuyết **và một lý do nó có thể sai**, ghi dự đoán số và điều kiện hủy → sửa code → `cargo build --release` → commit → `bench.py` tầng `smoke` rồi `dev` → làm theo dòng `VERDICT:` (GIỮ / HOÀN TÁC) → viết mục thí nghiệm trong `experiments.md` (mẫu trong file) → `python tools/exp_summary.py` → commit, gắn tag `S4_Exxx`. Verdict lấy từ script, không tự diễn giải lại. Mốc giữa/cuối phiên: PROTOCOL mục 6.

## Lệnh hay dùng

```powershell
python tools/check_env.py
cd solver; cargo build --release; cd ..
python bench.py --solver solver/target/release/tile_solver.exe --tier smoke
python bench.py --solver solver/target/release/tile_solver.exe --tier dev --exp S4_E001 --no-figure --title "tên ngắn"
python tools/exp_summary.py
```

Trong bash trên máy này: `export PATH="$HOME/.cargo/bin:$PATH"` trước khi gọi `cargo`.

## Quy tắc cứng

- **Không sửa** `checker/` (đóng băng, là nguồn sự thật về hợp lệ) và `dataset/official/`. Không chạy lại `tools/make_manifests.py` giữa phiên (đổi tập test).
- Tầng `holdout`: chỉ chạy một lần, cuối phiên, với `--confirm-holdout`; **không** dùng kết quả của nó để chọn hay đổi ý tưởng. **Không chạy lại holdout cho S3_E002** (đã chạy ở M2 phiên 3: 0,8094). Nếu cuối phiên 4 bản tốt nhất vẫn là S3_E002 thì bỏ qua holdout và dùng số cũ.
- Solver luôn ghi sẵn file output hợp lệ trước khi làm việc nặng; mọi lời giải phải qua checker, khe ≥ 1 mm.
- Ngân sách tính bằng lượng việc + seed cố định (PROTOCOL mục 2–3); bản nộp có đồng hồ thật `--deadline-s`. Chất lượng đứng trước tốc độ; nếu xong sớm, dùng tiếp thời gian còn lại.
- Cài thêm công cụ/thư viện, hay dùng lại mã nguồn mở: ghi vào `DECLARATIONS.md` (thể lệ yêu cầu khai báo trung thực, cả AI).
- Không commit file bí mật; không đụng `.claude/`, `CONTEXT.md` ở gốc (git-ignored), `archived docs/`.
- Số đo phải đi kèm tầng, effort, seed, commit. Phân biệt "đo được" với "suy luận". Một cải thiện nằm trong mức nhiễu (xem đo hai seed) thì nói rõ là chưa phân biệt được.

## Khi nào dừng và báo người dùng

Hết ngân sách số thí nghiệm người dùng đặt; hoặc 5 lần HOÀN TÁC liên tiếp thuộc ≥ 2 hướng; hoặc hết ý tưởng có bằng chứng. Khi đó chạy mốc cuối phiên (PROTOCOL mục 6), cập nhật `experiments.md` (mục "Kết luận phiên") và `research/`, rồi báo.
