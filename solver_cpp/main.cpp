// periodic_solver: Section 4.2 Periodic Block (m=1..4, 2DISPP height W=1500)
// + Double Lattice (Costa 2009, 180-deg alternating)
// + Boundary Removal & Global Compression
// + Residual Strip Fill & Global Separation (4.1).
//
// CLI contract (bench.py v2):
//   periodic_solver INPUT.json OUTPUT.json [--effort F] [--seed N] [--deadline-s S]
//   stderr last line: STATS {"work":..,"cpu_s":..,"deadline_hit":..,"best_work":..}

#include "geom.hpp"
#include "json.hpp"
#include "sparrow.hpp"
#include "atomic_write.hpp"

#include <algorithm>
#include <cmath>
#include <cstdio>
#include <cstdlib>
#include <ctime>
#include <fstream>
#include <iomanip>
#include <iostream>
#include <sstream>
#include <string>
#include <vector>

constexpr double GAP = 1.0005;
constexpr double GAP_CHECK = 1.0002;
// Work budget at effort = 1.0 (comparable to S3_E002's 1.9e9 total work).
constexpr double WORK_FULL = 1.8e9;

struct Args {
    std::string input;
    std::string output;
    double effort = 1.0;
    uint64_t seed = 1;
    double deadline_s = 100.0;
};

static Args parse_args(int argc, char** argv) {
    Args a;
    std::vector<std::string> pos;
    for (int i = 1; i < argc; ++i) {
        std::string s = argv[i];
        if (s == "--effort" && i + 1 < argc) {
            a.effort = std::atof(argv[++i]);
        } else if (s == "--seed" && i + 1 < argc) {
            a.seed = (uint64_t)std::strtoull(argv[++i], nullptr, 10);
        } else if (s == "--deadline-s" && i + 1 < argc) {
            a.deadline_s = std::atof(argv[++i]);
        } else {
            pos.push_back(s);
        }
    }
    if (pos.size() != 2) {
        std::cerr << "Usage: periodic_solver INPUT.json OUTPUT.json [--effort F] [--seed N] [--deadline-s S]\n";
        std::exit(2);
    }
    a.input = pos[0];
    a.output = pos[1];
    return a;
}

static Prob load_problem(const std::string& path) {
    std::ifstream ifs(path);
    if (!ifs) {
        std::cerr << "Cannot open input: " << path << "\n";
        std::exit(2);
    }
    std::stringstream ss;
    ss << ifs.rdbuf();
    RawProblem raw = JsonParser(ss.str()).parse();

    Prob pr;
    pr.L = raw.L;
    pr.W = raw.W;
    pr.set_area = 0.0;
    pr.total_per_set = 0;
    for (const auto& rp : raw.pieces) {
        pr.ids.push_back(rp.id);
        pr.qty.push_back(rp.quantity);
        pr.total_per_set += rp.quantity;
        if (rp.is_circle) {
            double a = PI * rp.radius * rp.radius;
            pr.area.push_back(a);
            pr.hull_area.push_back(a);
            pr.sf.push_back(std::sqrt(std::max(a, 1e-9)));
            pr.nv.push_back(1);
            pr.circ.push_back(true);
            pr.forms.push_back({Form::circle(rp.radius)});
            pr.set_area += a * rp.quantity;
        } else {
            std::vector<P> pts;
            pts.reserve(rp.vertices.size());
            for (auto [x, y] : rp.vertices) pts.push_back({x, y});
            double a = poly_area(pts);
            double ha = poly_area(convex_hull(pts));
            auto base_poles = compute_poles(pts, 12);
            std::vector<Form> fs;
            for (double deg : {0.0, 90.0, 180.0, 270.0}) {
                fs.push_back(Form::from_poly(pts, deg, base_poles));
            }
            double phi = min_bbox_angle(pts);
            if (phi > 0.5 && phi < 89.5) {
                for (int k = 0; k < 4; ++k) {
                    fs.push_back(Form::from_poly(pts, phi + 90.0 * k, base_poles));
                }
            }
            pr.area.push_back(a);
            pr.hull_area.push_back(ha);
            pr.sf.push_back(std::sqrt(std::max(ha, 1e-9)));
            pr.nv.push_back((int)pts.size());
            pr.circ.push_back(false);
            pr.forms.push_back(std::move(fs));
            pr.set_area += a * rp.quantity;
        }
    }
    pr.n_ub = (pr.set_area > 0.0) ? (int)std::floor((pr.L * pr.W) / pr.set_area) : 0;
    return pr;
}

static std::pair<int, std::vector<Item>> select_complete(const Prob& pr, const std::vector<Item>& items) {
    auto cnt = pr.counts(items);
    int n = pr.n_sets(cnt);
    std::vector<std::vector<Item>> by_t(pr.qty.size());
    for (const auto& it : items) by_t[it.t].push_back(it);
    std::vector<Item> out;
    out.reserve((size_t)n * (size_t)pr.total_per_set);
    for (size_t t = 0; t < pr.qty.size(); ++t) {
        auto& v = by_t[t];
        std::sort(v.begin(), v.end(), [](const Item& a, const Item& b) {
            return a.x < b.x || (a.x == b.x && a.y < b.y);
        });
        size_t take = std::min(v.size(), (size_t)(n * pr.qty[t]));
        out.insert(out.end(), v.begin(), v.begin() + take);
    }
    return {n, out};
}

static bool verify_layout(const Prob& pr, const std::vector<Item>& items) {
    Ctx ctx(UINT64_MAX, 1e9, GAP_CHECK);
    GreedyLayout lay(pr.L, pr.W, items.size() + 16);
    constexpr double eps = 1e-7;
    for (const auto& it : items) {
        if (it.bb.x0 < -eps || it.bb.y0 < -eps || it.bb.x1 > pr.L + eps || it.bb.y1 > pr.W + eps) {
            return false;
        }
        if (lay.collides(pr, pr.forms[it.t][it.r], it.x, it.y, ctx) >= 0) {
            return false;
        }
        lay.add(it);
    }
    return true;
}

static void write_output(const std::string& path, const Prob& pr, int n, const std::vector<Item>& items) {
    std::string tmp = path + ".tmp";
    FILE* fp = std::fopen(tmp.c_str(), "wb");
    if (!fp) {
        std::cerr << "Cannot write output: " << tmp << "\n";
        std::exit(2);
    }
    std::fputs("{\"placements\":[\n", fp);
    std::vector<int> seen(pr.qty.size(), 0);
    bool first = true;
    for (const auto& it : items) {
        int set_id = seen[it.t] / pr.qty[it.t] + 1;
        seen[it.t]++;
        if (set_id > n) continue;
        if (!first) std::fputs(",\n", fp);
        first = false;
        const Form& f = pr.forms[it.t][it.r];
        std::string eid = json_escape(pr.ids[it.t]);
        std::fprintf(fp, "{\"set_id\":%d,\"piece_id\":%s", set_id, eid.c_str());
        if (f.is_circle) {
            std::fprintf(fp, ",\"center\":[%.10f,%.10f]}", f.center.x + it.x, f.center.y + it.y);
        } else {
            std::fputs(",\"vertices\":[", fp);
            for (size_t k = 0; k < f.pts.size(); ++k) {
                if (k > 0) std::fputc(',', fp);
                std::fprintf(fp, "[%.10f,%.10f]", f.pts[k].x + it.x, f.pts[k].y + it.y);
            }
            std::fputs("]}", fp);
        }
    }
    std::fputs("\n]}\n", fp);
    finish_atomic_write(fp, tmp, path);  // S5 Bước 0: thay std::rename (không ghi đè trên Windows)
}

struct Best {
    int n = 0;
    double max_x = 1e300;
    std::vector<Item> items;
    uint64_t work = 0;
};

static double layout_max_x(const std::vector<Item>& items) {
    double mx = 0.0;
    for (const auto& it : items)
        if (it.bb.x1 > mx) mx = it.bb.x1;
    return mx;
}

static bool offer(const Args& args, const Prob& pr, Best& best, const std::vector<Item>& items, uint64_t work) {
    auto [n, sel] = select_complete(pr, items);
    double mx = layout_max_x(sel);
    if (n > best.n && verify_layout(pr, sel)) {
        best.n = n;
        best.max_x = mx;
        best.items = sel;
        best.work = work;
        write_output(args.output, pr, n, sel);
        return true;
    }
    if (n == best.n && n > 0 && mx < best.max_x - 1.0 && verify_layout(pr, sel)) {
        best.max_x = mx;
        best.items = sel;
    }
    return false;
}

// Check if block A@(0,0) and block B@(dx, dy) are separated by >= ctx.g
static bool blocks_separated(const Prob& pr, const std::vector<Item>& A,
                             const std::vector<Item>& B, double dx, double dy, Ctx& ctx) {
    double g = ctx.g;
    ctx.work += (uint64_t)(A.size() * B.size() / 16) + 1;
    for (const auto& a : A) {
        const Form& fa = pr.forms[a.t][a.r];
        for (const auto& b : B) {
            BB bbb = b.bb.shift(dx, dy);
            if (!a.bb.near(bbb, g)) continue;
            if (!separated(fa, a.x, a.y, pr.forms[b.t][b.r], b.x + dx, b.y + dy, g, ctx.sc, ctx.work)) {
                return false;
            }
        }
    }
    return true;
}

// Find minimum dx >= 0 such that B@(dx, 0) clears A@(0, 0) (and optionally all k*dx if same block)
static double find_min_dx_pair(const Prob& pr, const std::vector<Item>& A,
                               const std::vector<Item>& B, double lim, Ctx& ctx) {
    double st = std::max(lim / 48.0, 0.5);
    double prev = 0.0;
    double v = st;
    while (v < lim) {
        if (blocks_separated(pr, A, B, v, 0.0, ctx)) {
            return bisect(prev, v, [&](double d) { return blocks_separated(pr, A, B, d, 0.0, ctx); }, 0.05);
        }
        prev = v;
        v += st;
    }
    return bisect(prev, lim, [&](double d) { return blocks_separated(pr, A, B, d, 0.0, ctx); }, 0.05);
}

static double find_min_dx_self(const Prob& pr, const std::vector<Item>& A, double lim, Ctx& ctx) {
    auto ok = [&](double dx) {
        for (double k = 1.0; k * dx < lim; k += 1.0) {
            if (!blocks_separated(pr, A, A, k * dx, 0.0, ctx)) return false;
        }
        return true;
    };
    double st = std::max(lim / 48.0, 0.5);
    double prev = 0.0;
    double v = st;
    while (v < lim) {
        if (ok(v)) return bisect(prev, v, ok, 0.05);
        prev = v;
        v += st;
    }
    return bisect(prev, lim, ok, 0.05);
}

static double find_min_dy_self(const Prob& pr, const std::vector<Item>& A, double lim, Ctx& ctx) {
    auto ok = [&](double dy) {
        for (double k = 1.0; k * dy < lim; k += 1.0) {
            if (!blocks_separated(pr, A, A, 0.0, k * dy, ctx)) return false;
        }
        return true;
    };
    double st = std::max(lim / 32.0, 0.5);
    double prev = 0.0;
    double v = st;
    while (v < lim) {
        if (ok(v)) return bisect(prev, v, ok, 0.05);
        prev = v;
        v += st;
    }
    return bisect(prev, lim, ok, 0.05);
}

// Rotate an entire block by 180 degrees inside [0, len] x [0, W]
static std::vector<Item> rotate_block_180(const Prob& pr, const std::vector<Item>& blk, double len, double W) {
    std::vector<Item> out;
    out.reserve(blk.size());
    for (const auto& it : blk) {
        int r2 = pr.rot180(it.t, it.r);
        const Form& f = pr.forms[it.t][it.r];
        const Form& f2 = pr.forms[it.t][r2];
        double nx = std::clamp(len - (it.x + f.w), 0.0, std::max(0.0, len - f2.w));
        double ny = std::clamp(W - (it.y + f.h), 0.0, std::max(0.0, W - f2.h));
        out.push_back({it.t, r2, nx, ny, f2.bb_at(nx, ny)});
    }
    return out;
}

// Build an initial feasible greedy strip for even `m` sets using 180-deg paired units
static bool build_initial_pair_block(const Prob& pr, const std::vector<std::vector<Unit>>& pair_vars,
                                     int m, double max_l, int ny, Ctx& ctx,
                                     std::vector<Item>& out_items, double& out_len) {
    if (m <= 0 || (m % 2) != 0) return false;
    int pairs_per_set_mult = m / 2;
    std::vector<int> order;
    for (size_t t = 0; t < pr.qty.size(); ++t) {
        for (int k = 0; k < pairs_per_set_mult * pr.qty[t]; ++k) order.push_back((int)t);
    }
    std::sort(order.begin(), order.end(), [&](int a, int b) { return pr.area[a] > pr.area[b]; });
    GreedyLayout lay(max_l, pr.W, order.size() * 2 + 16);
    for (int t : order) {
        if (ctx.stop()) return false;
        int vi = 0;
        double x = 0.0, y = 0.0;
        if (!place_unit_blf(lay, pr, pair_vars[t], max_l, pr.W, ny, ctx, vi, x, y)) return false;
        for (const auto& mem : pair_vars[t][vi].mem) {
            const Form& f = pr.forms[mem.t][mem.r];
            lay.add({mem.t, mem.r, x + mem.dx, y + mem.dy, f.bb_at(x + mem.dx, y + mem.dy)});
        }
    }
    out_items = std::move(lay.items);
    out_len = normalize_x(out_items);
    return true;
}

// Build an initial feasible greedy strip for `m` sets in height W
static bool build_initial_block(const Prob& pr, int m, double max_l, int ny, bool global_sort,
                                Ctx& ctx, std::vector<Item>& out_items, double& out_len) {
    std::vector<int> order;
    order.reserve((size_t)m * (size_t)pr.total_per_set);
    if (global_sort) {
        for (size_t t = 0; t < pr.qty.size(); ++t) {
            for (int k = 0; k < m * pr.qty[t]; ++k) order.push_back((int)t);
        }
        std::sort(order.begin(), order.end(), [&](int a, int b) { return pr.area[a] > pr.area[b]; });
    } else {
        std::vector<int> one_set;
        for (size_t t = 0; t < pr.qty.size(); ++t)
            for (int k = 0; k < pr.qty[t]; ++k) one_set.push_back((int)t);
        std::sort(one_set.begin(), one_set.end(), [&](int a, int b) { return pr.area[a] > pr.area[b]; });
        for (int s = 0; s < m; ++s) order.insert(order.end(), one_set.begin(), one_set.end());
    }
    GreedyLayout lay(max_l, pr.W, order.size() + 16);
    for (int t : order) {
        if (ctx.stop()) return false;
        Item it;
        if (!place_piece_blf(lay, pr, t, max_l, pr.W, ny, ctx, it)) return false;
        lay.add(it);
    }
    out_items = std::move(lay.items);
    out_len = normalize_x(out_items);
    return true;
}

// If a block is much shorter vertically than W (e.g., tiny-piece edge cases),
// stack vertical copies first so horizontal periodic tiling uses full sheet width W.
static std::vector<Item> stack_vertical_if_short(const Prob& pr, std::vector<Item> blk, Ctx& ctx) {
    if (blk.empty()) return blk;
    double min_y = 1e300, max_y = -1e300;
    for (const auto& it : blk) {
        min_y = std::min(min_y, it.bb.y0);
        max_y = std::max(max_y, it.bb.y1);
    }
    if (min_y > 1e-9) {
        for (auto& it : blk) {
            it.y -= min_y;
            it.bb = it.bb.shift(0.0, -min_y);
        }
        max_y -= min_y;
    }
    if (max_y * 2.0 + ctx.g > pr.W + 1e-6) return blk;
    double dy = find_min_dy_self(pr, blk, max_y + ctx.g + 1e-6, ctx);
    int rows = (int)std::floor((pr.W - max_y + 1e-7) / dy) + 1;
    if (rows <= 1) return blk;
    // Cap stacked block size so pairwise checks stay fast
    while (rows > 1 && (int)blk.size() * rows > 200) rows--;
    std::vector<Item> col;
    col.reserve(blk.size() * (size_t)rows);
    for (int r = 0; r < rows; ++r) {
        double sy = r * dy;
        for (const auto& it : blk) {
            BB nb = it.bb.shift(0.0, sy);
            if (nb.y1 <= pr.W + 1e-7) {
                col.push_back({it.t, it.r, it.x, it.y + sy, nb});
            }
        }
    }
    return col;
}

struct TileCandidate {
    int n_sets = 0;
    double max_x = 1e300;
    int m = 0;
    const char* mode = "";
    std::vector<Item> items;
};

// Tile a block horizontally (standard periodic + Costa 2009 double lattice 180-deg alternating)
static void generate_periodic_candidates(const Prob& pr, const std::vector<Item>& raw_blk, int m,
                                         Ctx& ctx, std::vector<TileCandidate>& cands) {
    if (raw_blk.empty()) return;
    std::vector<Item> blk = stack_vertical_if_short(pr, raw_blk, ctx);
    double ell = normalize_x(blk);
    if (ell > pr.L + 1e-7) return;

    double g = ctx.g;
    // 1. Standard periodic (B, B, B, ...) with exact interlocking pitch dx_same <= ell + g
    double dx_same = find_min_dx_self(pr, blk, ell + g + 1e-6, ctx);
    {
        std::vector<Item> placed;
        for (int k = 0;; ++k) {
            double sx = k * dx_same;
            if (sx + ell > pr.L + 1e-7) break;
            for (const auto& it : blk) {
                placed.push_back({it.t, it.r, it.x + sx, it.y, it.bb.shift(sx, 0.0)});
            }
        }
        if (!placed.empty()) {
            int n = pr.n_sets(pr.counts(placed));
            cands.push_back({n, layout_max_x(placed), m, "periodic", std::move(placed)});
        }
    }

    // 2. Double lattice (Costa 2009): alternating B and B_180
    std::vector<Item> blk180 = rotate_block_180(pr, blk, ell, pr.W);
    double dx_01 = find_min_dx_pair(pr, blk, blk180, ell + g + 1e-6, ctx);
    double dx_10 = find_min_dx_pair(pr, blk180, blk, ell + g + 1e-6, ctx);
    // Ensure B@(0) and B@(dx_01 + dx_10) are separated (and same for B180)
    double pitch = dx_01 + dx_10;
    if (pitch < dx_same) {
        double extra = dx_same - pitch;
        dx_10 += extra;
        pitch = dx_same;
    }
    // Also ensure B180@(dx_01) and B180@(dx_01 + pitch) are separated
    double dx_11 = find_min_dx_self(pr, blk180, ell + g + 1e-6, ctx);
    if (pitch < dx_11) {
        dx_10 += (dx_11 - pitch);
        pitch = dx_11;
    }
    // Try both starting phases: (B, B180, B, ...) and (B180, B, B180, ...)
    for (int phase = 0; phase < 2; ++phase) {
        const auto& first_b = (phase == 0) ? blk : blk180;
        const auto& second_b = (phase == 0) ? blk180 : blk;
        double d_first = (phase == 0) ? dx_01 : dx_10;
        std::vector<Item> placed;
        for (int q = 0;; ++q) {
            double sx0 = q * pitch;
            if (sx0 + ell > pr.L + 1e-7) break;
            for (const auto& it : first_b) {
                placed.push_back({it.t, it.r, it.x + sx0, it.y, it.bb.shift(sx0, 0.0)});
            }
            double sx1 = sx0 + d_first;
            if (sx1 + ell > pr.L + 1e-7) break;
            for (const auto& it : second_b) {
                placed.push_back({it.t, it.r, it.x + sx1, it.y, it.bb.shift(sx1, 0.0)});
            }
        }
        if (!placed.empty()) {
            int n = pr.n_sets(pr.counts(placed));
            cands.push_back({n, layout_max_x(placed), m, phase == 0 ? "double01" : "double10", std::move(placed)});
        }
    }
}

static void solve_all(const Args& args, const Prob& pr, Ctx& ctx, Best& best) {
    uint64_t total_budget = ctx.limit;
    uint64_t budget_stage1 = (uint64_t)(total_budget * 0.35);
    uint64_t budget_stage3 = (uint64_t)(total_budget * 0.55); // cumulative after stage 3

    // =========================================================================
    // Stage 1: Solve 2DISPP (height W=1500) for m = 1, 2, 3, 4 sets
    // =========================================================================
    std::vector<int> ms;
    for (int m = 1; m <= 4; ++m) {
        if (m <= std::max(1, pr.n_ub)) ms.push_back(m);
    }
    // Precompute 180-deg paired units for even m (m=2, 4)
    std::vector<std::vector<Unit>> pair_vars(pr.qty.size());
    if (ms.size() >= 2) {
        for (size_t t = 0; t < pr.qty.size(); ++t) {
            pair_vars[t].reserve(pr.forms[t].size());
            for (size_t r = 0; r < pr.forms[t].size(); ++r) {
                pair_vars[t].push_back(make_pair_unit(pr, (int)t, (int)r, ctx));
            }
        }
    }
    std::vector<TileCandidate> cands;
    if (!ms.empty()) {
        // Weight Stage-1 budget: m=2 gets highest share (interlocking 180-deg pairs)
        static constexpr double M_WEIGHT[5] = {0.0, 0.18, 0.34, 0.24, 0.24};
        double wsum = 0.0;
        for (int m : ms) wsum += M_WEIGHT[m];
        uint64_t avail_s1 = (budget_stage1 > ctx.work) ? (budget_stage1 - ctx.work) : 0;
        for (size_t idx = 0; idx < ms.size(); ++idx) {
            if (ctx.hit) break;
            int m = ms[idx];
            uint64_t slice = (uint64_t)((double)avail_s1 * (M_WEIGHT[m] / wsum));
            uint64_t sub_limit = std::min(total_budget, ctx.work + slice);
            ctx.limit = sub_limit;

            // Upper bound on initial strip length for m sets
            double init_max_l = std::max(pr.L * 2.0, (double)m * pr.L);
            std::vector<Item> best_blk;
            double best_ell = 1e300;
            if ((m % 2) == 0) {
                std::vector<Item> blk;
                double ell = 0.0;
                if (build_initial_pair_block(pr, pair_vars, m, init_max_l, 24, ctx, blk, ell)) {
                    if (ell < best_ell) {
                        best_ell = ell;
                        best_blk = std::move(blk);
                    }
                }
            }
            for (bool global_sort : {true, false}) {
                std::vector<Item> blk;
                double ell = 0.0;
                if (build_initial_block(pr, m, init_max_l, 20, global_sort, ctx, blk, ell)) {
                    if (ell < best_ell) {
                        best_ell = ell;
                        best_blk = std::move(blk);
                    }
                }
            }
            if (best_blk.empty()) continue;

            // Compress block via Sparrow 2DISPP strip shrink
            double ell_opt = compress_strip(
                pr, best_blk, pr.W,
                args.seed ^ (0x9E3779B97F4A7C15ULL * (uint64_t)m),
                /*n_strikes=*/2, /*n_iter=*/30, /*n_glob=*/35, /*n_loc=*/20, ctx);

            // Restore generous limit briefly so periodic pitch checks don't get aborted mid-way
            ctx.limit = total_budget;
            generate_periodic_candidates(pr, best_blk, m, ctx, cands);
            std::cerr << "  m=" << m << " ell=" << std::fixed << std::setprecision(1) << ell_opt
                      << " work=" << ctx.work << " t=" << std::setprecision(2) << ctx.elapsed_s() << "s\n";
        }
    }

    ctx.limit = total_budget;
    for (const auto& c : cands) {
        offer(args, pr, best, c.items, ctx.work);
    }

    // Sort candidates: highest n_sets first, then smallest max_x (largest residual strip)
    std::sort(cands.begin(), cands.end(), [](const TileCandidate& a, const TileCandidate& b) {
        if (a.n_sets != b.n_sets) return a.n_sets > b.n_sets;
        return a.max_x < b.max_x;
    });

    // =========================================================================
    // Stage 3: Remove block boundaries -> Global Compression -> Residual Rim Fill
    // =========================================================================
    ctx.limit = budget_stage3;
    int tried = 0;
    for (const auto& c : cands) {
        if (ctx.stop() || tried >= 2) break;
        tried++;
        // Step 3a: Fast left-slide compaction (immediately breaks block walls)
        std::vector<Item> comp = compact_left(pr, c.items, pr.L, pr.W, ctx);
        offer(args, pr, best, comp, ctx.work);

        // Step 3b: Global Sparrow strip compression on all k*m sets
        uint64_t comp_limit = std::min(budget_stage3, ctx.work + (budget_stage3 - ctx.work) / 2);
        uint64_t saved_lim = ctx.limit;
        ctx.limit = comp_limit;
        compress_strip(pr, comp, pr.W,
                       args.seed ^ (0xBF58476D1CE4E5B9ULL * (uint64_t)tried),
                       /*n_strikes=*/1, /*n_iter=*/20, /*n_glob=*/30, /*n_loc=*/20, ctx,
                       /*init_shrink=*/0.012);
        ctx.limit = saved_lim;
        offer(args, pr, best, comp, ctx.work);

        // Step 3c: Greedy rim fill into the freed residual strip [max_x, L] x [0, W]
        std::vector<Item> filled = rim_fill(pr, comp, 20, ctx);
        offer(args, pr, best, filled, ctx.work);
    }

    // Fallback: if no periodic candidate fit (e.g. n_ub <= 1 or huge pieces), try direct rim_fill
    ctx.limit = total_budget;
    if (best.n == 0 && !ctx.stop()) {
        std::vector<Item> filled = rim_fill(pr, {}, 24, ctx);
        offer(args, pr, best, filled, ctx.work);
    }

    std::cerr << "after_stage3: best_n=" << best.n << " max_x=" << std::fixed << std::setprecision(1)
              << best.max_x << " work=" << ctx.work << " t=" << std::setprecision(2) << ctx.elapsed_s() << "s\n";

    // =========================================================================
    // Stage 4: Global Fixed-Container Separation (4.1) for n+1, n+2...
    // =========================================================================
    uint64_t attempt = 0;
    while (!ctx.stop()) {
        if (best.n >= pr.n_ub && pr.n_ub > 0) break;
        uint64_t seed = args.seed * 0x9E3779B97F4A7C15ULL ^ (0xA5A50000ULL + attempt);
        SepEngine sep(pr, pr.L, pr.W, best.items, GAP, seed);
        while (!ctx.stop()) {
            int goal = best.n + 1;
            auto cnt = pr.counts(sep.items);
            std::vector<int> need;
            for (size_t t = 0; t < pr.qty.size(); ++t) {
                int want = goal * pr.qty[t];
                for (int k = cnt[t]; k < want; ++k) need.push_back((int)t);
            }
            std::sort(need.begin(), need.end(), [&](int a, int b) { return pr.area[a] > pr.area[b]; });
            for (int t : need) {
                if (ctx.stop()) break;
                if (!sep.insert(t, ctx)) {
                    return; // piece cannot fit sheet in any orientation
                }
            }
            if (ctx.stop()) break;
            if (!sep.separate(3, 50, 50, 25, ctx)) {
                break;
            }
            int before = best.n;
            offer(args, pr, best, sep.items, ctx.work);
            if (best.n <= before) {
                return; // verify failed despite 0 overlap; avoid infinite loop
            }
        }
        attempt++;
    }
}

#ifndef PERIODIC_NO_MAIN
int main(int argc, char** argv) {
    std::clock_t cpu0 = std::clock();
    Args args = parse_args(argc, argv);

    // Write valid empty fallback immediately
    {
        FILE* fp = std::fopen(args.output.c_str(), "wb");
        if (fp) {
            std::fputs("{\"placements\":[]}\n", fp);
            std::fclose(fp);
        }
    }

    Prob pr = load_problem(args.input);
    uint64_t limit = (uint64_t)std::max(1.0, args.effort * WORK_FULL);
    Ctx ctx(limit, args.deadline_s, GAP);
    Best best;

    if (!pr.qty.empty()) {
        solve_all(args, pr, ctx, best);
    }

    double cpu_s = (double)(std::clock() - cpu0) / (double)CLOCKS_PER_SEC;
    std::cerr << "n=" << best.n << " best_work=" << best.work << "\n";
    std::cerr << "STATS {\"work\":" << ctx.work
              << ",\"cpu_s\":" << std::fixed << std::setprecision(4) << cpu_s
              << ",\"deadline_hit\":" << (ctx.hit ? "true" : "false")
              << ",\"best_work\":" << best.work << "}\n";
    return 0;
}
#endif  // PERIODIC_NO_MAIN
