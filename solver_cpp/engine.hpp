#pragma once
// Engine tách chồng lấn kiểu Sparrow (guided local search) cho block_solver:
//  - xoay mịn: bảng hình dựng lười, 2 họ góc (0 và góc min-bbox) x NROT bước;
//  - miền chữ nhật thường hoặc tuần hoàn theo x (chu kỳ P): khối tối ưu theo BƯỚC LẶP, không có tường;
//  - hình đơn giản hoá luôn CHỨA hình gốc, nên lời giải hợp lệ trên hình đơn giản cũng hợp lệ trên hình gốc.
#include "geom.hpp"
#include <algorithm>
#include <atomic>
#include <chrono>
#include <cmath>
#include <memory>
#include <vector>
#if defined(__x86_64__) || defined(__i386__)
#include <immintrin.h>
#define ENG_X86 1
#endif

namespace eng {

// S6 bước 1: không biên dịch -march=native nữa; pole_loss chọn bản AVX2 lúc chạy (main đặt g_avx2).
inline bool g_avx2 = false;
// S6 bước 1: lượng việc = tổng số lần đánh giá vị trí (Engine::evals) của mọi Engine đã xong, để in STATS.
inline std::atomic<uint64_t> g_evals{0};

constexpr int NROT = 720;  // 0,5 độ
constexpr int MAXP = 8;  // đúng một thanh ghi AVX2

struct Rand {
    uint64_t s;
    explicit Rand(uint64_t seed) : s(seed) {}
    uint64_t next() {
        s += 0x9E3779B97F4A7C15ULL;
        uint64_t z = s;
        z = (z ^ (z >> 30)) * 0xBF58476D1CE4E5B9ULL;
        z = (z ^ (z >> 27)) * 0x94D049BB133111EBULL;
        return z ^ (z >> 31);
    }
    double f() { return (double)(next() >> 11) * (1.0 / (double)(1ULL << 53)); }
    int below(int n) { return (int)(next() % (uint64_t)n); }
};

struct Clock {
    std::chrono::steady_clock::time_point t0 = std::chrono::steady_clock::now();
    double s() const { return std::chrono::duration<double>(std::chrono::steady_clock::now() - t0).count(); }
};

// Hạn giờ của một lần gọi; abort_at: dừng khi luồng khác đã đạt >= goal bộ.
struct Stop {
    const Clock* clk;
    double until;
    const std::atomic<int>* best_n = nullptr;
    int goal = 0;
    uint32_t k = 0;
    bool hit = false;
    bool operator()() {
        if (hit) return true;
        if ((++k & 15u) == 0) {
            if (clk->s() > until) hit = true;
            if (best_n && best_n->load(std::memory_order_relaxed) >= goal) hit = true;
        }
        return hit;
    }
};

// Giảm đỉnh, kết quả luôn chứa đa giác gốc (CCW): bỏ đỉnh lõm, hoặc bỏ cạnh lồi bằng cách kéo dài hai cạnh kề.
inline std::vector<P> simplify_outer(std::vector<P> v, double tol) {
    double sa = 0;
    for (size_t i = 0; i < v.size(); ++i) {
        const P &a = v[i], &b = v[(i + 1) % v.size()];
        sa += a.x * b.y - b.x * a.y;
    }
    if (sa < 0) std::reverse(v.begin(), v.end());
    auto seg_hits = [](const std::vector<P>& q) {  // tự cắt?
        size_t n = q.size();
        for (size_t i = 0; i < n; ++i)
            for (size_t j = i + 2; j < n; ++j) {
                if (i == 0 && j == n - 1) continue;
                if (seg_dist2(q[i], q[(i + 1) % n], q[j], q[(j + 1) % n]) < 1e-12) return true;
            }
        return false;
    };
    std::vector<P> best = v;
    while (v.size() > 4) {
        size_t n = v.size();
        double bc = tol;
        int bi = -1, kind = 0;
        P np{};
        for (size_t i = 0; i < n; ++i) {
            P a = v[(i + n - 1) % n], b = v[i], c = v[(i + 1) % n], d = v[(i + 2) % n];
            double cr = cross_p(a, b, c);
            if (cr <= 0) {  // lõm hoặc thẳng hàng: bỏ b
                double dist = std::sqrt(pt_seg2(b, a, c));
                if (dist < bc) { bc = dist; bi = (int)i; kind = 0; }
            } else if (cross_p(b, c, d) > 0) {  // cạnh bc lồi hai đầu: giao của ab và dc
                double ux = b.x - a.x, uy = b.y - a.y, wx = c.x - d.x, wy = c.y - d.y;
                double den = ux * wy - uy * wx;
                if (den <= 1e-12) continue;
                double s = ((c.x - b.x) * wy - (c.y - b.y) * wx) / den;
                if (s < 0) continue;
                P x{b.x + s * ux, b.y + s * uy};
                double dist = std::sqrt(pt_seg2(x, b, c));
                if (dist < bc) { bc = dist; bi = (int)i; kind = 1; np = x; }
            }
        }
        if (bi < 0) break;
        if (kind == 0) v.erase(v.begin() + bi);
        else { v[bi] = np; v.erase(v.begin() + (bi + 1) % n); }
        best = v;
    }
    return seg_hits(best) ? std::vector<P>() : best;
}

struct Shape {
    bool circ = false;
    double w = 0, h = 0, rad = 0, deg = 0;
    P off{0, 0};  // điểm gốc p -> R(deg) p - off
    P ref{0, 0};  // tâm cực lớn nhất, giữ cố định khi xoay
    std::vector<P> pts;
    std::vector<Edge> e;
    int np = 0;
    float px[MAXP], py[MAXP], pr[MAXP];
    Shape() { for (int i = 0; i < MAXP; ++i) { px[i] = py[i] = 1e7f; pr[i] = 0.f; } }
};

struct Type {
    bool circ = false;
    double radius = 0;
    std::vector<P> orig, simp;
    std::vector<Pole> poles;
    double area = 0, sf = 1, phi = 0;
    int qty = 1;
};

struct Lib {  // mỗi luồng một bản (dựng lười, không khoá)
    std::vector<Type> ty;
    std::vector<std::vector<std::unique_ptr<Shape>>> tab;
    explicit Lib(const std::vector<Type>& t) : ty(t), tab(t.size()) {
        for (auto& v : tab) v.resize(2 * NROT);
    }
    static int rot180(int r) { return (r / NROT) * NROT + (r % NROT + NROT / 2) % NROT; }
    static int turn(int r, int d) { return (r / NROT) * NROT + ((r % NROT + d) % NROT + NROT) % NROT; }
    const Shape& get(int t, int r) {
        if (ty[t].circ) r = 0;
        auto& u = tab[t][r];
        if (!u) u = make(ty[t], r);
        return *u;
    }
    static std::unique_ptr<Shape> make(const Type& T, int r) {
        auto s = std::make_unique<Shape>();
        if (T.circ) {
            s->circ = true;
            s->rad = T.radius;
            s->w = s->h = 2 * T.radius;
            s->off = {-T.radius, -T.radius};
            s->ref = {T.radius, T.radius};
            s->np = 1;
            s->px[0] = s->py[0] = s->pr[0] = (float)T.radius;
            s->pr[0] *= 0.999f;
            return s;
        }
        s->deg = (r % NROT) * (360.0 / NROT) + (r >= NROT ? T.phi : 0.0);
        auto [sn, cs] = Form::exact_sincos(s->deg);
        s->pts.resize(T.simp.size());
        for (size_t i = 0; i < T.simp.size(); ++i)
            s->pts[i] = {cs * T.simp[i].x - sn * T.simp[i].y, sn * T.simp[i].x + cs * T.simp[i].y};
        BB b = BB::of_pts(s->pts);
        s->w = b.w();
        s->h = b.h();
        s->off = {b.x0, b.y0};
        for (auto& p : s->pts) { p.x -= b.x0; p.y -= b.y0; }
        size_t n = s->pts.size();
        s->e.resize(n);
        for (size_t i = 0; i < n; ++i) {
            P a = s->pts[i], c = s->pts[(i + 1) % n];
            s->e[i] = {a, c, std::min(a.x, c.x), std::min(a.y, c.y), std::max(a.x, c.x), std::max(a.y, c.y)};
        }
        for (const auto& pl : T.poles) {
            if (s->np == MAXP) break;
            double X = cs * pl.c.x - sn * pl.c.y - b.x0, Y = sn * pl.c.x + cs * pl.c.y - b.y0;
            s->px[s->np] = (float)X;
            s->py[s->np] = (float)Y;
            s->pr[s->np] = (float)(pl.r * 0.999);
            s->np++;
        }
        s->ref = {s->px[0], s->py[0]};
        return s;
    }
};

struct It { int t = 0, r = 0; double x = 0, y = 0; };

// Mức phạt theo cực: > 0. hard = true nếu có hai cực cách nhau < g (chắc chắn vi phạm).
#ifdef ENG_X86
__attribute__((target("avx2,fma"))) inline double pole_loss_avx2(const Shape& a, const Shape& b, double dx, double dy, double g, double eps, bool& hard) {
    const float e = (float)eps, e2 = e * e, gg = (float)g;
    const __m256 bx = _mm256_add_ps(_mm256_loadu_ps(b.px), _mm256_set1_ps((float)dx));
    const __m256 by = _mm256_add_ps(_mm256_loadu_ps(b.py), _mm256_set1_ps((float)dy));
    const __m256 br = _mm256_loadu_ps(b.pr), brg = _mm256_add_ps(br, _mm256_set1_ps(gg));
    const __m256 ve = _mm256_set1_ps(e), v2e = _mm256_set1_ps(2 * e), ve2 = _mm256_set1_ps(e2);
    __m256 sum = _mm256_setzero_ps(), mxv = _mm256_set1_ps(-1e30f);
    for (int i = 0; i < a.np; ++i) {
        const __m256 ra = _mm256_set1_ps(a.pr[i]);
        const __m256 ux = _mm256_sub_ps(_mm256_set1_ps(a.px[i]), bx), uy = _mm256_sub_ps(_mm256_set1_ps(a.py[i]), by);
        const __m256 d = _mm256_sqrt_ps(_mm256_add_ps(_mm256_mul_ps(ux, ux), _mm256_mul_ps(uy, uy)));
        const __m256 pen = _mm256_sub_ps(_mm256_add_ps(ra, brg), d);
        const __m256 far = _mm256_div_ps(ve2, _mm256_sub_ps(v2e, _mm256_min_ps(pen, ve)));
        const __m256 fv = _mm256_max_ps(pen, far);  // pen >= eps <=> pen >= far
        sum = _mm256_add_ps(sum, _mm256_mul_ps(fv, _mm256_min_ps(ra, br)));
        mxv = _mm256_max_ps(mxv, pen);
    }
    alignas(32) float ts[8], tm[8];
    _mm256_store_ps(ts, sum);
    _mm256_store_ps(tm, mxv);
    float q = 0.f, worst = -1e30f;
    for (int j = 0; j < 8; ++j) { q += ts[j]; worst = std::max(worst, tm[j]); }
    hard = worst > 0.f;
    return q;
}
#endif
inline double pole_loss_scalar(const Shape& a, const Shape& b, double dx, double dy, double g, double eps, bool& hard) {
    const float e = (float)eps, e2 = e * e, gg = (float)g;
    float q = 0.f, worst = -1e30f;
    for (int i = 0; i < a.np; ++i)
        for (int j = 0; j < b.np; ++j) {
            float ux = a.px[i] - (float)dx - b.px[j], uy = a.py[i] - (float)dy - b.py[j];
            float pen = a.pr[i] + b.pr[j] + gg - std::sqrt(ux * ux + uy * uy);
            q += (pen >= e ? pen : e2 / (2.f * e - pen)) * std::min(a.pr[i], b.pr[j]);
            worst = std::max(worst, pen);
        }
    hard = worst > 0.f;
    return q;
}
inline double pole_loss(const Shape& a, const Shape& b, double dx, double dy, double g, double eps, bool& hard) {
#ifdef ENG_X86
    if (g_avx2) return pole_loss_avx2(a, b, dx, dy, g, eps, hard);
#endif
    return pole_loss_scalar(a, b, dx, dy, g, eps, hard);
}

inline bool poly_near_circle(const Shape& p, double cx, double cy, double r, double g) {
    double s2 = (r + g) * (r + g);
    for (const auto& e : p.e) {
        if (e.x0 > cx + r + g || e.x1 < cx - r - g || e.y0 > cy + r + g || e.y1 < cy - r - g) continue;
        if (pt_seg2({cx, cy}, e.a, e.b) < s2) return true;
    }
    return point_in_poly({cx, cy}, p.pts, 0, 0);
}

// a tại (0,0), b tại (dx,dy): khoảng cách < g ?
inline bool too_close(const Shape& a, const Shape& b, double dx, double dy, double g) {
    if (dx >= a.w + g || dx + b.w + g <= 0 || dy >= a.h + g || dy + b.h + g <= 0) return false;
    if (a.circ && b.circ) {
        double ux = dx + b.rad - a.rad, uy = dy + b.rad - a.rad, s = a.rad + b.rad + g;
        return ux * ux + uy * uy < s * s;
    }
    if (a.circ) return poly_near_circle(b, a.rad - dx, a.rad - dy, a.rad, g);
    if (b.circ) return poly_near_circle(a, dx + b.rad, dy + b.rad, b.rad, g);
    static thread_local std::vector<const Edge*> eb;
    eb.clear();
    double ax0 = -dx - g, ax1 = a.w - dx + g, ay0 = -dy - g, ay1 = a.h - dy + g;
    for (const auto& e : b.e)
        if (e.x0 <= ax1 && e.x1 >= ax0 && e.y0 <= ay1 && e.y1 >= ay0) eb.push_back(&e);
    double bx0 = dx - g, bx1 = dx + b.w + g, by0 = dy - g, by1 = dy + b.h + g, g2 = g * g;
    if (!eb.empty())
        for (const auto& e : a.e) {
            if (e.x0 > bx1 || e.x1 < bx0 || e.y0 > by1 || e.y1 < by0) continue;
            double x0 = e.x0 - dx - g, x1 = e.x1 - dx + g, y0 = e.y0 - dy - g, y1 = e.y1 - dy + g;
            P p{e.a.x - dx, e.a.y - dy}, q{e.b.x - dx, e.b.y - dy};
            for (const Edge* f : eb) {
                if (f->x1 < x0 || f->x0 > x1 || f->y1 < y0 || f->y0 > y1) continue;
                if (seg_dist2(p, q, f->a, f->b) < g2) return true;
            }
        }
    P a0{a.pts[0].x - dx, a.pts[0].y - dy};
    if (point_in_poly(a0, b.pts, 0, 0)) return true;
    P b0{b.pts[0].x + dx, b.pts[0].y + dy};
    return point_in_poly(b0, a.pts, 0, 0);
}

struct Engine {
    Lib& lib;
    double CL, CW, g;
    bool per;
    bool fine;  // cho phép góc bất kỳ; false = 8 góc như bản cũ
    Rand rng;
    std::vector<It> it;
    std::vector<const Shape*> sh;
    std::vector<std::vector<std::pair<int, double>>> coll;
    std::vector<std::vector<float>> wt;  // trọng số GLS, ma trận tam giác dưới
    // lưới
    double cs = 50;
    int nx = 1, ny = 1;
    std::vector<std::vector<int>> cell;
    std::vector<uint32_t> stamp;
    uint32_t cur = 0;
    std::vector<int> buf;
    uint64_t evals = 0, sweeps = 0;
    bool patient = true;  // còn ít mảnh va chạm thì lượt rẻ: kiên nhẫn gấp 4

    Engine(Lib& l, double cl, double cw, bool periodic, double gap, uint64_t seed, int hint, bool fine_rot)
        : lib(l), CL(cl), CW(cw), g(gap), per(periodic), fine(fine_rot), rng(seed) {
        cs = std::max(5.0, std::sqrt(cl * cw / (2.0 * std::max(hint, 16))));
        nx = std::max(1, (int)(CL / cs));
        ny = std::max(1, (int)(CW / cs));
        cell.resize((size_t)nx * ny);
    }
    ~Engine() { g_evals.fetch_add(evals, std::memory_order_relaxed); }
    Engine(const Engine&) = delete;
    Engine& operator=(const Engine&) = delete;
    std::vector<signed char> self_ok;  // miền tuần hoàn: mảnh rộng hơn P có lồng được với bản lặp của chính nó?
    bool fits(int t, int r) {
        const Shape& s = lib.get(t, r);
        if (s.h > CW + 1e-9) return false;
        if (!per) return s.w <= CL + 1e-9;
        if (s.w + g <= CL) return true;
        if (s.w >= 1.95 * CL) return false;
        if (self_ok.empty()) self_ok.assign(lib.ty.size() * 2 * NROT, -1);
        auto& c = self_ok[(size_t)t * 2 * NROT + r];
        if (c < 0) c = !too_close(s, s, CL, 0, g);
        return c;
    }
    double fixx(const Shape& s, double x) const {
        if (per) { x = std::fmod(x, CL); return x < 0 ? x + CL : x; }
        return std::clamp(x, 0.0, std::max(0.0, CL - s.w));
    }
    double fixy(const Shape& s, double y) const { return std::clamp(y, 0.0, std::max(0.0, CW - s.h)); }

    template <class F>
    void cells(double x0, double y0, double x1, double y1, F&& f) {
        double cx = CL / nx, cy = CW / ny;
        int i0 = (int)std::floor(x0 / cx), i1 = (int)std::floor(x1 / cx);
        int j0 = std::clamp((int)std::floor(y0 / cy), 0, ny - 1), j1 = std::clamp((int)std::floor(y1 / cy), 0, ny - 1);
        if (per) { if (i1 - i0 >= nx) i1 = i0 + nx - 1; }
        else { i0 = std::clamp(i0, 0, nx - 1); i1 = std::clamp(i1, 0, nx - 1); }
        for (int i = i0; i <= i1; ++i) {
            int k = per ? ((i % nx) + nx) % nx : i;
            for (int j = j0; j <= j1; ++j) f(cell[(size_t)k * ny + j]);
        }
    }
    void gadd(int i) {
        cells(it[i].x, it[i].y, it[i].x + sh[i]->w, it[i].y + sh[i]->h, [&](std::vector<int>& c) { c.push_back(i); });
    }
    void gdel(int i) {
        cells(it[i].x, it[i].y, it[i].x + sh[i]->w, it[i].y + sh[i]->h, [&](std::vector<int>& c) {
            for (auto& v : c) if (v == i) { v = c.back(); c.pop_back(); break; }
        });
    }
    float& w(int i, int j) { return i > j ? wt[i][j] : wt[j][i]; }

    // Tổng phạt có trọng số của mảnh i nếu đặt hình s tại (x,y)
    double eval(int i, const Shape& s, double x, double y, double ub, std::vector<std::pair<int, double>>* rec) {
        ++evals;
        if (++cur == 0) { std::fill(stamp.begin(), stamp.end(), 0); cur = 1; }
        buf.clear();
        cells(x - g, y - g, x + s.w + g, y + s.h + g, [&](std::vector<int>& c) {
            for (int j : c) if (stamp[j] != cur) { stamp[j] = cur; buf.push_back(j); }
        });
        double sum = 0;
        double sfi = lib.ty[it[i].t].sf;
        for (int j : buf) {
            if (j == i) continue;
            const Shape& o = *sh[j];
            double dy = it[j].y - y;
            if (dy >= s.h + g || dy + o.h + g <= 0) continue;
            double v = 0;
            for (int k = per ? -2 : 0; k <= (per ? 2 : 0); ++k) {
                double dx = it[j].x - x + k * CL;
                if (dx >= s.w + g || dx + o.w + g <= 0) continue;
                double sfj = lib.ty[it[j].t].sf, eps = 0.005 * (sfi + sfj);
                bool hard;
                double q = pole_loss(s, o, dx, dy, g, eps, hard);
                if (!hard && !too_close(s, o, dx, dy, g)) continue;
                v += std::max(std::sqrt(q), eps) * std::sqrt(sfi * sfj);
            }
            if (v > 0) {
                if (rec) rec->push_back({j, v});
                sum += w(i, j) * v;
                if (!rec && sum > ub) return sum;
            }
        }
        return sum;
    }
    void unlink(int i) {
        for (auto& [j, v] : coll[i]) {
            auto& c = coll[j];
            for (auto& q : c) if (q.first == i) { q = c.back(); c.pop_back(); break; }
        }
        coll[i].clear();
    }
    void link(int i) {
        std::vector<std::pair<int, double>> rec;
        eval(i, *sh[i], it[i].x, it[i].y, 1e300, &rec);
        for (auto& [j, v] : rec) coll[j].push_back({i, v});
        coll[i] = std::move(rec);
    }
    void set(int i, int r, double x, double y) {
        unlink(i);
        gdel(i);
        it[i].r = r; it[i].x = x; it[i].y = y;
        sh[i] = &lib.get(it[i].t, r);
        gadd(i);
        link(i);
    }
    int push(const It& a) {
        int i = (int)it.size();
        it.push_back(a);
        sh.push_back(&lib.get(a.t, a.r));
        it[i].x = fixx(*sh[i], a.x);
        it[i].y = fixy(*sh[i], a.y);
        coll.emplace_back();
        wt.emplace_back(i + 1, 1.f);
        stamp.push_back(0);
        gadd(i);
        link(i);
        return i;
    }
    double total() const {
        double s = 0;
        for (auto& c : coll) for (auto& q : c) s += q.second;
        return s * 0.5;
    }
    int base_rot() {  // 8 góc gốc
        return (rng.next() & 1 ? NROT : 0) + rng.below(4) * (NROT / 4);
    }
    struct Cand { double v; int r; double x, y; };

    Cand descend(int i, Cand c, double size, Stop& stop) {
        double st = 0.06 * size, ra = fine ? 6 : 0;
        const Shape* s = &lib.get(it[i].t, c.r);
        bool circ = s->circ;
        for (int k = 0; k < 90 && c.v > 0 && (st > 0.02); ++k) {
            if (stop()) break;
            int ax = rng.below(circ || ra < 1 ? 4 : 6);
            bool mv = false;
            for (int sg = 1; sg >= -1 && !mv; sg -= 2) {
                int r = c.r;
                double x = c.x, y = c.y;
                const Shape* q = s;
                if (ax == 0 || ax == 3) x += sg * st;
                else if (ax == 1 || ax == 2) y += sg * st;
                else {
                    r = Lib::turn(c.r, sg * (int)std::lround(ra));
                    q = &lib.get(it[i].t, r);
                    if (!fits(it[i].t, r)) continue;
                    x += s->ref.x - q->ref.x;
                    y += s->ref.y - q->ref.y;
                }
                if (ax == 3 || ax == 2) { double d = (rng.next() & 1 ? 1 : -1) * st; if (ax == 3) y += d; else x += d; }
                x = fixx(*q, x);
                y = fixy(*q, y);
                double v = eval(i, *q, x, y, c.v, nullptr);
                if (v < c.v) { c = {v, r, x, y}; s = q; mv = true; }
            }
            if (ax >= 4) ra = mv ? std::min(ra * 1.2, 20.0) : ra * 0.6;
            else st *= mv ? 1.15 : 0.6;
        }
        return c;
    }

    void move_item(int i, int ng, int nl, Stop& stop) {
        int t = it[i].t;
        const Shape& s0 = *sh[i];
        double size = std::max(s0.w, s0.h);
        Cand top[3];
        int nt = 0;
        auto add = [&](Cand c) {
            int k = nt < 3 ? nt++ : 2;
            top[k] = c;
            for (; k > 0 && top[k].v < top[k - 1].v; --k) std::swap(top[k], top[k - 1]);
        };
        double v0 = eval(i, s0, it[i].x, it[i].y, 1e300, nullptr);
        add({v0, it[i].r, it[i].x, it[i].y});
        for (int k = 0; k < ng + nl; ++k) {
            if (stop()) break;
            int r;
            double x, y;
            const Shape* s;
            if (k < ng) {
                r = fine && rng.f() < 0.3 ? rng.below(2 * NROT) : base_rot();
                s = &lib.get(t, r);
                if (!fits(t, r)) continue;
                x = rng.f() * (per ? CL : CL - s->w);
                y = rng.f() * (CW - s->h);
            } else {
                double u = rng.f();
                r = u < 0.6 ? it[i].r : (fine && u < 0.8) ? Lib::turn(it[i].r, rng.below(21) - 10) : u < 0.9 ? Lib::rot180(it[i].r) : base_rot();
                s = &lib.get(t, r);
                if (!fits(t, r)) continue;
                double rad = 0.35 * size;
                x = it[i].x + s0.ref.x - s->ref.x + (2 * rng.f() - 1) * rad;
                y = it[i].y + s0.ref.y - s->ref.y + (2 * rng.f() - 1) * rad;
            }
            x = fixx(*s, x);
            y = fixy(*s, y);
            double ub = nt < 3 ? 1e300 : top[2].v;
            double v = eval(i, *s, x, y, ub, nullptr);
            if (v < ub) add({v, r, x, y});
            if (v == 0) break;
        }
        Cand best = top[0];
        for (int k = 0; k < nt && best.v > 0; ++k) {
            Cand d = descend(i, top[k], size, stop);
            if (d.v < best.v) best = d;
        }
        if (best.v <= v0) set(i, best.r, best.x, best.y);
    }
    void update_weights() {
        double vm = 1e-12;
        for (auto& c : coll) for (auto& q : c) vm = std::max(vm, q.second);
        for (auto& row : wt) for (float& z : row) z = std::max(1.f, z * 0.95f);
        for (int i = 0; i < (int)coll.size(); ++i)
            for (auto& [j, v] : coll[i])
                if (j < i) w(i, j) *= (float)((1.2 + 0.8 * v / vm) / 0.95);
    }
    void insert(int t, Stop& stop, int ng = 150) {
        for (int k = 0; k < 64; ++k) {
            int r = base_rot();
            const Shape& s = lib.get(t, r);
            if (!fits(t, r)) continue;
            int i = push({t, r, rng.f() * std::max(0.0, CL - s.w), rng.f() * std::max(0.0, CW - s.h)});
            move_item(i, ng, 0, stop);
            return;
        }
        push({t, 0, 0, 0});
    }
    void load(const std::vector<It>& v) {
        for (int i = 0; i < (int)v.size(); ++i)
            if (v[i].r != it[i].r || v[i].x != it[i].x || v[i].y != it[i].y) set(i, v[i].r, v[i].x, v[i].y);
    }
    bool separate(int strikes, int patience, int ng, int nl, Stop& stop) {
        double bt = total();
        if (bt == 0) return true;
        std::vector<It> best = it;
        std::vector<int> ord;
        for (int st = 0; st < strikes; ++st) {
            double start = bt;
            int lim = patience;
            for (int bad = 0; bad < lim;) {
                ord.clear();
                for (int i = 0; i < (int)it.size(); ++i) if (!coll[i].empty()) ord.push_back(i);
                lim = patient && ord.size() * 8 < it.size() ? patience * 4 : patience;
                for (int k = (int)ord.size(); k-- > 1;) std::swap(ord[k], ord[rng.below(k + 1)]);
                for (int i : ord) {
                    if (coll[i].empty()) continue;
                    move_item(i, ng, nl, stop);
                    if (stop.hit) return total() == 0;
                }
                ++sweeps;
                double t = total();
                if (t == 0) return true;
                if (t < bt) { if (t < 0.98 * bt) bad = 0; bt = t; best = it; }
                else ++bad;
                update_weights();
            }
            load(best);
            if (bt < 0.98 * start) st = -1;  // còn tiến bộ thì không tính là strike
        }
        return false;
    }
};

}  // namespace eng
