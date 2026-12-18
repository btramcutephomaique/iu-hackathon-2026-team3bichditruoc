# Các hướng khả thi (đã kiểm tra link ngày 2026-12-17)

Ghi chú: "cận trên" n_ub = floor(L·W/A) trên dev set là 6–44 bộ; baseline hiện đạt ~75% n_ub.

## A. Overlap minimization + separation (state of the art)
- Gardeyn & Vanden Berghe et al., *An open-source heuristic to reboot 2D nesting research* (sparrow), 2025 — https://arxiv.org/abs/2509.13329 · code (MIT, Rust): https://github.com/JeroenGar/sparrow
  Ý chính: cho phép chồng lấn, phạt chồng lấn, guided local search đẩy mảnh tách nhau; khi hợp lệ thì thu hẹp strip. Với bài ta: đổi "strip ngắn nhất" → "thêm 1 bộ rồi tách", giữ nghiệm hợp lệ tốt nhất.
- Egeblad, Nielsen, Odgaard, *Fast neighborhood search for two- and three-dimensional nesting problems*, EJOR 183 (2007) — https://di.ku.dk/forskning/Publikationer/tekniske_rapporter/tekniske-rapporter-2003/03-03.pdf
- Imamichi, Yagiura, Nagamochi, *An iterated local search algorithm based on nonlinear programming for the irregular strip packing problem*, Discrete Optimization (2009) — https://www.amp.i.kyoto-u.ac.jp/tecrep/abst/2007/2007-009.html
- Leung, Lin, Zhang, *Extended local search algorithm based on nonlinear programming for 2D irregular strip packing*, Computers & OR (2012) — https://doi.org/10.1016/j.cor.2011.05.025
- Elkeran, *A new approach for sheet nesting problem using guided cuckoo search and pairwise clustering*, EJOR 231 (2013) — https://ideas.repec.org/a/eee/ejores/v231y2013i3p757-769.html  (ghép cặp mảnh trước khi xếp — hợp với bài nhiều bộ giống nhau)
- Umetani et al., *Solving irregular strip packing problems with free rotations using separation lines* — https://arxiv.org/abs/1707.07177  (xoay tự do, đúng với đề cho xoay 0–360°)

## B. Lõi hình học / collision detection
- Gardeyn & Wauters, jagua-rs — https://arxiv.org/abs/2508.08341 · https://github.com/JeroenGar/jagua-rs · crate: https://docs.rs/crate/jagua-rs
  Có thể thay raster của baseline bằng jagua-rs (quadtree + collision exact) mà không đổi checker.

## C. Tile lặp (ý tưởng chưa kiểm chứng)
Tối ưu 1 "ô" chứa k bộ (có thể ghép 2 bộ xoay 180°), rồi lặp ô dọc chiều dài 6000 mm; dùng làm khởi tạo cho A. Liên quan: Elkeran 2013 (pairwise clustering).

## D. Constructive NFP / bottom-left-fill (baseline, fallback)
- Bennell & Oliveira, *The geometry of nesting problems: A tutorial*, EJOR 184 (2008) — https://cs-gent.cs.kuleuven.be/vakgroepcw/sites/cs-gent.cs.kuleuven.be/files/nesting_problems_tutorialEJOR-184-2008.pdf
- Burke, Hellier, Kendall, Whitwell, *Complete and robust no-fit polygon generation for the irregular stock cutting problem*, EJOR 179 (2007) — https://ideas.repec.org/a/eee/ejores/v179y2007i1p27-49.html

## E. Mô hình toán (chỉ để tính cận / heuristic thô)
- Leão, Toledo, Oliveira, Carravilla, Alvarez-Valdés, *Irregular packing problems: A review of mathematical models*, EJOR 282 (2020) — https://repositorio-aberto.up.pt/bitstream/10216/84291/2/137203.pdf
- Lastra-Díaz & Ortuño, *A parallel branch-and-bound-and-prune algorithm for irregular strip packing with discrete rotations* (dotted-board), 2025 — https://arxiv.org/abs/2503.21009
- MIP trong đề cương dự án: https://arxiv.org/abs/2206.00032
