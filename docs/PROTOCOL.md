# Giao thức nghiên cứu (phiên 6, nhánh `research/s6`; luật đo giữ nguyên từ phiên 2, thêm mục 5c)

Tài liệu này là **nguồn sự thật** về cách đo và cách quyết định. Mọi con số và quy tắc ở đây khớp với `bench.py`, `tools/benchlib.py`, `bench/config.json` (nếu có). Muốn đổi quy tắc: sửa code **và** tài liệu này trong cùng một commit, ghi lý do vào `experiments.md`.

## 1. Bài toán và mục tiêu

Tấm vải 6000 × 1500 mm; một "bộ" là danh sách mảnh (đa giác, có thể lõm, hoặc hình tròn) kèm `quantity`. Xếp được nhiều bộ hoàn chỉnh nhất. Xoay tự do, không lật, khe giữa mọi cặp mảnh ≥ 1 mm, tối đa 2 phút mỗi test. Xếp hạng theo `WA = L·W − n·A_bộ` (nhỏ hơn là tốt), hòa thì chạy nhanh hơn thắng. Chi tiết đề: `docs/CONTEXT.md`.

Hướng phiên 5: chờ người dùng chốt, xuất phát từ S4_E008 (mã `S5_Exxx`). Hướng phiên 4: tiếp tục **lai** từ S3_E002 (mã `S4_Exxx`), ưu tiên thay đổi cấu trúc của giai đoạn 2 (xem `research/session3_findings.md`). Hướng phiên 3: **lai**: giữ tile E010 làm giai đoạn 1, giai đoạn 2 dùng thời gian còn lại để tối ưu chồng lấn kiểu sparrow (thêm bộ n+1 cho chồng tạm, tách bằng dời/xoay từng mảnh, phạt GLS), nhận bộ mới khi hết chồng và khe ≥ 1 mm. Mã thí nghiệm phiên 3: `S3_Exxx`. Hướng phiên 2 (tham khảo): **lát gạch (tile)**. Dựng một khối gọn (1 bộ, hoặc 2 bộ xoay 180° đan nhau), tìm vector tịnh tiến nhỏ nhất giữ khe ≥ 1 mm, lát khối lên tấm rồi lấp phần rìa bằng greedy. Lõi viết bằng **Rust** (`solver/`), công cụ đo bằng Python. Phiên 1 (Python, bottom-left fill) nằm ở `archive/session1/`, tóm tắt ở `research/session1_findings.md`.

## 2. Hợp đồng CLI của solver

```
<solver> INPUT.json OUTPUT.json --effort F --seed N [--deadline-s S]
```

- `--effort F`: hệ số **lượng việc** tối đa (1.0 = bản nộp). Ngân sách tính bằng lượng việc (số ứng viên đã thử, số lần kiểm tra va chạm...), **không** bằng giây.
- `--seed N`: hạt giống. Cùng (input, effort, seed) phải cho **cùng output**, bất kể máy đang bận hay rảnh (trừ khi chạm `--deadline-s`).
- `--deadline-s S`: hạn đồng hồ cứng (mặc định 100 s). Chạm hạn thì ghi bố cục tốt nhất đang có rồi thoát. Đây là lưới an toàn của bản nộp, không phải cơ chế điều khiển thuật toán.
- Dòng cuối của stderr (tùy chọn nhưng nên có): `STATS {"work":<số>,"cpu_s":<giây CPU>,"deadline_hit":<bool>}`.
- Luôn ghi file output hợp lệ (kể cả rỗng `{"placements":[]}`) trước khi làm việc nặng; không bao giờ để lại file hỏng.
- Solver cũ không biết các đối số này: chạy bench với `--legacy`.

Ví dụ: `python bench.py --solver solver/target/release/tile_solver.exe --tier dev --exp E001 --title "tile T0"`.

Hiện `solver/src/main.rs` mới là khung (thực hiện đúng hợp đồng, xuất n = 0). E001 là viết thuật toán thật.

## 3. Thời gian: vì sao đo bằng lượng việc

Chạy song song nhiều test làm các tiến trình tranh CPU; nếu ngân sách tính bằng giây thì tải máy làm đổi kết quả. Ngân sách tính bằng **lượng việc** + seed cố định thì kết quả không phụ thuộc tải, chỉ thời lượng thay đổi. Vì thế khi nghiên cứu được chạy `--jobs 7` (máy 8 CPU) an toàn.

Đây **không** phải đánh đổi chất lượng lấy tốc độ cho bản nộp:
- **effort thấp** (smoke/dev = 0.1, val = 0.3) chỉ dùng để *so sánh phương án*. Hai bản đều chạy ở cùng effort nên so sánh công bằng. Rủi ro: một ý tưởng chỉ có lợi khi chạy lâu sẽ bị bỏ sót ở effort thấp, nên có tầng `val` effort cao hơn và mốc cuối phiên ở effort 1.0.
- **effort 1.0 + đồng hồ thật** là bản nộp. Mốc giữa/cuối phiên (mục 6) chạy ở effort 1.0 và đo giờ thật bằng `--jobs 1` cho các test chậm nhất. Nếu một test chạm hạn `deadline_hit` thì kết quả đó đã bị cắt, và phải sửa solver (giảm lượng việc tối đa hoặc làm nhanh hơn).
- Phần tăng tốc khi nghiên cứu đến từ (a) chạy song song, (b) effort thấp, (c) dừng sớm khi chắc chắn thua, (d) Rust nhanh hơn Python; **không** từ việc bỏ qua giới hạn 120 s của bản nộp.

**Chất lượng đứng trước tốc độ ở bản nộp.** Điểm xếp hạng là WA; chạy nhanh chỉ để phân thắng bại khi WA bằng nhau. Nếu tile xong sớm thì phần thời gian còn lại phải được dùng tiếp (thử nhiều khối hơn, thử n+1 bộ, lấp rìa bằng tìm kiếm), không dừng sớm để "cho nhanh". Máy chấm có thể chậm hơn máy này nên giữ `--deadline-s` (~100 s) làm chốt an toàn.

Ở bước đầu tiên, agent phải **đo** (không giả định) lượng việc để tile hội tụ và hiệu chỉnh "effort 1.0" sao cho test chậm nhất ≤ ~90 s giờ thật khi chạy một mình. Ghi kết quả vào `experiments.md`.

## 4. Các tầng test

Manifest sinh bởi `python tools/make_manifests.py` (seed cố định 2026; **không chạy lại giữa phiên**, vì nó đổi tập test). Báo cáo phân phối và kiểm tra rời nhau: `bench/manifests_report.txt`.

| Tầng | Số test | Dùng để | Effort mặc định | Loại verdict |
|---|---|---|---|---|
| `smoke` | 8 | cổng kiểm tra nhanh: không crash, hợp lệ, đúng giờ (có ca toàn tròn, 256 đỉnh, 1 loại ×40, tile hoàn hảo) | 0.1 | ĐẠT / KHÔNG ĐẠT |
| `dev` | 40 | **quyết định** mỗi thí nghiệm: 9 test "đuôi" (min/max từng đặc trưng) + 31 medoid, trọng số = số file official mà medoid đại diện | 0.1 | GIỮ / HOÀN TÁC |
| `val` | 100 | xác nhận (medoid, rời `dev` và `holdout`) | 0.3 | GIỮ / HOÀN TÁC |
| `hard` | 81 | cổng độ bền: 16 official nặng nhất (nhiều mảnh lõm, bộ to, mảnh khổng lồ) + 45 `extra` + 20 `tile_cases` | 1.0 | ĐẠT / KHÔNG ĐẠT |
| `holdout` | 100 | **chỉ báo cáo**, giữ lại, chạy 1 lần cuối phiên, cần `--confirm-holdout`; mỗi lần chạy ghi vào `bench/holdout_log.json` | 1.0 | không áp dụng |
| `full` | 1065 | toàn bộ official + extra + tile_cases, chạy cuối phiên nếu còn thời gian | 1.0 | không áp dụng |

Đặc trưng dùng để chọn: log(n_ub), số mảnh, log(1 + đỉnh lõm), tỉ lệ mảnh lớn nhất so với bộ, số loại. `n_ub = ⌊L·W / A_bộ⌋` là cận trên số bộ theo diện tích. (Đặc trưng `ratio` của phiên 1 = diện tích bộ / diện tích tấm chính là 1/n_ub, nên không thêm n_ub riêng.)

Lưu ý: trong `dev`, 9 test đuôi có trọng số 1 còn medoid có trọng số bằng kích thước cụm (hàng chục), nên điểm trung bình có trọng số hầu như do các test điển hình quyết định. Điểm của nhóm đuôi được in riêng ở dòng "nhóm đuôi (tail)" và "theo nhóm"; nhìn nó trước khi chốt một thay đổi có vẻ "chỉ hại test đuôi".

Test nào cũng chấm bằng `checker/checker.py` (đóng băng, **không sửa**). Test không hợp lệ / timeout / crash tính n = 0 (đúng luật đề: WA = L·W).

## 5. Thước đo và quy tắc verdict

- Điểm một test: `score = n / n_ub` (0 nếu hỏng). Chuẩn hóa để test có n_ub lớn không át test nhỏ.
- So sánh **ghép cặp** với mốc đã lưu (`bench/baseline/<tầng>_e<effort>.json`, được commit): chênh lệch điểm từng test, trung bình có trọng số, khoảng tin cậy 95% bằng bootstrap (2000 lần, seed 2026), số test tăng/bằng/giảm theo n.
- **Tầng quyết định (`dev`, `val`):** GIỮ nếu **không có test xấu mới** (test từng hợp lệ nay hỏng/timeout/crash) **và** chênh lệch trung bình > 0 **và** một trong hai:
  - (a) cận dưới của khoảng tin cậy > `noise_margin` (mặc định 0.0), hoặc
  - (b) không test nào giảm n **và** số test tăng ≥ `min_wins_if_no_losses` (mặc định 3).
  Ngược lại HOÀN TÁC. Chưa có mốc thì GIỮ (lần chạy đó là mốc cơ sở).
- **Dừng sớm** (chỉ ở tầng quyết định có mốc): sau ≥ 12 test, nếu cận **trên** của khoảng tin cậy < 0 hoặc có ≥ 3 test xấu mới thì dừng và HOÀN TÁC ngay. Thứ tự test được xáo cố định để dừng sớm không lệch theo thứ tự manifest.
- **Tầng cổng (`smoke`, `hard`):** ĐẠT nếu mọi test hợp lệ và không timeout/crash.
- `bench.py` luôn in dòng cuối `VERDICT: ...`; không tự diễn giải khác. Khi GIỮ/ĐẠT, mốc được ghi đè (trừ `--no-save`).
- **Đo nhiễu:** chạy bản baseline với `--seed 1` (lập mốc), rồi chạy lại cùng solver với `--seed 2 --no-save`. Chênh lệch trung bình và khoảng tin cậy in ra là mức nhiễu của seed; nếu |Δ| đáng kể hãy đặt `noise_margin` trong `bench/config.json` bằng mức đó. Với solver tất định theo seed, hai lần chạy cùng seed phải giống hệt nhau.
- Đổi tập test hoặc đổi cách chấm (hiếm): phải dùng `--reset-baseline`, ghi lý do vào `experiments.md`.

## 5b. Luật bổ sung (người dùng chốt 15/12/2026, áp dụng từ phiên 3)

- **Hướng mới trên nền riêng:** tối đa 3 thí nghiệm; sau 3 lần chưa có VERDICT GIỮ so với bản tốt nhất chính thức thì bỏ hướng, quay về bản chính thức. Trước khi mở nền phải ghi vì sao bản đầu có thể yếu và thí nghiệm nào dự kiến khắc phục. Bản tốt nhất chính thức không bao giờ bị thay bằng bản kém hơn.
- **Thay đổi chỉ nhằm an toàn thời gian:** nhận nếu cận dưới CI95 ≥ −noise_margin và không có test xấu mới.

## 5c. So sánh nhiều seed (phiên 6, 18/12/2026)

Solver phiên 6 (block_solver v2, `solver_cpp/`) bị chặn theo **giờ thật** và đa luồng nên không tái lập theo seed: một lượt dev e1.0 lệch ~0,0036 điểm giữa hai seed (S6_E001 vs S6_E001b). Vì vậy:

- Mọi so sánh dev e1.0 có ít nhất **2 seed mỗi bên**, chạy `--threads 4 --jobs 1 --no-save` (không ghi đè `bench/baseline/`).
- Verdict: `python tools/seed_verdict.py --a <ứng viên seed1> <seed2> --b <mốc seed1> <seed2>`. Công cụ gộp trung bình n và score từng test rồi gọi đúng `bench.decide()` (luật mục 5), với `noise_margin` = `verdict.noise_margin_seeds` (0,0025 = 0,0036/√2) trong `bench/config.json`. Dòng `VERDICT:` của nó thay cho dòng của `bench.py` ở các lượt này.
- Thay đổi chỉ nhằm vận hành/an toàn (mục 5b): nhận nếu cận dưới CI95 ≥ −noise_margin_seeds và không có test xấu mới.

## 6. Mốc kiểm tra (milestone)

- **Giữa phiên:** sau **3 lần GIỮ** hoặc **10 thí nghiệm** kể từ mốc trước (cái nào đến trước), hoặc khi một thay đổi làm đổi cấu trúc thời gian (thêm giai đoạn lặp mới, đổi cách tính work):
  1. `python bench.py --solver ... --tier val --effort 1.0 --exp Exxx_val` (effort 1.0: **tối đa 3 luồng**, 4 luồng làm nhiều test chạm hạn 100 s ở phiên 3);
  2. `python bench.py --solver ... --tier hard --exp Exxx_hard`;
  3. đo giờ thật các test chậm nhất: `python bench.py --solver ... --tier bench/last_slowest.json --effort 1.0 --jobs 1 --exp Exxx_time` (file này do `bench.py` tự ghi sau mỗi lần chạy: 10 test chậm nhất theo CPU). Mọi test phải < 120 s, mục tiêu < 100 s.
  Ghi bảng kết quả vào mục "Mốc" của `experiments.md`.
- **Cuối phiên (bắt buộc):** `val` + `hard` ở effort 1.0, đo giờ thật như trên, `holdout` đúng một lần (`--confirm-holdout`), tùy chọn `--tier full`. Holdout chỉ chạy cho bản **mới** của phiên; bản đã có số holdout (S3_E002: 0,8094, M2 phiên 3) không chạy lại. Nếu phiên không có bản mới tốt hơn thì bỏ qua holdout, và cũng không chạy lại val/hard cho bản cũ. Sau đó cập nhật `research/` và viết phần "Kết luận phiên" trong `experiments.md`.
- Kết quả `holdout` **không** được dùng để chọn hay đổi ý tưởng.

## 7. Vòng lặp một thí nghiệm

1. Đọc `experiments.md` (khối tóm tắt) và đoạn "Ý tưởng tiếp" của thí nghiệm trước. Chọn **một** thay đổi, nêu giả thuyết **và một lý do nó có thể sai**.
2. Sửa code, `cargo build --release`, commit (cây git phải sạch khi chạy bench để kết quả gắn với commit).
3. `smoke` (cổng) → `dev` (quyết định). Nếu GIỮ ở `dev` và đang ở mốc thì chạy thêm `val`.
4. Theo `VERDICT:` của `bench.py`. HOÀN TÁC thì `git revert`/reset code về commit trước (giữ kết quả `experiments/Exxx/` làm bằng chứng).
5. Viết mục thí nghiệm trong `experiments.md` (mẫu trong chính file đó), chạy `python tools/exp_summary.py`, commit.
6. Hình bố cục: `bench.py --exp Exxx` tự vẽ `experiments/Exxx/layout_<test>.png` (test cố định ở `bench/config.json`: `figure_test`, mặc định `set_000000`). Nhúng vào mục thí nghiệm.

Mỗi thay đổi chỉ đổi **một thứ** để quy được nguyên nhân. Mỗi thí nghiệm một commit, gắn tag `Exxx` (kể cả HOÀN TÁC: tag giữ lại mã đã thử, rồi `git revert` hoặc quay nhánh về commit trước). Số 3 GIỮ / 10 thí nghiệm là ước đoán chưa dựa trên số đo; chỉnh sau khi đo giờ thật của tile ở bước 0.

## 7b. Bước 0 (trước E001)

1. `python tools/check_env.py`; `python tools/make_manifests.py` đã chạy sẵn (không chạy lại).
2. **Mốc B0 Python trên `dev`:** `python bench.py --solver "python archive/session1/solve_b0.py" --legacy --tier dev --jobs 4 --exp B0 --title "B0 Python phiên 1"`. B0 dùng đồng hồ 90 s nên chạy tối đa 4 luồng; kết quả hơi thấp hơn khi chạy một mình (thiệt cho B0, ghi chú khi so). Lần chạy này thành mốc `dev_e0.1`, nên E001 (tile) được so ghép cặp với B0 và **bị HOÀN TÁC nếu không thắng B0** (điều kiện đã thống nhất). Làm tương tự cho `val` chỉ khi cần.
3. Thăm dò `jagua-rs`/`sparrow`: có làm được 1 mm chính xác không, định dạng JSON nhiều bản sao, có dùng làm kernel va chạm được không. Quyết định dùng hay tự viết kernel hình học, ghi vào `experiments.md` (mục "Bước 0").
4. Đo lượng việc để tile hội tụ và hiệu chỉnh "effort 1.0" (mục 3); đo nhiễu bằng hai seed (mục 5).

## 8. Khi nào dừng một phiên

Dừng, chạy mốc cuối phiên rồi báo người dùng khi gặp một trong các điều kiện:
- hết ngân sách số thí nghiệm do người dùng đặt trong prompt (mặc định 15);
- 5 lần HOÀN TÁC liên tiếp thuộc ít nhất 2 hướng khác nhau;
- không còn ý tưởng có bằng chứng (nếu chỉ còn đoán mò, ghi rõ vào `experiments.md` và dừng).

Không merge vào `main`, không push, không sửa `checker/`, không đụng tập `holdout` ngoài quy tắc trên.

## 9. Môi trường

- Máy: Windows 10, 8 CPU. Python 3.11 (numpy, shapely, matplotlib: `pip install -r requirements.txt`).
- Rust 1.100.1, toolchain `stable-x86_64-pc-windows-gnu` (cài bằng rustup; máy không có MSVC nên dùng GNU + `gcc` từ MSYS2 ucrt64 làm linker). Thêm `%USERPROFILE%\.cargo\bin` vào PATH của shell mới; trong bash: `export PATH="$HOME/.cargo/bin:$PATH"`.
- Kiểm tra mọi thứ: `python tools/check_env.py`. Build: `cd solver && cargo build --release`; file chạy: `solver/target/release/tile_solver.exe`.
- Crate đang dùng: `serde_json`, `cpu-time`. Thêm thư viện (ví dụ jagua-rs) thì ghi vào `DECLARATIONS.md` cùng giấy phép.
- Mọi công cụ/thư viện cài thêm và mã nguồn mở được dùng lại phải khai báo trong `DECLARATIONS.md` (thể lệ yêu cầu). Mã dùng cho vòng chung kết viết trước ngày mở đề phải được công khai và khai báo.

## 10. Bản đồ file

| Đường dẫn | Nội dung |
|---|---|
| `CLAUDE.md` | điểm vào cho agent |
| `docs/PROTOCOL.md` | tài liệu này |
| `docs/REPORT_GUIDE.md` | cách viết báo cáo cuối và danh sách hình |
| `docs/KICKSTART_PROMPT.md` | prompt khởi động vòng nghiên cứu |
| `docs/reference/BAO_CAO_SESSION1.pdf` | báo cáo phiên 1 (mẫu cho báo cáo mới) |
| `experiments.md`, `experiments/Exxx/` | nhật ký và kết quả thô/hình từng thí nghiệm |
| `bench.py`, `tools/benchlib.py` | bộ đo |
| `bench/manifests/`, `bench/baseline/`, `bench/manifests_report.txt` | tầng test và mốc |
| `tools/make_manifests.py`, `tools/exp_summary.py`, `tools/plot_layout.py`, `tools/check_env.py`, `tools/shelf_solver.py` | công cụ (`shelf_solver.py` chỉ để thử đường ống bench, không phải baseline) |
| `solver/` | crate Rust |
| `dataset/official/`, `dataset/extra/`, `dataset/tile_cases/` | 1000 + 45 + 20 file test |
| `research/` | ghi chú phương pháp (`nesting_sota_2026.md`) và kiến thức phiên 1 |
| `archive/session1/` | solver Python, bench cũ, nhật ký cũ (chỉ tham khảo) |
