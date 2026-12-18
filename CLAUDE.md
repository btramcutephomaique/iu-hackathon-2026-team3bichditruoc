# CLAUDE.md: nghiên cứu solver xếp rập (IT Hackathon 2026), phiên 5

Bạn là agent nghiên cứu của đội. Nhánh: `research/s5` (không merge vào `main`, không push trừ khi người dùng bảo). Trả lời người dùng bằng **tiếng Việt**.

> **PHIÊN 6 (từ 18/12/2026):** nhánh `research/s6`, mã thí nghiệm `S6_Exxx`. Hướng, baseline và các bước nằm ở `docs/KICKSTART_S6.md` (đọc nó ngay sau PROTOCOL). Luật bên dưới vẫn đúng; chỗ nào nói "phiên 5/`research/s5`/`S5_`" thì đọc là phiên 6. Mốc cuối phiên chỉ chạy khi người dùng xác nhận.

## Đọc theo thứ tự

1. `docs/PROTOCOL.md`: luật đo, tầng test, verdict, mốc, điều kiện dừng, môi trường. **Nguồn sự thật.**
2. `experiments.md`: khối tóm tắt ở đầu, rồi mục thí nghiệm gần nhất ("Ý tưởng tiếp").
3. `research/session4_findings.md` (phiên 4: bản tốt nhất S4_E008; nhật ký đầy đủ `research/session4_experiments.md`, đọc kỹ "Kết luận phiên", "Không nên thử lại"), `research/proposal_brief.md` (tổng hợp phiên 1–4), `research/literature_candidates.md` (khảo sát tài liệu cuối phiên 4), rồi khi cần: `research/session3_findings.md`, `session2_findings.md`, `session1_findings.md`, `research/nesting_sota_2026.md` (sparrow mục 2.1).
4. `docs/CONTEXT.md` (đề bài rút gọn; đề gốc `docs/De_thi_IT_Hackathon_2026.docx`).
5. Chỉ khi cần viết báo cáo: `docs/REPORT_GUIDE.md`.

## Vòng lặp (chi tiết ở PROTOCOL mục 7)

Phiên 5 xuất phát từ S4_E008 (tile E010 → giai đoạn 1b nén cột → giai đoạn 2 tách chồng lấn kiểu sparrow `solver/src/sep.rs`, luồng hợp tác). Hướng của phiên: chờ người dùng chốt (xem "Ghi nhớ phiên 5"). Mã thí nghiệm `S5_E001`, `S5_E002`… (thư mục `experiments/S5_*`, tag cùng tên). Chọn **một** thay đổi, ghi giả thuyết **và một lý do nó có thể sai**, ghi dự đoán số và điều kiện hủy → sửa code → `cargo build --release` → commit → `bench.py` tầng `smoke` rồi `dev` → làm theo dòng `VERDICT:` (GIỮ / HOÀN TÁC) → viết mục thí nghiệm trong `experiments.md` (mẫu trong file) → `python tools/exp_summary.py` → commit, gắn tag `S5_Exxx`. Verdict lấy từ script, không tự diễn giải lại. Mốc giữa/cuối phiên: PROTOCOL mục 6.

## Lệnh hay dùng

```powershell
python tools/check_env.py
cd solver; cargo build --release; cd ..
python bench.py --solver solver/target/release/tile_solver.exe --tier smoke
python bench.py --solver solver/target/release/tile_solver.exe --tier dev --exp S5_E001 --no-figure --title "tên ngắn"
python tools/exp_summary.py
```

Trong bash trên máy này: `export PATH="$HOME/.cargo/bin:$PATH"` trước khi gọi `cargo`.

## Quy tắc cứng

- **Không sửa** `checker/` (đóng băng, là nguồn sự thật về hợp lệ) và `dataset/official/`. Không chạy lại `tools/make_manifests.py` giữa phiên (đổi tập test).
- Tầng `holdout`: chỉ chạy một lần, cuối phiên, với `--confirm-holdout`; **không** dùng kết quả của nó để chọn hay đổi ý tưởng. Holdout chưa chạy cho S4_E008 (suất còn nguyên): chạy một lần cho bản tốt nhất cuối phiên 5.
- Solver luôn ghi sẵn file output hợp lệ trước khi làm việc nặng; mọi lời giải phải qua checker, khe ≥ 1 mm.
- Ngân sách tính bằng lượng việc + seed cố định (PROTOCOL mục 2–3); bản nộp có đồng hồ thật `--deadline-s`. Chất lượng đứng trước tốc độ; nếu xong sớm, dùng tiếp thời gian còn lại.
- Cài thêm công cụ/thư viện, hay dùng lại mã nguồn mở: ghi vào `DECLARATIONS.md` (thể lệ yêu cầu khai báo trung thực, cả AI).
- Không commit file bí mật; không đụng `.claude/`, `CONTEXT.md` ở gốc (git-ignored), `archived docs/`.
- Số đo phải đi kèm tầng, effort, seed, commit. Phân biệt "đo được" với "suy luận". Một cải thiện nằm trong mức nhiễu (xem đo hai seed) thì nói rõ là chưa phân biệt được.

## Ghi nhớ phiên 5 (chuẩn bị 17/12/2026)

- **Hướng và tài nguyên:** chờ người dùng nêu (người dùng báo có tài nguyên mới). Chưa đặt ngân sách số thí nghiệm.
- **Kết luận phiên 4 cần nhớ:** "tile + vá bằng tách chồng lấn" đã chạm trần ở 2 phút trên laptop (~0,82 val). Ngân sách ×2 chỉ +0,34 %; 4 luồng hợp tác +0,76 % (giả lập). Mọi ứng viên trong `research/literature_candidates.md` đã đo hoặc tự xếp ≈ 0. Danh sách "Không nên thử lại" ở `experiments.md`.
- **Quy trình (giữ từ phiên 4, bắt buộc):**
  - Vòng chính: sàng lọc 40 file (`out/s4/screen.py`, git-ignored; 3 seed, ~5–10 phút) → dev e0.1 lấy verdict.
  - Chỉ lên val khi tăng rõ: ≥ ~10 bộ/40 file hoặc ≥ +0,01 trên dev. val/hard/giờ thật/holdout effort 1.0 chỉ một lần cuối phiên.
  - Luôn ghi `--effort 1.0` cho val/hard/holdout và kiểm dòng `effort` ở đầu log.
  - Không chép đè file chạy mà phiên khác đang dùng; sàng lọc bản thử bằng `SOLVER_EXE=<file riêng>`.
  - Luôn `--no-figure`; chỉ vẽ hình cho thí nghiệm GIỮ. Mỗi bảng kết quả có dòng giờ chạy (giờ thật TB · lớn nhất / CPU TB · lớn nhất; số luồng). Giờ thật ≫ CPU là máy ngủ → chạy lại.
- **Khi kết thúc:** cập nhật `experiments.md` (khối tóm tắt, "Kết luận phiên"), tạo `research/session5_findings.md`, báo người dùng ngắn gọn. Không viết báo cáo PDF.

## Khi nào dừng và báo người dùng

Hết ngân sách số thí nghiệm người dùng đặt; hoặc 5 lần HOÀN TÁC liên tiếp thuộc ≥ 2 hướng; hoặc hết ý tưởng có bằng chứng. Khi đó chạy mốc cuối phiên (PROTOCOL mục 6), cập nhật `experiments.md` (mục "Kết luận phiên") và `research/`, rồi báo.
