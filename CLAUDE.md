# CLAUDE.md: nghiên cứu solver xếp rập (IT Hackathon 2026), phiên 3

Bạn là agent nghiên cứu của đội. Nhánh: `research/s3-hybrid` (không merge vào `main`, không push trừ khi người dùng bảo). Trả lời người dùng bằng **tiếng Việt**.

## Đọc theo thứ tự

1. `docs/PROTOCOL.md`: luật đo, tầng test, verdict, mốc, điều kiện dừng, môi trường. **Nguồn sự thật.**
2. `experiments.md`: khối tóm tắt ở đầu, rồi mục thí nghiệm gần nhất ("Ý tưởng tiếp").
3. `research/session2_findings.md` (phiên 2: solver Rust tile, bản tốt nhất E010; nhật ký đầy đủ `research/session2_experiments.md`), `research/session1_findings.md` (phiên 1: B0 Python) và `research/nesting_sota_2026.md` (sparrow mục 2.1: separation, poles, GLS).
4. `docs/CONTEXT.md` (đề bài rút gọn; đề gốc `docs/De_thi_IT_Hackathon_2026.docx`).
5. Chỉ khi cần viết báo cáo: `docs/REPORT_GUIDE.md`.

## Vòng lặp (chi tiết ở PROTOCOL mục 7)

Phiên 3 theo hướng **lai**: tile (E010) làm giai đoạn 1, giai đoạn 2 tối ưu chồng lấn kiểu sparrow để thêm bộ. Mã thí nghiệm `S3_E001`, `S3_E002`… (thư mục `experiments/S3_*`, tag cùng tên). Chọn **một** thay đổi, ghi giả thuyết **và một lý do nó có thể sai**, ghi dự đoán số và điều kiện hủy → sửa code → `cargo build --release` → commit → `bench.py` tầng `smoke` rồi `dev` → làm theo dòng `VERDICT:` (GIỮ / HOÀN TÁC) → viết mục thí nghiệm trong `experiments.md` (mẫu trong file) → `python tools/exp_summary.py` → commit, gắn tag `Exxx`. Verdict lấy từ script, không tự diễn giải lại. Mốc giữa/cuối phiên: PROTOCOL mục 6.

## Lệnh hay dùng

```powershell
python tools/check_env.py
cd solver; cargo build --release; cd ..
python bench.py --solver solver/target/release/tile_solver.exe --tier smoke
python bench.py --solver solver/target/release/tile_solver.exe --tier dev --exp S3_E001 --no-figure --title "tên ngắn"
python tools/exp_summary.py
```

Trong bash trên máy này: `export PATH="$HOME/.cargo/bin:$PATH"` trước khi gọi `cargo`.

## Quy tắc cứng

- **Không sửa** `checker/` (đóng băng, là nguồn sự thật về hợp lệ) và `dataset/official/`. Không chạy lại `tools/make_manifests.py` giữa phiên (đổi tập test).
- Tầng `holdout`: chỉ chạy một lần, cuối phiên, với `--confirm-holdout`; **không** dùng kết quả của nó để chọn hay đổi ý tưởng.
- Solver luôn ghi sẵn file output hợp lệ trước khi làm việc nặng; mọi lời giải phải qua checker, khe ≥ 1 mm.
- Ngân sách tính bằng lượng việc + seed cố định (PROTOCOL mục 2–3); bản nộp có đồng hồ thật `--deadline-s`. Chất lượng đứng trước tốc độ; nếu xong sớm, dùng tiếp thời gian còn lại.
- Cài thêm công cụ/thư viện, hay dùng lại mã nguồn mở: ghi vào `DECLARATIONS.md` (thể lệ yêu cầu khai báo trung thực, cả AI).
- Không commit file bí mật; không đụng `.claude/`, `CONTEXT.md` ở gốc (git-ignored), `archived docs/`.
- Số đo phải đi kèm tầng, effort, seed, commit. Phân biệt "đo được" với "suy luận". Một cải thiện nằm trong mức nhiễu (xem đo hai seed) thì nói rõ là chưa phân biệt được.

## Khi nào dừng và báo người dùng

Hết ngân sách số thí nghiệm người dùng đặt; hoặc 5 lần HOÀN TÁC liên tiếp thuộc ≥ 2 hướng; hoặc hết ý tưởng có bằng chứng. Khi đó chạy mốc cuối phiên (PROTOCOL mục 6), cập nhật `experiments.md` (mục "Kết luận phiên") và `research/`, rồi báo.
