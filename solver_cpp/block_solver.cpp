// block_solver: khối tuần hoàn (bước lặp được nén trực tiếp) -> lát tấm -> tách chồng lấn cho n+1, đa luồng.
//
//   block_solver INPUT.json OUTPUT.json [--effort F] [--seed N] [--deadline-s S] [--threads T] [--set khoá=giá_trị]...
//
// Công tắc (--set), để đo riêng từng hướng:
//   rot=0/1    xoay mịn 0,5 độ (0: chỉ 8 góc như bản cũ)
//   block=0/1  tối ưu khối tuần hoàn (0: n+1 khởi tạo từ lời giải legacy)
//   pair=0/1/2 khởi tạo khối bằng cặp xoay 180 độ (0 không, 1 mọi khối chẵn, 2 xen kẽ)
//   brick=0/1  lát gạch so le 2 hàng + quét góc nghiêng
//   small=0/1/2 n+1: tách mảnh lớn trước, nhét mảnh nhỏ sau (0 không, 1 luôn, 2 xen kẽ)
//   elite=0/1 thử lại n+1 từ lời giải gần khả thi nhất (xáo nhẹ), thay vì luôn làm lại từ đầu
//   pat=0/1   kiên nhẫn hơn khi chỉ còn ít mảnh va chạm;  thr=T số luồng (như --threads)
//   mmax=K     cỡ khối lớn nhất; frac=F phần thời gian cho khối; leg=F effort của bước legacy
#define PERIODIC_NO_MAIN
#include "main.cpp"
#include "engine.hpp"
#include <map>
#include <mutex>
#include <thread>

using namespace eng;

struct Opt {
    std::map<std::string, double> v{{"rot", 1}, {"block", 1}, {"pair", 2}, {"brick", 0}, {"small", 2},
                                    {"mmax", 4}, {"frac", 0.4}, {"leg", 0.04}, {"log", 0}, {"elite", 1}, {"pat", 1}, {"thr", 0}, {"ng", 40}, {"nl", 25}};
    double operator[](const char* k) const { return v.at(k); }
};

struct Block {
    int m = 0;
    double P = 0;
    std::vector<It> items;
    const char* how = "";
    double per_set() const { return P / m; }
};

struct Shared {
    std::mutex mu;
    std::atomic<int> best{0};
    std::vector<It> items;         // lời giải tốt nhất (góc theo bảng Lib)
    std::vector<Block> pool;
    struct Near { int goal; double res; std::vector<It> items; };
    std::vector<Near> near;  // gần khả thi, tốt nhất trước
    double t_best = 0;
    std::string how = "legacy";
};

struct Solver {
    const RawProblem& raw;
    const Args& args;
    const Opt& o;
    std::vector<Type> ty;
    Shared S;
    Clock clk;
    double L, W, set_area = 0, T_end;
    int per_set = 0, n_ub = 0;
    std::vector<int> big_first;
    // S5_E002: bố cục ngoài (--init, vd. đầu ra tile_solver), quy về lưới góc 0,5 độ gần nhất: điểm xuất phát n+1
    std::vector<It> ext;
    int ext_n = 0;
    double ext_err = 0;  // dịch chuyển lớn nhất do làm tròn góc (mm)

    Solver(const RawProblem& r, const Args& a, const Opt& op) : raw(r), args(a), o(op), L(r.L), W(r.W) {
        T_end = a.deadline_s * std::min(1.0, a.effort);
        for (const auto& p : raw.pieces) {
            Type t;
            t.qty = p.quantity;
            if (p.is_circle) {
                t.circ = true;
                t.radius = p.radius;
                t.area = PI * p.radius * p.radius;
                t.sf = std::sqrt(t.area);
            } else {
                for (auto [x, y] : p.vertices) t.orig.push_back({x, y});
                t.area = poly_area(t.orig);
                t.sf = std::sqrt(std::max(poly_area(convex_hull(t.orig)), 1e-9));
                t.simp = t.orig;
                for (double tol : {0.12, 0.05, 0.01}) {
                    auto s = simplify_outer(t.orig, tol);
                    if (!s.empty() && poly_area(s) < t.area + 0.5 * tol * 4 * t.sf) { t.simp = s; break; }
                }
                t.poles = compute_poles(t.orig, MAXP);
                t.phi = min_bbox_angle(t.orig);
            }
            set_area += t.area * t.qty;
            per_set += t.qty;
            ty.push_back(t);
        }
        n_ub = (int)((L + 1) * (W + 1) / set_area);
        for (int i = 0; i < (int)ty.size(); ++i) big_first.push_back(i);
        std::sort(big_first.begin(), big_first.end(), [&](int a, int b) { return ty[a].sf > ty[b].sf; });
    }

    // Kiểm tra lần cuối bằng ĐA GIÁC GỐC ở toạ độ sẽ in ra.
    std::vector<Form> final_forms(Lib& lib, const std::vector<It>& v) const {
        std::vector<Form> out;
        for (const auto& a : v) {
            const Shape& s = lib.get(a.t, a.r);
            Form f;
            if (s.circ) {
                f = Form::circle(s.rad);
                f.center = {a.x + s.rad, a.y + s.rad};
            } else {
                auto [sn, cs] = Form::exact_sincos(s.deg);
                for (const auto& p : ty[a.t].orig)
                    f.pts.push_back({cs * p.x - sn * p.y - s.off.x + a.x, sn * p.x + cs * p.y - s.off.y + a.y});
                for (size_t i = 0; i < f.pts.size(); ++i) {
                    P p = f.pts[i], q = f.pts[(i + 1) % f.pts.size()];
                    f.edges.push_back({p, q, std::min(p.x, q.x), std::min(p.y, q.y), std::max(p.x, q.x), std::max(p.y, q.y)});
                }
            }
            out.push_back(std::move(f));
        }
        return out;
    }
    bool valid(const std::vector<Form>& fs) const {
        struct Q { Shape s; BB b; };
        std::vector<Q> q(fs.size());
        for (size_t i = 0; i < fs.size(); ++i) {
            Shape& s = q[i].s;
            const Form& f = fs[i];
            s.circ = f.is_circle;
            s.rad = f.radius;
            BB b = f.is_circle ? BB{f.center.x - f.radius, f.center.y - f.radius, f.center.x + f.radius, f.center.y + f.radius} : BB::of_pts(f.pts);
            if (b.x0 < -1e-7 || b.y0 < -1e-7 || b.x1 > L + 1e-7 || b.y1 > W + 1e-7) return false;
            q[i].b = b;
            s.w = b.w();
            s.h = b.h();
            for (auto p : f.pts) s.pts.push_back({p.x - b.x0, p.y - b.y0});
            for (auto e : f.edges) s.e.push_back({{e.a.x - b.x0, e.a.y - b.y0}, {e.b.x - b.x0, e.b.y - b.y0}, e.x0 - b.x0, e.y0 - b.y0, e.x1 - b.x0, e.y1 - b.y0});
        }
        std::sort(q.begin(), q.end(), [](const Q& a, const Q& b) { return a.b.x0 < b.b.x0; });
        for (size_t i = 0; i < q.size(); ++i)
            for (size_t j = i + 1; j < q.size() && q[j].b.x0 < q[i].b.x1 + 2; ++j)
                if (too_close(q[i].s, q[j].s, q[j].b.x0 - q[i].b.x0, q[j].b.y0 - q[i].b.y0, GAP_CHECK)) return false;
        return true;
    }
    void write(const std::vector<It>& v, const std::vector<Form>& fs) const {
        std::string tmp = args.output + ".tmp";
        FILE* fp = std::fopen(tmp.c_str(), "wb");
        if (!fp) return;
        std::fputs("{\"placements\":[\n", fp);
        std::vector<int> seen(ty.size(), 0);
        for (size_t i = 0; i < v.size(); ++i) {
            int t = v[i].t, sid = seen[t]++ / ty[t].qty + 1;
            std::fprintf(fp, "%s{\"set_id\":%d,\"piece_id\":%s", i ? ",\n" : "", sid, json_escape(raw.pieces[t].id).c_str());
            if (fs[i].is_circle) std::fprintf(fp, ",\"center\":[%.10f,%.10f]}", fs[i].center.x, fs[i].center.y);
            else {
                std::fputs(",\"vertices\":[", fp);
                for (size_t k = 0; k < fs[i].pts.size(); ++k) std::fprintf(fp, "%s[%.10f,%.10f]", k ? "," : "", fs[i].pts[k].x, fs[i].pts[k].y);
                std::fputs("]}", fp);
            }
        }
        std::fputs("\n]}\n", fp);
        finish_atomic_write(fp, tmp, args.output);  // S5 Bước 0: thay std::rename (không ghi đè trên Windows)
    }
    // Giữ đúng n bộ đủ; nộp nếu tốt hơn.
    int sets_in(const std::vector<It>& v) const {
        std::vector<int> c(ty.size(), 0);
        for (auto& a : v) c[a.t]++;
        int n = 1 << 30;
        for (size_t t = 0; t < ty.size(); ++t) n = std::min(n, c[t] / ty[t].qty);
        return n;
    }
    bool offer(Lib& lib, std::vector<It> v, const std::string& how) {
        int n = sets_in(v);
        if (n <= S.best) return false;
        std::sort(v.begin(), v.end(), [](const It& a, const It& b) { return a.x < b.x; });
        std::vector<int> c(ty.size(), 0);
        std::vector<It> k;
        for (auto& a : v) if (c[a.t]++ < n * ty[a.t].qty) k.push_back(a);
        auto fs = final_forms(lib, k);
        if (!valid(fs)) { std::cerr << "LOI: loi giai khong qua kiem tra cuoi (" << how << ")\n"; return false; }
        std::lock_guard<std::mutex> lk(S.mu);
        if (n <= S.best) return false;
        S.items = k;
        S.how = how;
        S.t_best = clk.s();
        S.best = n;
        write(k, fs);
        if (o["log"] > 0) std::fprintf(stderr, "  [%.1fs] n=%d  %s\n", clk.s(), n, how.c_str());
        return true;
    }

    // ---------------------------------------------------------------- khối
    // Cặp 180 độ chặt nhất của một loại mảnh: vị trí (dx,dy) của bản xoay, cực tiểu diện tích bao lồi.
    struct PairU { int r; double dx, dy, ratio; };
    PairU best_pair(Lib& lib, int t) {
        PairU best{0, 0, 0, 1e300};
        for (int r : {0, NROT}) {
            const Shape &a = lib.get(t, r), &b = lib.get(t, Lib::rot180(r));
            for (int dir = 0; dir < 36; ++dir) {
                double th = dir * PI / 18, ux = std::cos(th), uy = std::sin(th), cx = (a.w - b.w) / 2, cy = (a.h - b.h) / 2;
                for (int sh = -4; sh <= 4; ++sh) {  // đường tiến song song lệch tâm
                    double ox = cx - uy * sh * 0.09 * a.w, oy = cy + ux * sh * 0.09 * a.h;
                    double hi = a.w + a.h + b.w + b.h, lo = 0, st = 0.02 * (a.w + a.h);
                    double v = 0;
                    while (v < hi && too_close(a, b, ox + v * ux, oy + v * uy, GAP)) { lo = v; v += st; }
                    double good = v;
                    for (int k = 0; k < 10; ++k) { double md = (lo + good) / 2; (too_close(a, b, ox + md * ux, oy + md * uy, GAP) ? lo : good) = md; }
                    double dx = ox + good * ux, dy = oy + good * uy;
                    std::vector<P> pts = a.pts;
                    for (auto p : b.pts) pts.push_back({p.x + dx, p.y + dy});
                    double ar = poly_area(convex_hull(pts));
                    if (ar < best.ratio) best = {r, dx, dy, ar};
                }
            }
        }
        best.ratio = 2 * ty[t].area / best.ratio;
        return best;
    }

    void seed_items(Engine& e, int copies, bool pairs, Stop& stop, Rand& rng) {
        for (int t : big_first) {
            int c = copies * ty[t].qty;
            if (pairs && !ty[t].circ && ty[t].area > 0.02 * set_area) {
                PairU p = best_pair(e.lib, t);
                for (; c >= 2; c -= 2) {  // đặt cả cặp như một khối cứng
                    double bv = 1e300;
                    It A, B;
                    int rb = p.r + (0);
                    for (int k = 0; k < 120 && !stop(); ++k) {
                        int q = rng.below(4) * (NROT / 4);
                        int ra = Lib::turn(rb, q), rr = Lib::rot180(ra);
                        const Shape &a0 = e.lib.get(t, rb), &b0 = e.lib.get(t, Lib::rot180(rb));
                        const Shape &a = e.lib.get(t, ra), &b = e.lib.get(t, rr);
                        if (!e.fits(t, ra)) continue;
                        // véc tơ giữa hai tham chiếu quay cùng góc q*90
                        double vx = p.dx + b0.ref.x - a0.ref.x, vy = p.dy + b0.ref.y - a0.ref.y;
                        for (int z = 0; z < q / (NROT / 4); ++z) { double h = vx; vx = -vy; vy = h; }
                        double ox = vx + a.ref.x - b.ref.x, oy = vy + a.ref.y - b.ref.y;
                        double ylo = std::max(0.0, -oy), yhi = std::min(e.CW - a.h, e.CW - b.h - oy);
                        if (yhi < ylo) continue;
                        double x = rng.f() * e.CL, y = ylo + rng.f() * (yhi - ylo);
                        int ia = (int)e.it.size();
                        e.push({t, ra, x, y});
                        e.push({t, rr, x + ox, y + oy});
                        double v = 0;
                        for (auto& cc : {e.coll[ia], e.coll[ia + 1]}) for (auto& z : cc) v += z.second;
                        if (v < bv) { bv = v; A = e.it[ia]; B = e.it[ia + 1]; }
                        for (int z = 0; z < 2; ++z) pop(e);
                        if (v == 0) break;
                    }
                    if (bv > 1e299) break;
                    e.push(A);
                    e.push(B);
                }
            }
            for (; c > 0; --c) e.insert(t, stop);
        }
    }
    static void pop(Engine& e) {
        int i = (int)e.it.size() - 1;
        e.unlink(i);
        e.gdel(i);
        e.it.pop_back(); e.sh.pop_back(); e.coll.pop_back(); e.wt.pop_back(); e.stamp.pop_back();
    }

    double min_period() {  // bề rộng nhỏ nhất đủ chứa mảnh lớn
        double mx = 0;
        for (auto& t : ty) {
            if (t.circ) { mx = std::max(mx, 2 * t.radius); continue; }
            double mn = 1e300;
            for (double d : {0.0, 90.0, t.phi, t.phi + 90}) {
                Form f = Form::from_poly(t.simp, d, {});
                if (f.h <= W) mn = std::min(mn, f.w);
            }
            mx = std::max(mx, mn);
        }
        return mx + GAP + 1e-6;
    }

    void swap_big(Engine& e, Rand& rng, int times) const {
        double lim = 0.3 * ty[big_first[0]].sf;
        int n = (int)e.it.size();
        for (int k = 0; k < times; ++k) {
            int a = rng.below(n), b = rng.below(n);
            for (int z = 0; z < 20 && ty[e.it[a].t].sf < lim; ++z) a = rng.below(n);
            for (int z = 0; z < 20 && (ty[e.it[b].t].sf < lim || e.it[a].t == e.it[b].t); ++z) b = rng.below(n);
            It A = e.it[a], B = e.it[b];
            const Shape &sa = *e.sh[a], &sb = *e.sh[b];
            double ax = A.x + sa.ref.x, ay = A.y + sa.ref.y, bx = B.x + sb.ref.x, by = B.y + sb.ref.y;
            e.set(a, A.r, e.fixx(sa, bx - sa.ref.x), e.fixy(sa, by - sa.ref.y));
            e.set(b, B.r, e.fixx(sb, ax - sb.ref.x), e.fixy(sb, ay - sb.ref.y));
        }
    }

    bool optimize_block(Lib& lib, int m, bool pairs, uint64_t seed, double until, Block& out) {
        Rand rng(seed);
        Stop stop{&clk, until};
        double Pmin = std::max(min_period(), m * set_area / W * 1.02);
        double Pc = std::max(Pmin, m * set_area / W / 0.76);
        int ng = (int)o["ng"], nl = (int)o["nl"];
        bool ok = false;
        std::vector<It> cur;
        while (!stop()) {
            Engine e(lib, Pc, W, true, GAP, rng.next(), m * per_set, o["rot"] > 0);
            seed_items(e, m, pairs, stop, rng);
            if (stop.hit) break;
            if (e.separate(2, 25, ng, nl, stop)) { ok = true; cur = e.it; break; }
            Pc *= 1.05;
        }
        if (!ok) return false;
        out = {m, Pc, cur, pairs ? "pair" : "don"};
        double shrink = 0.02;
        int fails = 0;
        while (!stop()) {
            double Pn = out.P * (1 - shrink);
            if (Pn < Pmin) { if (shrink < 1e-3) break; shrink /= 2; continue; }
            Engine e(lib, Pn, W, true, GAP, rng.next(), m * per_set, o["rot"] > 0);
            double cut = rng.f() * out.P;  // co đều, gốc ngẫu nhiên
            for (It a : out.items) {
                double x = std::fmod(a.x + cut, out.P) * (Pn / out.P);
                if (e.fits(a.t, a.r)) { e.push({a.t, a.r, x, a.y}); continue; }
                for (int q = 0; q < 40; ++q) {  // quá rộng so với chu kỳ mới: đổi hướng
                    int r = q < 20 ? Lib::turn(a.r, rng.below(61) - 30) : e.base_rot();
                    if (!e.fits(a.t, r)) continue;
                    const Shape &s0 = lib.get(a.t, a.r), &s1 = lib.get(a.t, r);
                    e.push({a.t, r, x + s0.ref.x - s1.ref.x, a.y + s0.ref.y - s1.ref.y});
                    break;
                }
            }
            if (e.it.size() != out.items.size()) { if (shrink < 1e-3) break; shrink /= 2; continue; }
            if (fails >= 2) {  // xáo trộn: đổi chỗ hai mảnh lớn khác loại
                swap_big(e, rng, 1 + fails / 4);
            }
            if (e.separate(fails >= 2 ? 2 : 1, 25, ng, nl, stop)) {
                out.P = Pn;
                out.items = e.it;
                fails = 0;
                shrink = std::min(0.02, shrink * 1.2);
            } else {
                ++fails;
                shrink = std::max(0.0025, shrink * 0.5);
            }
        }
        return true;
    }

    // ---------------------------------------------------------------- lát tấm
    // Lát phẳng theo x với chu kỳ P, bắt đầu ở pha s, chỉ giữ mảnh nằm trọn trong tấm.
    std::vector<It> tile(Lib& lib, const Block& b, double s) const {
        std::vector<It> v;
        for (auto a : b.items) {
            const Shape& q = lib.get(a.t, a.r);
            for (double x = std::fmod(a.x + s, b.P) - b.P; x + q.w <= L; x += b.P)
                if (x >= 0) v.push_back({a.t, a.r, x, a.y});
        }
        return v;
    }
    void offer_tiles(Lib& lib, const Block& b) {
        std::vector<It> bv;
        int bn = -1;
        for (int k = 0; k < 60; ++k) {
            auto v = tile(lib, b, b.P * k / 60);
            int n = sets_in(v);
            if (n > bn) { bn = n; bv = v; }
        }
        offer(lib, bv, "lat khoi m=" + std::to_string(b.m));
    }

    // Khởi tạo goal bộ từ khối: lấy goal/m chu kỳ, co/giãn x cho vừa tấm.
    std::vector<It> init_from_block(Lib& lib, const Block& b, int goal, Rand& rng, bool no_small) {
        double cut = rng.f() * b.P;
        std::vector<std::vector<It>> by(ty.size());
        int cps = goal / b.m + 3;
        for (auto a : b.items)
            for (int k = 0; k < cps; ++k) by[a.t].push_back({a.t, a.r, std::fmod(a.x + cut, b.P) + k * b.P, a.y});
        std::vector<It> v;
        for (size_t t = 0; t < ty.size(); ++t) {
            if (no_small && is_small((int)t)) continue;
            std::sort(by[t].begin(), by[t].end(), [](const It& a, const It& c) { return a.x < c.x; });
            for (int k = 0; k < goal * ty[t].qty; ++k) v.push_back(by[t][k]);
        }
        double x0 = 1e300, x1 = 0;
        for (auto& a : v) { const Shape& q = lib.get(a.t, a.r); x0 = std::min(x0, a.x + q.w / 2); x1 = std::max(x1, a.x + q.w / 2); }
        double span = goal * b.P / b.m, k = L / std::max(span, x1 - x0);
        for (auto& a : v) { const Shape& q = lib.get(a.t, a.r); a.x = std::clamp((a.x + q.w / 2 - x0) * k + (L - (x1 - x0) * k) / 2 - q.w / 2, 0.0, std::max(0.0, L - q.w)); }
        return v;
    }
    bool is_small(int t) const { return ty[t].sf < 0.25 * ty[big_first[0]].sf; }

    bool attempt(Lib& lib, std::vector<It> init, int goal, bool small_last, uint64_t seed, double until, const std::string& how, int swaps = 0) {
        Stop stop{&clk, until, &S.best, goal};
        Engine e(lib, L, W, false, GAP, seed, goal * per_set, o["rot"] > 0);
        e.patient = o["pat"] > 0;
        for (auto& a : init) e.push(a);
        if (swaps) swap_big(e, e.rng, swaps);
        int ng = (int)o["ng"], nl = (int)o["nl"];
        auto fill = [&](bool smalls) {
            std::vector<int> c(ty.size(), 0);
            for (auto& a : e.it) c[a.t]++;
            for (int t : big_first) {
                if (!smalls && is_small(t)) continue;
                for (int k = c[t]; k < goal * ty[t].qty && !stop(); ++k) e.insert(t, stop, 300);
            }
        };
        if (small_last) {
            fill(false);
            e.separate(1, 15, ng, nl, stop);
        }
        fill(true);
        if (stop.hit) return false;
        bool ok = e.separate(2, 40, ng, nl, stop);
        if (o["log"] > 1) std::fprintf(stderr, "  [%.1fs] thu n=%d %s -> %s (con %.1f, %llu luot)\n", clk.s(), goal, how.c_str(), ok ? "DUOC" : "khong", e.total(), (unsigned long long)e.sweeps);
        if (!ok && S.best < goal && o["elite"] > 0) {
            std::lock_guard<std::mutex> lk(S.mu);
            auto& N = S.near;
            N.erase(std::remove_if(N.begin(), N.end(), [&](const Shared::Near& q) { return q.goal <= S.best; }), N.end());
            N.push_back({goal, e.total(), e.it});
            std::sort(N.begin(), N.end(), [](const Shared::Near& a, const Shared::Near& b) { return a.res < b.res; });
            if (N.size() > 4) N.resize(4);
        }
        return ok && offer(lib, e.it, how);
    }

    // ---------------------------------------------------------------- gạch so le + nghiêng
    // Khối nửa tấm (tuần hoàn x, cao H), hàng k lệch k*s theo x và cách nhau dy(s); cả lưới nghiêng th độ.
    void brick(Lib& lib, int m, uint64_t seed, double until) {
        Rand rng(seed);
        double keepW = W;
        Solver sub(raw, args, o);
        sub.clk = clk;
        sub.W = keepW / 2;
        for (auto& t : ty) if (!t.circ) { Form f = Form::from_poly(t.simp, t.phi, {}); if (std::min(f.w, f.h) > sub.W) return; }
        Block b;
        if (!sub.optimize_block(lib, m, m % 2 == 0, rng.next(), until, b)) return;
        struct R { int n; double deg, s, dy; std::vector<It> v; } best{-1, 0, 0, 0, {}}, flat{-1, 0, 0, 0, {}};
        for (int si = 0; si < 24; ++si) {
            double s = b.P * si / 24;
            auto clash = [&](double dy) {
                for (auto& a : b.items) for (auto& c : b.items) {
                    const Shape &A = lib.get(a.t, a.r), &C = lib.get(c.t, c.r);
                    double dd = c.y + dy - a.y;
                    if (dd >= A.h + GAP) continue;
                    double dx = std::fmod(c.x + s - a.x, b.P);
                    for (int k = -2; k <= 2; ++k) if (too_close(A, C, dx + k * b.P, dd, GAP)) return true;
                }
                return false;
            };
            double bad = sub.W * 0.8, good = sub.W + GAP;
            for (int k = 0; k < 12; ++k) { double md = (bad + good) / 2; (clash(md) ? bad : good) = md; }
            double dy = good;
            for (int tb = -20; tb <= 20; ++tb) {  // nghiêng -10..10 độ, bước 0,5
                double th = tb * 0.5 * PI / 180, cs = std::cos(th), sn = std::sin(th);
                for (int ph = 0; ph < 12; ++ph) {
                    double ox = rng.f() * b.P, oy = tb == 0 && ph < 8 ? 0 : rng.f() * dy;
                    std::vector<It> v;
                    for (auto& a : b.items) {
                        const Shape& A = lib.get(a.t, a.r);
                        int r2 = A.circ ? 0 : Lib::turn(a.r, tb);
                        const Shape& B = lib.get(a.t, r2);
                        for (int row = -4; row <= 5; ++row) {
                            double ry = a.y + A.ref.y + row * dy + oy, bx = a.x + A.ref.x + row * s + ox;
                            for (int k = (int)std::floor((-bx - 400) / b.P); ; ++k) {
                                double rx = bx + k * b.P;
                                if (rx > L + 400) break;
                                double X = cs * rx - sn * ry - B.ref.x, Y = sn * rx + cs * ry - B.ref.y;
                                if (tb != 0) Y -= sn * L / 2;
                                if (X >= 0 && Y >= 0 && X + B.w <= L && Y + B.h <= W) v.push_back({a.t, r2, X, Y});
                            }
                        }
                    }
                    int n = sets_in(v);
                    if (n > best.n) best = {n, tb * 0.5, s, dy, v};
                    if (tb == 0 && si == 0 && n > flat.n) flat = {n, 0, 0, dy, v};
                }
            }
        }
        std::fprintf(stderr, "BRICK m=%d P/m=%.1f (nua tam) thang n=%d dy=%.1f | tot nhat n=%d goc=%.1f s=%.2f dy=%.1f\n",
                     m, b.per_set() / 2, flat.n, flat.dy, best.n, best.deg, best.s / b.P, best.dy);
        offer(lib, best.v, "gach so le");
        {   // đưa vào pool dưới dạng khối cao đủ tấm: 2 hàng, lệch s (chỉ khi thẳng và vừa W)
            Block f;
            f.m = 2 * m; f.P = b.P; f.how = "gach";
            for (int row = 0; row < 2; ++row)
                for (auto a : b.items) f.items.push_back({a.t, a.r, std::fmod(a.x + row * b.P / 2, b.P), a.y + row * sub.W});
            std::lock_guard<std::mutex> lk(S.mu);
            S.pool.push_back(f);
        }
    }

    // ---------------------------------------------------------------- bố cục ngoài (S5_E002)
    static void skip_to(const std::string& s, size_t& i, char c) { while (i < s.size() && s[i] != c) ++i; }
    static std::vector<double> nums_in_brackets(const std::string& s, size_t& i) {  // i tại '[' ngoài cùng
        std::vector<double> v;
        int depth = 0;
        for (; i < s.size(); ++i) {
            char c = s[i];
            if (c == '[') ++depth;
            else if (c == ']') { if (--depth == 0) { ++i; break; } }
            else if (c == '-' || c == '.' || (c >= '0' && c <= '9')) {
                char* e = nullptr;
                v.push_back(std::strtod(s.c_str() + i, &e));
                i = (size_t)(e - s.c_str()) - 1;
            }
        }
        return v;
    }
    void load_ext(const std::string& path) {
        std::ifstream f(path);
        if (!f) return;
        std::stringstream ss;
        ss << f.rdbuf();
        std::string s = ss.str();
        std::map<std::string, int> tid;
        for (int t = 0; t < (int)raw.pieces.size(); ++t) tid[raw.pieces[t].id] = t;
        Lib lib(ty);
        const std::string key = "\"piece_id\"";
        for (size_t i = s.find(key); i != std::string::npos; i = s.find(key, i)) {
            i += key.size();
            skip_to(s, i, '"');
            size_t j = s.find('"', i + 1);
            if (j == std::string::npos) return;
            auto it = tid.find(s.substr(i + 1, j - i - 1));
            if (it == tid.end()) { ext.clear(); return; }
            int t = it->second;
            i = j + 1;
            skip_to(s, i, '[');
            std::vector<double> v = nums_in_brackets(s, i);
            const Type& T = ty[t];
            if (T.circ) {
                if (v.size() != 2) { ext.clear(); return; }
                ext.push_back({t, 0, v[0] - T.radius, v[1] - T.radius});
                continue;
            }
            size_t nv = T.orig.size();
            if (v.size() != 2 * nv) { ext.clear(); return; }
            // góc quay (Procrustes quanh trọng tâm đỉnh), cùng thứ tự đỉnh như đề
            P g{0, 0}, h{0, 0};
            for (size_t k = 0; k < nv; ++k) { g.x += T.orig[k].x / nv; g.y += T.orig[k].y / nv; h.x += v[2 * k] / nv; h.y += v[2 * k + 1] / nv; }
            double sc = 0, ss2 = 0;
            for (size_t k = 0; k < nv; ++k) {
                double ax = T.orig[k].x - g.x, ay = T.orig[k].y - g.y, bx = v[2 * k] - h.x, by = v[2 * k + 1] - h.y;
                sc += ax * bx + ay * by; ss2 += ax * by - ay * bx;
            }
            double th = std::atan2(ss2, sc) * 180 / PI;
            auto wrap = [](double d) { d = std::fmod(d, 360.0); return d < 0 ? d + 360 : d; };
            int best_r = 0; double best_e = 1e300;
            for (int fam = 0; fam < 2; ++fam) {
                double d = wrap(th - (fam ? T.phi : 0.0));
                int k = (int)std::lround(d / (360.0 / NROT)) % NROT;
                double e = std::fabs(wrap(d - k * (360.0 / NROT) + 180) - 180);
                if (e < best_e) { best_e = e; best_r = fam * NROT + k; }
            }
            const Shape& sh = lib.get(t, best_r);
            auto [sn, cs] = Form::exact_sincos(sh.deg);
            // đặt sao cho trọng tâm đỉnh trùng: R(deg) g - off + (x, y) = h
            double x = h.x - (cs * g.x - sn * g.y - sh.off.x), y = h.y - (sn * g.x + cs * g.y - sh.off.y);
            double rmax = 0;
            for (auto& q : T.orig) rmax = std::max(rmax, std::hypot(q.x - g.x, q.y - g.y));
            ext_err = std::max(ext_err, rmax * best_e * PI / 180);
            x = std::clamp(x, 0.0, std::max(0.0, L - sh.w));
            y = std::clamp(y, 0.0, std::max(0.0, W - sh.h));
            ext.push_back({t, best_r, x, y});
        }
        ext_n = ext.empty() ? 0 : sets_in(ext);
        std::fprintf(stderr, "INIT %s: %d manh, n=%d, lech lam tron goc toi da %.2f mm\n", path.c_str(), (int)ext.size(), ext_n, ext_err);
    }

    // ---------------------------------------------------------------- luồng
    void worker(int id, int nthreads) {
        Lib lib(ty);
        Rand rng(args.seed * 1000003ULL + id * 7919ULL);
        if (id == 0 && o["leg"] > 0) {
            Args a = args;
            a.output = args.output + ".legacy";
            Prob pr = load_problem(args.input);
            Ctx ctx((uint64_t)(o["leg"] * WORK_FULL), std::min(args.deadline_s, T_end * 0.5), GAP);
            Best best;
            solve_all(a, pr, ctx, best);
            std::remove(a.output.c_str());
            std::vector<It> v;
            bool conv = true;
            for (auto& x : best.items) {
                double deg = pr.forms[x.t][x.r].angle;
                int r = x.r < 4 ? x.r * (NROT / 4) : NROT + (x.r - 4) * (NROT / 4);
                (void)deg;
                const Shape& s = lib.get(x.t, r);
                const Form& f = pr.forms[x.t][x.r];
                // hình đơn giản hoá có thể nhô < 0,12 mm: lấy theo toạ độ đỉnh gốc
                double ox = 0, oy = 0;
                if (!s.circ) {
                    auto [sn, cs] = Form::exact_sincos(s.deg);
                    P p = ty[x.t].orig[0];
                    ox = f.pts[0].x - (cs * p.x - sn * p.y - s.off.x);
                    oy = f.pts[0].y - (sn * p.x + cs * p.y - s.off.y);
                }
                v.push_back({x.t, r, x.x + ox, x.y + oy});
            }
            if (conv && best.n > 0) offer(lib, v, "legacy");
        }
        double T_blk = T_end * o["frac"];
        std::vector<int> ms;
        for (int m = 1; m <= (int)o["mmax"]; ++m)
            if (m * per_set <= 160 && m <= std::max(1, n_ub)) ms.push_back(m);
        if (ms.empty()) ms.push_back(1);
        bool use_blk = o["block"] > 0 && n_ub >= 3 && min_period() < L / 2;
        if (use_blk) {
            // cỡ 2,3,4,1 rồi lặp lại; mỗi luồng 2 khối
            static const int pref[] = {2, 4, 3, 2, 4, 3, 1, 2};
            int rounds = 2;
            for (int k = 0; k < rounds; ++k) {
                double now = clk.s(), until = now + (T_blk - now) / (rounds - k);
                if (until - now < 0.2) break;
                int m = std::min(pref[(id + k * nthreads) % 8], ms.back());
                bool pr = m % 2 == 0 && (o["pair"] == 1 || (o["pair"] == 2 && ((id / 2 + k) & 1) == 0));
                if (o["brick"] > 0 && k == 1 && id == nthreads - 1) { brick(lib, 1 + (n_ub > 8 && per_set <= 30), rng.next(), until); continue; }
                Block b;
                if (!optimize_block(lib, m, pr, rng.next(), until, b)) continue;
                offer_tiles(lib, b);
                std::lock_guard<std::mutex> lk(S.mu);
                S.pool.push_back(b);
                if (o["log"] > 0) std::fprintf(stderr, "  [%.1fs] khoi m=%d %s P/m=%.2f mat do=%.4f\n", clk.s(), m, b.how, b.per_set(), set_area / W / b.per_set());
            }
        }
        if ((double)std::max(1, (int)S.best) * per_set > 2500) return;
        for (int k = 0; clk.s() < T_end; ++k) {
            int goal = S.best + 1;
            if (goal > n_ub) break;
            std::vector<Block> pool;
            std::vector<It> cur;
            {
                std::lock_guard<std::mutex> lk(S.mu);
                pool = S.pool;
                cur = S.items;
                goal = std::max((int)S.best, ext_n) + 1;
            }
            if (goal > n_ub) break;
            std::sort(pool.begin(), pool.end(), [](const Block& a, const Block& b) { return a.per_set() < b.per_set(); });
            bool sm = o["small"] == 1 || (o["small"] == 2 && ((id + k) & 1));
            std::vector<It> init;
            std::string how;
            if (ext_n > 0 && goal == ext_n + 1 && ((id + k) & 1)) {  // S5_E002: nửa số lượt tách n+1 từ bố cục ngoài
                bool sm2 = o["small"] == 1 || (o["small"] == 2 && ((id + k) & 2));
                attempt(lib, ext, goal, sm2, rng.next(), T_end, std::string("tach n+1 tu bo cuc ngoai") + (sm2 ? " +manh nho sau" : ""));
                continue;
            }
            if (o["elite"] > 0 && k > 0 && rng.f() < 0.7) {
                {
                    std::lock_guard<std::mutex> lk(S.mu);
                    std::vector<int> id2;
                    for (int q = 0; q < (int)S.near.size(); ++q) if (S.near[q].goal == goal) id2.push_back(q);
                    if (!id2.empty()) init = S.near[id2[(int)(rng.f() * rng.f() * id2.size())]].items;
                }
                if (!init.empty()) {
                    int sw = rng.below(4);  // 0: chỉ đặt lại trọng số
                    attempt(lib, init, goal, false, rng.next(), T_end, "tach tiep tu loi giai gan kha thi", sw);
                    continue;
                }
            }
            if (!pool.empty() && (id + k) % 4 != 3) {
                int j = std::min((int)pool.size() - 1, (int)(rng.f() * rng.f() * 3));
                init = init_from_block(lib, pool[j], goal, rng, sm);
                how = "tach n+1 tu khoi m=" + std::to_string(pool[j].m) + " " + pool[j].how;
            } else {
                init = cur;
                how = "tach n+1 tu loi giai n";
            }
            if (sm) how += " +manh nho sau";
            attempt(lib, init, goal, sm, rng.next(), T_end, how);
        }
    }

    void run(int nt) {
        std::vector<std::thread> th;
        for (int i = 0; i < nt; ++i) th.emplace_back([this, i, nt] { worker(i, nt); });
        for (auto& t : th) t.join();
    }
};

int main(int argc, char** argv) {
    std::clock_t c0 = std::clock();
    Opt o;
    int threads = std::max(1u, std::thread::hardware_concurrency());
    std::string init_path;
    std::vector<char*> rest{argv[0]};
    for (int i = 1; i < argc; ++i) {
        std::string s = argv[i];
        if (s == "--threads" && i + 1 < argc) threads = std::max(1, std::atoi(argv[++i]));
        else if (s == "--init" && i + 1 < argc) init_path = argv[++i];
        else if (s == "--set" && i + 1 < argc) {
            std::string kv = argv[++i];
            size_t p = kv.find('=');
            if (p == std::string::npos || !o.v.count(kv.substr(0, p))) { std::cerr << "Cong tac la: " << kv << "\n"; return 2; }
            o.v[kv.substr(0, p)] = std::atof(kv.c_str() + p + 1);
        } else rest.push_back(argv[i]);
    }
    if (o["thr"] > 0) threads = (int)o["thr"];
    Args args = parse_args((int)rest.size(), rest.data());
    if (FILE* fp = std::fopen(args.output.c_str(), "wb")) { std::fputs("{\"placements\":[]}\n", fp); std::fclose(fp); }
    std::ifstream ifs(args.input);
    std::stringstream ss;
    ss << ifs.rdbuf();
    RawProblem raw = JsonParser(ss.str()).parse();
    if (raw.pieces.empty()) return 0;
    Solver sv(raw, args, o);
    if (!init_path.empty()) sv.load_ext(init_path);
    sv.run(threads);
    std::fprintf(stderr, "n=%d t_best=%.1f how=%s n_ub=%d\n", (int)sv.S.best, sv.S.t_best, sv.S.how.c_str(), sv.n_ub);
    std::fprintf(stderr, "STATS {\"work\":0,\"cpu_s\":%.2f,\"deadline_hit\":false}\n", (double)(std::clock() - c0) / CLOCKS_PER_SEC);
    return 0;
}
