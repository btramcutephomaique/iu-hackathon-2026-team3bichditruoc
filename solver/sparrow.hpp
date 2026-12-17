#pragma once
// Core data structures, spatial grid, greedy BLF / compaction, and Sparrow-style
// overlap-minimization + strip compression engine.
#include "geom.hpp"
#include <algorithm>
#include <chrono>
#include <cmath>
#include <cstdint>
#include <unordered_map>
#include <vector>

struct Rng {
    uint64_t s;
    explicit Rng(uint64_t seed) : s(seed) {}
    inline uint64_t next() {
        s += 0x9E3779B97F4A7C15ULL;
        uint64_t z = s;
        z = (z ^ (z >> 30)) * 0xBF58476D1CE4E5B9ULL;
        z = (z ^ (z >> 27)) * 0x94D049BB133111EBULL;
        return z ^ (z >> 31);
    }
    inline double f() { return (double)(next() >> 11) * (1.0 / (double)(1ULL << 53)); }
    inline size_t below(size_t n) { return (size_t)(next() % (uint64_t)n); }
};

struct Item {
    int t = 0;
    int r = 0;
    double x = 0.0, y = 0.0;
    BB bb;
};

struct Prob {
    double L = 6000.0, W = 1500.0;
    std::vector<std::string> ids;
    std::vector<int> qty;
    std::vector<double> area;
    std::vector<double> hull_area;
    std::vector<double> sf;  // sqrt(hull_area)
    std::vector<int> nv;
    std::vector<bool> circ;
    std::vector<std::vector<Form>> forms;
    double set_area = 0.0;
    int total_per_set = 0;
    int n_ub = 0;

    inline int rot180(int t, int r) const {
        int nf = (int)forms[t].size();
        if (nf <= 1) return r;
        return (r / 4) * 4 + ((r % 4) + 2) % 4;
    }

    std::vector<int> counts(const std::vector<Item>& items) const {
        std::vector<int> c(qty.size(), 0);
        for (const auto& it : items) c[it.t]++;
        return c;
    }

    int n_sets(const std::vector<int>& c) const {
        if (qty.empty()) return 0;
        int n = 1e9;
        for (size_t t = 0; t < qty.size(); ++t) {
            n = std::min(n, c[t] / qty[t]);
        }
        return n;
    }
};

struct Ctx {
    uint64_t work = 0;
    uint64_t limit = 0;
    std::chrono::steady_clock::time_point t0;
    double deadline_s = 100.0;
    bool hit = false;
    double g = 1.0005;
    Scratch sc;
    uint32_t checks = 0;

    Ctx(uint64_t lim, double dl_s, double gap)
        : work(0), limit(lim), t0(std::chrono::steady_clock::now()),
          deadline_s(dl_s), hit(false), g(gap), checks(0) {}

    inline double elapsed_s() const {
        return std::chrono::duration<double>(std::chrono::steady_clock::now() - t0).count();
    }

    inline bool stop() {
        if (hit || work >= limit) return true;
        if ((++checks & 63u) == 0u) {
            if (elapsed_s() > deadline_s) hit = true;
        }
        return hit;
    }
};

struct Grid {
    double x0 = 0.0, y0 = 0.0, cs = 50.0;
    int nx = 1, ny = 1;
    std::vector<std::vector<uint32_t>> cells;
    std::vector<uint32_t> stamp;
    uint32_t cur = 0;

    Grid() = default;
    Grid(double l, double w, size_t n_hint) { reset(l, w, n_hint); }

    void reset(double l, double w, size_t n_hint) {
        x0 = 0.0;
        y0 = 0.0;
        double area = std::max(l * w, 1.0);
        double target = (double)std::min(std::max(n_hint, (size_t)16) * 2, (size_t)(1 << 16));
        cs = std::max(std::sqrt(area / target), 5.0);
        nx = std::clamp((int)std::ceil(l / cs), 1, 4096);
        ny = std::clamp((int)std::ceil(w / cs), 1, 4096);
        cells.assign((size_t)nx * (size_t)ny, {});
        stamp.clear();
        cur = 0;
    }

    inline void cell_range(const BB& b, double g, int& i0, int& i1, int& j0, int& j1) const {
        auto cl = [](double v, double o, double cs_, int n) -> int {
            int k = (int)std::floor((v - o) / cs_);
            if (k < 0) return 0;
            if (k >= n) return n - 1;
            return k;
        };
        i0 = cl(b.x0 - g, x0, cs, nx);
        i1 = cl(b.x1 + g, x0, cs, nx);
        j0 = cl(b.y0 - g, y0, cs, ny);
        j1 = cl(b.y1 + g, y0, cs, ny);
    }

    void add(uint32_t id, const BB& b) {
        if (stamp.size() <= id) stamp.resize((size_t)id + 1, 0);
        int i0, i1, j0, j1;
        cell_range(b, 0.0, i0, i1, j0, j1);
        for (int j = j0; j <= j1; ++j) {
            int row = j * nx;
            for (int i = i0; i <= i1; ++i) {
                cells[(size_t)(row + i)].push_back(id);
            }
        }
    }

    void remove(uint32_t id, const BB& b) {
        int i0, i1, j0, j1;
        cell_range(b, 0.0, i0, i1, j0, j1);
        for (int j = j0; j <= j1; ++j) {
            int row = j * nx;
            for (int i = i0; i <= i1; ++i) {
                auto& c = cells[(size_t)(row + i)];
                for (size_t k = 0; k < c.size(); ++k) {
                    if (c[k] == id) {
                        c[k] = c.back();
                        c.pop_back();
                        break;
                    }
                }
            }
        }
    }

    uint64_t query(const BB& b, double g, std::vector<uint32_t>& out) {
        out.clear();
        cur++;
        if (cur == 0) {
            std::fill(stamp.begin(), stamp.end(), 0);
            cur = 1;
        }
        int i0, i1, j0, j1;
        cell_range(b, g, i0, i1, j0, j1);
        uint64_t visits = 0;
        for (int j = j0; j <= j1; ++j) {
            int row = j * nx;
            for (int i = i0; i <= i1; ++i) {
                const auto& c = cells[(size_t)(row + i)];
                visits += c.size();
                for (uint32_t id : c) {
                    if (stamp[id] != cur) {
                        stamp[id] = cur;
                        out.push_back(id);
                    }
                }
            }
        }
        return visits;
    }
};

template <typename Fn>
inline double bisect(double bad, double good, Fn&& ok, double tol) {
    for (int it = 0; it < 40; ++it) {
        if (std::abs(good - bad) <= tol) break;
        double m = 0.5 * (bad + good);
        if (ok(m)) good = m;
        else bad = m;
    }
    return good;
}

// Fast spatial layout for greedy BLF placement and left-compaction
struct GreedyLayout {
    std::vector<Item> items;
    Grid grid;
    std::vector<uint32_t> buf;

    GreedyLayout(double l, double w, size_t n_hint) : grid(l, w, n_hint) {}

    uint32_t add(const Item& it) {
        uint32_t id = (uint32_t)items.size();
        items.push_back(it);
        grid.add(id, it.bb);
        return id;
    }

    int collides(const Prob& pr, const Form& f, double x, double y, Ctx& ctx, int ignore = -1) {
        BB bb = f.bb_at(x, y);
        uint64_t visits = grid.query(bb, ctx.g, buf);
        ctx.work += 1 + visits / 4;
        for (uint32_t id : buf) {
            if ((int)id == ignore) continue;
            const Item& o = items[id];
            if (!o.bb.near(bb, ctx.g)) continue;
            if (!separated(f, x, y, pr.forms[o.t][o.r], o.x, o.y, ctx.g, ctx.sc, ctx.work)) {
                return (int)id;
            }
        }
        return -1;
    }
};

inline bool place_piece_blf(GreedyLayout& lay, const Prob& pr, int t,
                            double cont_l, double cont_w, int ny, Ctx& ctx, Item& out) {
    bool found = false;
    double best_s = 1e300, best_y = 1e300, best_x = 0.0;
    int best_r = 0;
    int nr = (int)pr.forms[t].size();
    for (int r = 0; r < nr; ++r) {
        const Form& f = pr.forms[t][r];
        if (f.w > cont_l + 1e-9 || f.h > cont_w + 1e-9) continue;
        int levels = (ny <= 1 || cont_w - f.h <= 1e-9) ? 1 : ny;
        for (int yi = 0; yi < levels; ++yi) {
            if (ctx.stop()) goto done_search;
            double y = (levels == 1) ? 0.0 : (cont_w - f.h) * (double)yi / (double)(levels - 1);
            double x = 0.0;
            bool has_bad = false;
            double bad = 0.0;
            while (true) {
                if (x + f.w > cont_l + 1e-9) break;
                if (found && (x + f.w > best_s || (x + f.w == best_s && y >= best_y))) break;
                int hit = lay.collides(pr, f, x, y, ctx);
                if (hit >= 0) {
                    has_bad = true;
                    bad = x;
                    double nx = lay.items[hit].bb.x1 + ctx.g + 1e-6;
                    x = (nx > x + 0.25) ? nx : (x + 0.25);
                } else {
                    if (has_bad) {
                        x = bisect(bad, x, [&](double v) { return lay.collides(pr, f, v, y, ctx) < 0; }, 0.1);
                    }
                    double s = x + f.w;
                    if (!found || s < best_s || (s == best_s && y < best_y)) {
                        found = true;
                        best_s = s;
                        best_y = y;
                        best_x = x;
                        best_r = r;
                    }
                    break;
                }
            }
        }
    }
done_search:
    if (!found) return false;
    const Form& f = pr.forms[t][best_r];
    double x = best_x, y = best_y;
    for (int pass = 0; pass < 2; ++pass) {
        if (y > 0.0) {
            if (lay.collides(pr, f, x, 0.0, ctx) < 0) y = 0.0;
            else y = bisect(0.0, y, [&](double v) { return lay.collides(pr, f, x, v, ctx) < 0; }, 0.1);
        }
        if (x > 0.0) {
            if (lay.collides(pr, f, 0.0, y, ctx) < 0) x = 0.0;
            else x = bisect(0.0, x, [&](double v) { return lay.collides(pr, f, v, y, ctx) < 0; }, 0.1);
        }
    }
    out = Item{t, best_r, x, y, f.bb_at(x, y)};
    return true;
}

// Rigid multi-piece unit (e.g., piece + its 180-deg rotated twin)
struct Unit {
    struct Mem { int t, r; double dx, dy; };
    std::vector<Mem> mem;
    double w = 0.0, h = 0.0;
};

// Build tightest 180-deg pair of piece type t (orientation r + rot180(r))
inline Unit make_pair_unit(const Prob& pr, int t, int r, Ctx& ctx) {
    double g = ctx.g;
    int r2 = pr.rot180(t, r);
    const Form& a = pr.forms[t][r];
    const Form& b = pr.forms[t][r2];
    auto ok = [&](double dx, double dy) {
        return separated(a, 0.0, 0.0, b, dx, dy, g, ctx.sc, ctx.work);
    };
    double best_area = 1e300, best_dx = a.w + g, best_dy = 0.0;
    auto consider = [&](double dx, double dy) {
        double w = std::max(a.w, dx + b.w) - std::min(0.0, dx);
        double h = std::max(a.h, dy + b.h) - std::min(0.0, dy);
        double area = w * h;
        if (area < best_area) {
            best_area = area;
            best_dx = dx;
            best_dy = dy;
        }
    };
    constexpr int NS = 32;
    double stx = std::max(a.w / 32.0, 0.5);
    double limx = a.w + g + 1e-6;
    for (int k = 0; k <= NS; ++k) {
        double dy = -b.h + (a.h + b.h) * (double)k / (double)NS;
        double dx = 0.0, prev = 0.0;
        if (!ok(0.0, dy)) {
            dx = stx;
            while (dx < limx && !ok(dx, dy)) { prev = dx; dx += stx; }
            dx = bisect(prev, std::min(dx, limx), [&](double v) { return ok(v, dy); }, 0.05);
        }
        consider(dx, dy);
    }
    double sty = std::max(a.h / 32.0, 0.5);
    double limy = a.h + g + 1e-6;
    for (int k = 0; k <= NS; ++k) {
        double dx = -b.w + (a.w + b.w) * (double)k / (double)NS;
        double dy = 0.0, prev = 0.0;
        if (!ok(dx, 0.0)) {
            dy = sty;
            while (dy < limy && !ok(dx, dy)) { prev = dy; dy += sty; }
            dy = bisect(prev, std::min(dy, limy), [&](double v) { return ok(dx, v); }, 0.05);
        }
        consider(dx, dy);
    }
    double mx = std::min(0.0, best_dx);
    double my = std::min(0.0, best_dy);
    Unit u;
    u.mem = {{t, r, -mx, -my}, {t, r2, best_dx - mx, best_dy - my}};
    u.w = std::max(a.w, best_dx + b.w) - mx;
    u.h = std::max(a.h, best_dy + b.h) - my;
    return u;
}

inline int collides_unit(GreedyLayout& lay, const Prob& pr, const Unit& u, double x, double y,
                         Ctx& ctx, double& hit_dx) {
    for (const auto& m : u.mem) {
        int o = lay.collides(pr, pr.forms[m.t][m.r], x + m.dx, y + m.dy, ctx);
        if (o >= 0) { hit_dx = m.dx; return o; }
    }
    return -1;
}

inline bool place_unit_blf(GreedyLayout& lay, const Prob& pr, const std::vector<Unit>& vars,
                           double cont_l, double cont_w, int ny, Ctx& ctx,
                           int& out_vi, double& out_x, double& out_y) {
    bool found = false;
    double best_s = 1e300, best_y = 1e300, best_x = 0.0;
    int best_vi = 0;
    for (int vi = 0; vi < (int)vars.size(); ++vi) {
        const Unit& u = vars[vi];
        if (u.w > cont_l + 1e-9 || u.h > cont_w + 1e-9) continue;
        int levels = (ny <= 1 || cont_w - u.h <= 1e-9) ? 1 : ny;
        for (int yi = 0; yi < levels; ++yi) {
            if (ctx.stop()) goto done_u;
            double y = (levels == 1) ? 0.0 : (cont_w - u.h) * (double)yi / (double)(levels - 1);
            double x = 0.0;
            bool has_bad = false;
            double bad = 0.0;
            while (true) {
                if (x + u.w > cont_l + 1e-9) break;
                if (found && (x + u.w > best_s || (x + u.w == best_s && y >= best_y))) break;
                double hit_dx = 0.0;
                int hit = collides_unit(lay, pr, u, x, y, ctx, hit_dx);
                if (hit >= 0) {
                    has_bad = true;
                    bad = x;
                    double nx = lay.items[hit].bb.x1 + ctx.g + 1e-6 - hit_dx;
                    x = (nx > x + 0.25) ? nx : (x + 0.25);
                } else {
                    if (has_bad) {
                        x = bisect(bad, x, [&](double v) { double d = 0.0; return collides_unit(lay, pr, u, v, y, ctx, d) < 0; }, 0.1);
                    }
                    double s = x + u.w;
                    if (!found || s < best_s || (s == best_s && y < best_y)) {
                        found = true;
                        best_s = s;
                        best_y = y;
                        best_x = x;
                        best_vi = vi;
                    }
                    break;
                }
            }
        }
    }
done_u:
    if (!found) return false;
    const Unit& u = vars[best_vi];
    double x = best_x, y = best_y;
    for (int pass = 0; pass < 2; ++pass) {
        double d = 0.0;
        if (y > 0.0) {
            if (collides_unit(lay, pr, u, x, 0.0, ctx, d) < 0) y = 0.0;
            else y = bisect(0.0, y, [&](double v) { double dd = 0.0; return collides_unit(lay, pr, u, x, v, ctx, dd) < 0; }, 0.1);
        }
        if (x > 0.0) {
            if (collides_unit(lay, pr, u, 0.0, y, ctx, d) < 0) x = 0.0;
            else x = bisect(0.0, x, [&](double v) { double dd = 0.0; return collides_unit(lay, pr, u, v, y, ctx, dd) < 0; }, 0.1);
        }
    }
    out_vi = best_vi;
    out_x = x;
    out_y = y;
    return true;
}

// Fast greedy left-compaction: removes block boundaries by sliding every piece
// (sorted left-to-right) as far left (and down/up) as possible.
inline std::vector<Item> compact_left(const Prob& pr, std::vector<Item> items, double cont_l, double cont_w, Ctx& ctx) {
    if (items.empty()) return items;
    GreedyLayout lay(cont_l, cont_w, items.size() + 16);
    for (const auto& it : items) lay.add(it);
    std::vector<int> idx(items.size());
    for (size_t i = 0; i < items.size(); ++i) idx[i] = (int)i;
    for (int round = 0; round < 2; ++round) {
        if (ctx.stop()) break;
        std::sort(idx.begin(), idx.end(), [&](int a, int b) {
            return lay.items[a].x < lay.items[b].x;
        });
        bool any_moved = false;
        for (int id : idx) {
            if (ctx.stop()) break;
            Item it = lay.items[id];
            const Form& f = pr.forms[it.t][it.r];
            double old_x = it.x, old_y = it.y;
            double x = it.x, y = it.y;
            // Slide left
            if (x > 0.0) {
                double nx = (lay.collides(pr, f, 0.0, y, ctx, id) < 0)
                    ? 0.0
                    : bisect(0.0, x, [&](double v) { return lay.collides(pr, f, v, y, ctx, id) < 0; }, 0.08);
                if (nx < x - 1e-4) x = nx;
            }
            // Slide down
            if (y > 0.0 && round == 0) {
                double ny_ = (lay.collides(pr, f, x, 0.0, ctx, id) < 0)
                    ? 0.0
                    : bisect(0.0, y, [&](double v) { return lay.collides(pr, f, x, v, ctx, id) < 0; }, 0.08);
                if (ny_ < y - 1e-4) y = ny_;
            }
            // Slide left again if y changed
            if (y != old_y && x > 0.0) {
                double nx = (lay.collides(pr, f, 0.0, y, ctx, id) < 0)
                    ? 0.0
                    : bisect(0.0, x, [&](double v) { return lay.collides(pr, f, v, y, ctx, id) < 0; }, 0.08);
                if (nx < x - 1e-4) x = nx;
            }
            if (x < old_x - 1e-4 || std::abs(y - old_y) > 1e-4) {
                lay.grid.remove((uint32_t)id, it.bb);
                it.x = x;
                it.y = y;
                it.bb = f.bb_at(x, y);
                lay.items[id] = it;
                lay.grid.add((uint32_t)id, it.bb);
                any_moved = true;
            }
        }
        if (!any_moved) break;
    }
    return lay.items;
}

// Rim fill: greedily add missing pieces for sets n+1, n+2... into [0, L] x [0, W].
inline std::vector<Item> rim_fill(const Prob& pr, const std::vector<Item>& base, int ny, Ctx& ctx) {
    GreedyLayout lay(pr.L, pr.W, base.size() * 2 + 64);
    for (const auto& it : base) lay.add(it);
    auto cnt = pr.counts(base);
    int n = pr.n_sets(cnt);
    std::vector<Item> ok_items = lay.items;
    while (!ctx.stop()) {
        std::vector<int> need;
        for (size_t t = 0; t < pr.qty.size(); ++t) {
            int want = (n + 1) * pr.qty[t];
            for (int k = cnt[t]; k < want; ++k) need.push_back((int)t);
        }
        std::sort(need.begin(), need.end(), [&](int a, int b) { return pr.area[a] > pr.area[b]; });
        bool success = true;
        for (int t : need) {
            if (ctx.stop()) { success = false; break; }
            Item placed;
            if (place_piece_blf(lay, pr, t, pr.L, pr.W, ny, ctx, placed)) {
                lay.add(placed);
                cnt[t]++;
            } else {
                success = false;
                break;
            }
        }
        if (!success) break;
        n++;
        ok_items = lay.items;
    }
    return ok_items;
}

// ===========================================================================
// Sparrow-style overlap minimization engine (works on any [0, cont_l] x [0, cont_w])
// ===========================================================================
struct SepEngine {
    const Prob& pr;
    double cont_l, cont_w;
    double g;
    std::vector<Item> items;
    Grid grid;
    std::vector<std::vector<std::pair<uint32_t, double>>> coll;
    std::unordered_map<uint64_t, double> weights;
    std::vector<uint32_t> buf;
    Rng rng;

    static inline uint64_t pair_key(uint32_t a, uint32_t b) {
        if (a > b) std::swap(a, b);
        return ((uint64_t)a << 32) | (uint64_t)b;
    }

    SepEngine(const Prob& prob, double cl, double cw, const std::vector<Item>& init, double gap, uint64_t seed)
        : pr(prob), cont_l(cl), cont_w(cw), g(gap), grid(cl, cw, init.size() + 64), rng(seed) {
        items.reserve(init.size() + 64);
        coll.reserve(init.size() + 64);
        for (const auto& it : init) push_raw(it);
    }

    uint32_t push_raw(const Item& it) {
        uint32_t id = (uint32_t)items.size();
        items.push_back(it);
        coll.emplace_back();
        grid.add(id, it.bb);
        return id;
    }

    // Recompute all pairwise collisions (needed after clamping items into a shrunk strip).
    void rebuild_collisions(Ctx& ctx) {
        for (auto& c : coll) c.clear();
        for (size_t i = 0; i < items.size(); ++i) {
            const Item& a = items[i];
            const Form& fa = pr.forms[a.t][a.r];
            uint64_t visits = grid.query(a.bb, g, buf);
            ctx.work += 1 + visits / 4;
            for (uint32_t j : buf) {
                if (j <= i) continue;
                const Item& b = items[j];
                if (!a.bb.near(b.bb, g)) continue;
                const Form& fb = pr.forms[b.t][b.r];
                ctx.work += (uint64_t)(pr.nv[a.t] * pr.nv[b.t] / 512);
                if (separated(fa, a.x, a.y, fb, b.x, b.y, g, ctx.sc, ctx.work)) continue;
                double v = proxy(a.t, a.r, a.x, a.y, b.t, b.r, b.x, b.y, ctx.work);
                coll[i].push_back({j, v});
                coll[j].push_back({(uint32_t)i, v});
            }
        }
    }

    inline bool feasible_range(int t, int r, double& mx, double& my) const {
        const Form& f = pr.forms[t][r];
        mx = cont_l - f.w;
        my = cont_w - f.h;
        return mx >= -1e-9 && my >= -1e-9;
    }

    inline double proxy(int ta, int ra, double xa, double ya,
                        int tb, int rb, double xb, double yb, uint64_t& work) const {
        const auto& pa = pr.forms[ta][ra].poles;
        const auto& pb = pr.forms[tb][rb].poles;
        double eps = 0.01 * 0.5 * (pr.sf[ta] + pr.sf[tb]);
        double q = 0.0;
        for (const auto& a : pa) {
            double cx = a.c.x + xa, cy = a.c.y + ya;
            for (const auto& b : pb) {
                double dx = cx - (b.c.x + xb);
                double dy = cy - (b.c.y + yb);
                double d = std::sqrt(dx * dx + dy * dy);
                double pen = a.r + b.r + g - d;
                double fv = (pen >= eps) ? pen : (eps * eps / (2.0 * eps - pen));
                q += fv * std::min(a.r, b.r);
            }
        }
        work += (uint64_t)(pa.size() * pb.size() / 8) + 1;
        return std::max(std::sqrt(q), eps) * std::sqrt(pr.sf[ta] * pr.sf[tb]);
    }

    inline double weight(uint32_t i, uint32_t j) const {
        auto it = weights.find(pair_key(i, j));
        return (it == weights.end()) ? 1.0 : it->second;
    }

    double eval(uint32_t i, int r, double x, double y, double ub, Ctx& ctx,
                std::vector<std::pair<uint32_t, double>>* rec) {
        int t = items[i].t;
        const Form& f = pr.forms[t][r];
        BB bb = f.bb_at(x, y);
        uint64_t visits = grid.query(bb, g, buf);
        ctx.work += 1 + visits / 4;
        double sum = 0.0;
        for (uint32_t j : buf) {
            if (j == i) continue;
            const Item& o = items[j];
            if (!bb.near(o.bb, g)) continue;
            const Form& fo = pr.forms[o.t][o.r];
            ctx.work += (uint64_t)(pr.nv[t] * pr.nv[o.t] / 512);
            if (separated(f, x, y, fo, o.x, o.y, g, ctx.sc, ctx.work)) continue;
            double v = proxy(t, r, x, y, o.t, o.r, o.x, o.y, ctx.work);
            if (rec) rec->push_back({j, v});
            sum += weight(i, j) * v;
            if (!rec && sum > ub) break;
        }
        return sum;
    }

    void set_item(uint32_t i, int r, double x, double y, Ctx& ctx) {
        Item old = items[i];
        grid.remove(i, old.bb);
        for (auto [j, _] : coll[i]) {
            auto& cj = coll[j];
            for (size_t k = 0; k < cj.size(); ++k) {
                if (cj[k].first == i) {
                    cj[k] = cj.back();
                    cj.pop_back();
                    break;
                }
            }
        }
        coll[i].clear();
        const Form& f = pr.forms[old.t][r];
        Item it{old.t, r, x, y, f.bb_at(x, y)};
        items[i] = it;
        std::vector<std::pair<uint32_t, double>> rec;
        eval(i, r, x, y, 1e300, ctx, &rec);
        for (auto [j, v] : rec) coll[j].push_back({i, v});
        coll[i] = std::move(rec);
        grid.add(i, it.bb);
    }

    bool insert(int t, Ctx& ctx) {
        int r0 = -1;
        double mx = 0.0, my = 0.0;
        for (int r = 0; r < (int)pr.forms[t].size(); ++r) {
            if (feasible_range(t, r, mx, my)) { r0 = r; break; }
        }
        if (r0 < 0) return false;
        const Form& f = pr.forms[t][r0];
        Item it{t, r0, 0.0, 0.0, f.bb_at(0.0, 0.0)};
        uint32_t id = push_raw(it);
        set_item(id, r0, 0.0, 0.0, ctx);
        move_item(id, 180, 0, ctx);
        return true;
    }

    double total() const {
        double s = 0.0;
        for (const auto& c : coll)
            for (auto [_, v] : c) s += v;
        return 0.5 * s;
    }

    size_t n_colliding() const {
        size_t n = 0;
        for (const auto& c : coll) if (!c.empty()) n++;
        return n;
    }

    struct Cand {
        double v;
        int r;
        double x, y;
    };

    Cand descend(uint32_t i, Cand c, double size, Ctx& ctx) {
        int t = items[i].t;
        double mx = 0.0, my = 0.0;
        if (!feasible_range(t, c.r, mx, my)) return c;
        mx = std::max(0.0, mx);
        my = std::max(0.0, my);
        double st = 0.05 * size;
        int it = 0;
        static constexpr double DIRS[4][2] = {{1, 0}, {-1, 0}, {0, 1}, {0, -1}};
        while (st > 0.01 && c.v > 0.0 && it < 70) {
            it++;
            if (ctx.stop()) break;
            bool moved = false;
            for (int d = 0; d < 4; ++d) {
                double nx = std::clamp(c.x + DIRS[d][0] * st, 0.0, mx);
                double ny = std::clamp(c.y + DIRS[d][1] * st, 0.0, my);
                if (nx == c.x && ny == c.y) continue;
                double nv = eval(i, c.r, nx, ny, c.v, ctx, nullptr);
                if (nv < c.v) {
                    c.v = nv;
                    c.x = nx;
                    c.y = ny;
                    moved = true;
                    break;
                }
            }
            st *= moved ? 1.2 : 0.5;
        }
        return c;
    }

    void move_item(uint32_t i, int n_glob, int n_loc, Ctx& ctx) {
        Item cur = items[i];
        int t = cur.t;
        int nr = (int)pr.forms[t].size();
        double cur_v = eval(i, cur.r, cur.x, cur.y, 1e300, ctx, nullptr);
        std::vector<Cand> top;
        top.reserve(4);
        top.push_back({cur_v, cur.r, cur.x, cur.y});
        auto push_top = [&](const Cand& c) {
            top.push_back(c);
            std::sort(top.begin(), top.end(), [](const Cand& a, const Cand& b) { return a.v < b.v; });
            if (top.size() > 3) top.resize(3);
        };
        double size = std::max(pr.forms[t][cur.r].w, pr.forms[t][cur.r].h);
        for (int k = 0; k < n_glob + n_loc; ++k) {
            if (ctx.stop()) break;
            int r;
            double x, y, mx = 0.0, my = 0.0;
            if (k < n_glob) {
                r = (int)rng.below((size_t)nr);
                if (!feasible_range(t, r, mx, my)) continue;
                mx = std::max(0.0, mx);
                my = std::max(0.0, my);
                x = rng.f() * mx;
                y = rng.f() * my;
            } else {
                r = (rng.f() < 0.7) ? cur.r : (int)rng.below((size_t)nr);
                if (!feasible_range(t, r, mx, my)) continue;
                mx = std::max(0.0, mx);
                my = std::max(0.0, my);
                const Form& fr = pr.forms[t][r];
                double cx = cur.x + 0.5 * pr.forms[t][cur.r].w - 0.5 * fr.w;
                double cy = cur.y + 0.5 * pr.forms[t][cur.r].h - 0.5 * fr.h;
                double rad = 0.5 * size;
                x = std::clamp(cx + (rng.f() * 2.0 - 1.0) * rad, 0.0, mx);
                y = std::clamp(cy + (rng.f() * 2.0 - 1.0) * rad, 0.0, my);
            }
            double ub = (top.size() < 3) ? 1e300 : top.back().v;
            double v = eval(i, r, x, y, ub, ctx, nullptr);
            if (v < ub || top.size() < 3) push_top({v, r, x, y});
            if (v == 0.0) break;
        }
        Cand best = top[0];
        auto top_copy = top;
        for (const auto& c : top_copy) {
            if (best.v == 0.0) break;
            Cand d = descend(i, c, size, ctx);
            if (d.v < best.v) best = d;
        }
        if (best.v < cur_v || (best.v <= cur_v && (best.r != cur.r || best.x != cur.x || best.y != cur.y))) {
            set_item(i, best.r, best.x, best.y, ctx);
        }
    }

    void update_weights() {
        double vmax = 0.0;
        for (const auto& c : coll)
            for (auto [_, v] : c)
                if (v > vmax) vmax = v;
        std::vector<std::pair<uint64_t, double>> hit;
        for (uint32_t i = 0; i < (uint32_t)coll.size(); ++i) {
            for (auto [j, v] : coll[i]) {
                if (j > i) hit.push_back({pair_key(i, j), v});
            }
        }
        for (auto it = weights.begin(); it != weights.end();) {
            it->second = std::max(it->second * 0.95, 1.0);
            if (it->second <= 1.0) it = weights.erase(it);
            else ++it;
        }
        double denom = std::max(vmax, 1e-12);
        for (auto [k, v] : hit) {
            double m = 1.2 + 0.8 * v / denom;
            auto it = weights.find(k);
            if (it == weights.end()) weights[k] = m;
            else it->second *= m;
        }
    }

    void restore(const std::vector<Item>& saved, Ctx& ctx) {
        for (uint32_t i = 0; i < (uint32_t)saved.size(); ++i) {
            const Item& it = saved[i];
            const Item& cur = items[i];
            if (it.r != cur.r || it.x != cur.x || it.y != cur.y) {
                set_item(i, it.r, it.x, it.y, ctx);
            }
        }
    }

    bool separate(int n_strikes, int n_iter, int n_glob, int n_loc, Ctx& ctx) {
        if (total() == 0.0) return true;
        std::vector<Item> best_items = items;
        double best_total = total();
        for (int st = 0; st < n_strikes; ++st) {
            int no_imp = 0;
            while (no_imp < n_iter) {
                if (ctx.stop()) return false;
                std::vector<uint32_t> order;
                order.reserve(items.size());
                for (uint32_t i = 0; i < (uint32_t)items.size(); ++i) {
                    if (!coll[i].empty()) order.push_back(i);
                }
                for (size_t k = order.size(); k-- > 1;) {
                    size_t j = rng.below(k + 1);
                    std::swap(order[k], order[j]);
                }
                for (uint32_t i : order) {
                    if (coll[i].empty()) continue;
                    move_item(i, n_glob, n_loc, ctx);
                    if (ctx.stop()) return false;
                }
                double tot = total();
                if (tot == 0.0) return true;
                if (tot < best_total) {
                    best_total = tot;
                    best_items = items;
                    no_imp = 0;
                } else {
                    no_imp++;
                }
                update_weights();
            }
            restore(best_items, ctx);
        }
        return false;
    }
};

// Normalize items so min_x == 0 and return max_x (strip length).
inline double normalize_x(std::vector<Item>& items) {
    if (items.empty()) return 0.0;
    double min_x = 1e300, max_x = -1e300;
    for (const auto& it : items) {
        if (it.bb.x0 < min_x) min_x = it.bb.x0;
        if (it.bb.x1 > max_x) max_x = it.bb.x1;
    }
    if (min_x > 1e-9) {
        for (auto& it : items) {
            it.x -= min_x;
            it.bb = it.bb.shift(-min_x, 0.0);
        }
        max_x -= min_x;
    }
    return max_x;
}

// Sparrow 2DISPP strip compression: given a feasible layout of height W, iteratively
// shrink strip length L_strip (uniformly scaling x to close inter-block gaps) and resolve overlaps.
inline double compress_strip(const Prob& pr, std::vector<Item>& best_items,
                             double cont_w, uint64_t seed, int n_strikes, int n_iter,
                             int n_glob, int n_loc, Ctx& ctx, double init_shrink = 0.035) {
    if (best_items.empty()) return 0.0;
    double best_l = normalize_x(best_items);
    // Compute lower bound on strip length (widest piece in its narrowest feasible orientation)
    double min_possible_l = 0.0;
    for (const auto& it : best_items) {
        double mw = 1e300;
        for (const auto& f : pr.forms[it.t]) {
            if (f.h <= cont_w + 1e-9 && f.w < mw) mw = f.w;
        }
        if (mw < 1e299 && mw > min_possible_l) min_possible_l = mw;
    }
    double shrink = init_shrink;
    double min_shrink = std::min(0.003, init_shrink * 0.25);
    uint64_t attempt = 0;
    while (!ctx.stop() && shrink >= min_shrink) {
        double target_l = best_l * (1.0 - shrink);
        if (target_l < min_possible_l + 1e-6) {
            shrink *= 0.5;
            continue;
        }
        double scale_x = target_l / std::max(best_l, 1e-9);
        // Uniformly compress x into [0, target_l] x [0, cont_w] so gaps across all blocks close together
        std::vector<Item> clamped = best_items;
        bool ok_clamp = true;
        for (auto& it : clamped) {
            const Form* f = &pr.forms[it.t][it.r];
            if (f->w > target_l + 1e-9) {
                int nr = -1;
                for (int r = 0; r < (int)pr.forms[it.t].size(); ++r) {
                    if (pr.forms[it.t][r].w <= target_l + 1e-9 && pr.forms[it.t][r].h <= cont_w + 1e-9) {
                        nr = r;
                        break;
                    }
                }
                if (nr < 0) { ok_clamp = false; break; }
                it.r = nr;
                f = &pr.forms[it.t][nr];
            }
            double mx = std::max(0.0, target_l - f->w);
            double my = std::max(0.0, cont_w - f->h);
            it.x = std::clamp(it.x * scale_x, 0.0, mx);
            it.y = std::clamp(it.y, 0.0, my);
            it.bb = f->bb_at(it.x, it.y);
        }
        if (!ok_clamp) { shrink *= 0.5; continue; }

        SepEngine sep(pr, target_l, cont_w, clamped, ctx.g,
                      seed ^ (0x517CC1B727220A95ULL * (++attempt)));
        sep.rebuild_collisions(ctx);
        if (sep.separate(n_strikes, n_iter, n_glob, n_loc, ctx)) {
            double new_l = normalize_x(sep.items);
            if (new_l < best_l - 1e-6) {
                best_l = new_l;
                best_items = std::move(sep.items);
                shrink = std::min(init_shrink * 1.25, shrink * 1.1);
            } else {
                shrink *= 0.5;
            }
        } else {
            shrink *= 0.5;
        }
    }
    return best_l;
}
