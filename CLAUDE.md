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

## Ghi nhớ phiên 4 (từ prompt người dùng 16/12/2026; đọc lại sau khi ngữ cảnh bị nén)

- **Ngân sách:** tối đa 15 thí nghiệm (`S4_E001`…). Mỗi thay đổi phải giữ **giờ thật lớn nhất < 100 s khi chạy một mình** (S3_E002: 72,3 s, `extra_017_many_vertices_0`).
- **Ưu tiên thay đổi cấu trúc**, không chỉnh tham số nhỏ. Ứng viên người dùng nêu (suy luận phiên 3): (1) xoay liên tục cục bộ cho mảnh đang chồng; (2) gỡ k bộ rồi tách lại n+1 cho test bộ to; (3) điểm xuất phát khác tile cho n_ub nhỏ; (4) ràng buộc trong-tấm trong hàm phạt.
- **Sàng lọc** biến thể trên file official chưa dùng (như phiên 3) được phép và không tốn suất, nhưng **không thay verdict**. Script: `out/s4/screen.py` (git-ignored; 40 file chưa thuộc manifest nào, seed 31).
- **Hướng mới trên nền riêng:** tối đa 3 thí nghiệm (luật 5b). Thay đổi chỉ nhằm an toàn thời gian: nhận nếu cận dưới CI95 ≥ −noise_margin và không có test xấu mới.
- **Không chạy lại val/hard/holdout cho S3_E002.** Mốc cuối phiên chỉ khi có bản mới: val + hard effort 1.0 (≤ 3 luồng), giờ thật `--jobs 1` các test chậm nhất, holdout đúng một lần `--confirm-holdout`. Không có bản mới thì bỏ qua và báo số cũ.
- **Thói quen bench:** luôn `--no-figure`; chỉ vẽ hình cho thí nghiệm GIỮ (`set_000943` + test đổi n nhiều nhất). Mỗi bảng kết quả có dòng giờ chạy mỗi test (giờ thật TB · lớn nhất / CPU TB · lớn nhất; số luồng). Test có giờ thật ≫ CPU là máy ngủ → chạy lại. Bench dài chạy nền. Không chạy solver khác song song khi bench effort 1.0 đang chạy.
- **Khi kết thúc:** cập nhật `experiments.md` (khối tóm tắt, "Kết luận phiên"), tạo `research/session4_findings.md`, báo người dùng ngắn gọn: bản tốt nhất, điểm dev/val/hard/holdout, giờ thật lớn nhất, hướng tiếp. **Không viết báo cáo PDF.**
- Tiến độ làm việc của phiên (phát hiện, trạng thái mã đang thử): xem `experiments.md` mục "Bước 0 (chuẩn bị phiên 4)" và các mục S4.

### Phiên 4 mở lại (16/12/2026, quyết định của người dùng)

- **PHIÊN 4 ĐÃ ĐÓNG (17/12/2026).** Bản chốt S4_E008; kết luận ở `experiments.md` mục "Kết luận phiên" và `research/session4_findings.md`. Dưới đây là ghi nhớ lịch sử.
- **Trạng thái (17/12/2026):** đã dùng 9/15 suất (S4_E009 khối 2–3 lần cặp: HOÀN TÁC ở sàng lọc 2148; chẩn đoán: khớp tấm và lưới gần tối ưu, nút thắt là mật độ cục bộ). S4_E006 (4 luồng độc lập: dev GIỮ, val HOÀN TÁC vì 85/100 chạm hạn trên laptop 4 nhân), S4_E007 (mặc định 2 luồng: val e1.0 GIỮ 0,8179), S4_E008 (luồng hợp tác: dev GIỮ 0,7938; giả lập e1.0 4 luồng 40 file 0,8118 → 0,8194) = bản tốt nhất, mặc định 2 luồng. Đa luồng cho ~+0,5–1 %; 0,83+ vẫn cần đổi cấu trúc lát. Chưa chạy val/hard/giờ thật/holdout cho E008 (chỉ cuối phiên; cần chốt số luồng theo máy chấm). S4_E010 (hướng lệch trục ở giai đoạn 2): HOÀN TÁC ở sàng lọc (2145/2151). Đã dùng 10/15 (giới hạn tự đặt). Sau E010 thử thêm (không tính suất, đều bỏ): gỡ-xếp lại theo cửa sổ, xếp từ tấm trống (cùng n với tile). 17/12 người dùng dừng phát triển và dừng mốc cuối (val 50/100, holdout chưa chạy); muốn đo trên 1000 test BTC ở phiên khác. Tổng hợp cho proposal: `research/proposal_brief.md`.
- **Đã cạn, không thử lại:** vá quanh khung tile (biến thể 1b, giai đoạn 2, seed/khởi động lại, xoay tinh, ô 2D cắt từ tile). Xem `research/session4_findings.md`.
- **Hướng chính khi mở lại:** dùng sparrow để **dựng khung** (tách chồng lấn trên ô tuần hoàn tự do chứa 1–4 bộ để tìm khối + lưới), tile chỉ để lát. Hướng phụ: sparrow thuần toàn tấm cho n_ub nhỏ; gỡ k bộ rồi tách lại. Nếu là nền riêng thì có tối đa 3 thí nghiệm (luật 5b).
- **Quy trình mới (bắt buộc; người dùng phàn nàn phiên 4 tốn ~3 giờ máy cho đo thorough mà chỉ tăng < 1 %):**
  - Vòng chính là sàng lọc 40 file (`out/s4/screen.py`, 3 seed, ~5 phút) → dev e0.1 để lấy verdict.
  - Chỉ lên val khi tăng rõ: ≥ ~10 bộ/40 file hoặc ≥ +0,01 trên dev.
  - **Không chạy mốc giữa phiên.** val/hard/giờ thật/holdout effort 1.0 chỉ chạy một lần ở cuối phiên.
  - Thay đổi chỉ thấy ở effort 1.0 thì sàng lọc 40 file ở e1.0 (1 luồng) trước.
  - Luôn ghi `--effort 1.0` cho val/hard/holdout (mặc định tầng val là 0.3) và kiểm dòng `effort` ở đầu log.
  - Ưu tiên nhiều thí nghiệm thăm dò cấu trúc hơn là đo kỹ một thay đổi nhỏ.

## Khi nào dừng và báo người dùng

Hết ngân sách số thí nghiệm người dùng đặt; hoặc 5 lần HOÀN TÁC liên tiếp thuộc ≥ 2 hướng; hoặc hết ý tưởng có bằng chứng. Khi đó chạy mốc cuối phiên (PROTOCOL mục 6), cập nhật `experiments.md` (mục "Kết luận phiên") và `research/`, rồi báo.
