#pragma once
// Exact f64 geometry kernel: polygons, circles, exact separation test, convex hull,
// min-area bbox orientation, and inscribed poles for overlap penalty proxy.
#include <algorithm>
#include <cmath>
#include <cstdint>
#include <limits>
#include <utility>
#include <vector>

constexpr double PI = 3.14159265358979323846;

struct P {
    double x = 0.0, y = 0.0;
};

struct BB {
    double x0 = 0.0, y0 = 0.0, x1 = 0.0, y1 = 0.0;

    static BB of_pts(const std::vector<P>& pts) {
        BB b{1e300, 1e300, -1e300, -1e300};
        for (const auto& p : pts) {
            if (p.x < b.x0) b.x0 = p.x;
            if (p.y < b.y0) b.y0 = p.y;
            if (p.x > b.x1) b.x1 = p.x;
            if (p.y > b.y1) b.y1 = p.y;
        }
        return b;
    }
    inline bool near(const BB& o, double g) const {
        return x0 < o.x1 + g && o.x0 < x1 + g && y0 < o.y1 + g && o.y0 < y1 + g;
    }
    inline BB shift(double dx, double dy) const {
        return {x0 + dx, y0 + dy, x1 + dx, y1 + dy};
    }
    inline double w() const { return x1 - x0; }
    inline double h() const { return y1 - y0; }
    inline BB merge(const BB& o) const {
        return {std::min(x0, o.x0), std::min(y0, o.y0), std::max(x1, o.x1), std::max(y1, o.y1)};
    }
};

struct Edge {
    P a, b;
    double x0, y0, x1, y1;
};

struct Pole {
    P c;
    double r;
};

struct Form {
    bool is_circle = false;
    std::vector<P> pts;
    std::vector<Edge> edges;
    P center{0.0, 0.0};
    double radius = 0.0;
    double w = 0.0, h = 0.0;
    double angle = 0.0;
    std::vector<Pole> poles;

    inline BB bb_at(double x, double y) const {
        return {x, y, x + w, y + h};
    }

    static std::pair<double, double> exact_sincos(double deg) {
        double d = std::fmod(deg, 360.0);
        if (d < 0.0) d += 360.0;
        if (d == 0.0) return {0.0, 1.0};
        if (d == 90.0) return {1.0, 0.0};
        if (d == 180.0) return {0.0, -1.0};
        if (d == 270.0) return {-1.0, 0.0};
        double rad = d * (PI / 180.0);
        return {std::sin(rad), std::cos(rad)};
    }

    static Form from_poly(const std::vector<P>& orig, double deg, const std::vector<Pole>& base_poles) {
        auto [s, c] = exact_sincos(deg);
        std::vector<P> rot(orig.size());
        for (size_t i = 0; i < orig.size(); ++i) {
            rot[i] = {c * orig[i].x - s * orig[i].y, s * orig[i].x + c * orig[i].y};
        }
        BB b = BB::of_pts(rot);
        Form f;
        f.is_circle = false;
        f.w = b.w();
        f.h = b.h();
        f.angle = deg;
        f.pts.resize(rot.size());
        for (size_t i = 0; i < rot.size(); ++i) {
            f.pts[i] = {rot[i].x - b.x0, rot[i].y - b.y0};
        }
        size_t n = f.pts.size();
        f.edges.resize(n);
        for (size_t i = 0; i < n; ++i) {
            P p1 = f.pts[i];
            P p2 = f.pts[(i + 1 == n) ? 0 : i + 1];
            f.edges[i] = {p1, p2, std::min(p1.x, p2.x), std::min(p1.y, p2.y),
                          std::max(p1.x, p2.x), std::max(p1.y, p2.y)};
        }
        f.poles.reserve(base_poles.size());
        for (const auto& pl : base_poles) {
            f.poles.push_back({{c * pl.c.x - s * pl.c.y - b.x0,
                                s * pl.c.x + c * pl.c.y - b.y0}, pl.r});
        }
        return f;
    }

    static Form circle(double r) {
        Form f;
        f.is_circle = true;
        f.center = {r, r};
        f.radius = r;
        f.w = 2.0 * r;
        f.h = 2.0 * r;
        f.angle = 0.0;
        f.poles.push_back({{r, r}, r});
        return f;
    }
};

inline double poly_area(const std::vector<P>& pts) {
    double s = 0.0;
    size_t n = pts.size();
    for (size_t i = 0; i < n; ++i) {
        const P& a = pts[i];
        const P& b = pts[(i + 1 == n) ? 0 : i + 1];
        s += a.x * b.y - b.x * a.y;
    }
    return 0.5 * std::abs(s);
}

inline double cross_p(P o, P a, P b) {
    return (a.x - o.x) * (b.y - o.y) - (a.y - o.y) * (b.x - o.x);
}

inline std::vector<P> convex_hull(std::vector<P> v) {
    std::sort(v.begin(), v.end(), [](const P& a, const P& b) {
        return a.x < b.x || (a.x == b.x && a.y < b.y);
    });
    std::vector<P> h;
    h.reserve(v.size() * 2);
    for (const auto& p : v) {
        while (h.size() >= 2 && cross_p(h[h.size() - 2], h[h.size() - 1], p) <= 0.0) h.pop_back();
        h.push_back(p);
    }
    size_t lo = h.size() + 1;
    for (size_t i = v.size(); i-- > 0;) {
        if (i + 1 == v.size()) continue;
        while (h.size() >= lo && cross_p(h[h.size() - 2], h[h.size() - 1], v[i]) <= 0.0) h.pop_back();
        h.push_back(v[i]);
    }
    if (h.size() > 1) h.pop_back();
    return h;
}

inline double min_bbox_angle(const std::vector<P>& pts) {
    auto h = convex_hull(pts);
    if (h.size() < 2) return 0.0;
    double best_area = 1e300;
    double best_deg = 0.0;
    size_t m = h.size();
    for (size_t i = 0; i < m; ++i) {
        const P& a = h[i];
        const P& b = h[(i + 1 == m) ? 0 : i + 1];
        double dx = b.x - a.x, dy = b.y - a.y;
        if (dx * dx + dy * dy < 1e-12) continue;
        double ang = -std::atan2(dy, dx);
        double sn = std::sin(ang), cs = std::cos(ang);
        double x0 = 1e300, x1 = -1e300, y0 = 1e300, y1 = -1e300;
        for (const auto& q : h) {
            double x = cs * q.x - sn * q.y;
            double y = sn * q.x + cs * q.y;
            if (x < x0) x0 = x;
            if (x > x1) x1 = x;
            if (y < y0) y0 = y;
            if (y > y1) y1 = y;
        }
        double area = (x1 - x0) * (y1 - y0);
        if (area < best_area - 1e-9) {
            best_area = area;
            double deg = std::fmod(ang * (180.0 / PI), 90.0);
            if (deg < 0.0) deg += 90.0;
            best_deg = deg;
        }
    }
    return best_deg;
}

inline double pt_seg2(P p, P a, P b) {
    double dx = b.x - a.x, dy = b.y - a.y;
    double l2 = dx * dx + dy * dy;
    double t = (l2 > 0.0) ? ((p.x - a.x) * dx + (p.y - a.y) * dy) / l2 : 0.0;
    if (t < 0.0) t = 0.0;
    else if (t > 1.0) t = 1.0;
    double qx = a.x + t * dx - p.x;
    double qy = a.y + t * dy - p.y;
    return qx * qx + qy * qy;
}

inline double seg_dist2(P a, P b, P c, P d) {
    double d1 = cross_p(c, d, a);
    double d2 = cross_p(c, d, b);
    double d3 = cross_p(a, b, c);
    double d4 = cross_p(a, b, d);
    if (((d1 > 0.0 && d2 < 0.0) || (d1 < 0.0 && d2 > 0.0)) &&
        ((d3 > 0.0 && d4 < 0.0) || (d3 < 0.0 && d4 > 0.0))) {
        return 0.0;
    }
    double m1 = pt_seg2(a, c, d);
    double m2 = pt_seg2(b, c, d);
    double m3 = pt_seg2(c, a, b);
    double m4 = pt_seg2(d, a, b);
    return std::min(std::min(m1, m2), std::min(m3, m4));
}

inline bool point_in_poly(P p, const std::vector<P>& pts, double ox, double oy) {
    double px = p.x - ox, py = p.y - oy;
    size_t n = pts.size();
    bool inside = false;
    size_t j = n - 1;
    for (size_t i = 0; i < n; ++i) {
        const P& a = pts[i];
        const P& b = pts[j];
        if ((a.y > py) != (b.y > py)) {
            double xi = a.x + (py - a.y) * (b.x - a.x) / (b.y - a.y);
            if (px < xi) inside = !inside;
        }
        j = i;
    }
    return inside;
}

inline std::vector<Pole> compute_poles(const std::vector<P>& pts, size_t max_poles = 12) {
    BB bb = BB::of_pts(pts);
    double area = std::max(poly_area(pts), 1e-9);
    double step = std::max(std::sqrt(area / 1500.0), 0.05);
    std::vector<Pole> cand;
    size_t n = pts.size();
    for (double y = bb.y0 + 0.5 * step; y < bb.y1; y += step) {
        for (double x = bb.x0 + 0.5 * step; x < bb.x1; x += step) {
            P p{x, y};
            if (point_in_poly(p, pts, 0.0, 0.0)) {
                double d2 = 1e300;
                for (size_t i = 0; i < n; ++i) {
                    double v = pt_seg2(p, pts[i], pts[(i + 1 == n) ? 0 : i + 1]);
                    if (v < d2) d2 = v;
                }
                cand.push_back({p, std::sqrt(d2)});
            }
        }
    }
    std::vector<Pole> out;
    double covered = 0.0;
    while (out.size() < max_poles) {
        double best_r = 0.0;
        P best_p{0.0, 0.0};
        for (const auto& cp : cand) {
            double r = cp.r;
            for (const auto& op : out) {
                double d = std::hypot(cp.c.x - op.c.x, cp.c.y - op.c.y) - op.r;
                if (d < r) r = d;
                if (r <= best_r) break;
            }
            if (r > best_r) {
                best_r = r;
                best_p = cp.c;
            }
        }
        if (best_r <= 0.0) break;
        if (!out.empty() && best_r < 0.15 * out[0].r) break;
        out.push_back({best_p, best_r});
        covered += PI * best_r * best_r;
        if (covered > 0.9 * area) break;
    }
    if (out.empty()) {
        P c{0.0, 0.0};
        for (const auto& p : pts) { c.x += p.x; c.y += p.y; }
        c.x /= (double)n;
        c.y /= (double)n;
        out.push_back({c, 0.01});
    }
    return out;
}

struct Scratch {
    std::vector<uint32_t> ea, eb;
};

inline bool poly_circ_separated(const Form& poly, double ax, double ay,
                                P c, double r, double g, const BB& cbb,
                                uint64_t& work) {
    double rx0 = cbb.x0 - g - ax, rx1 = cbb.x1 + g - ax;
    double ry0 = cbb.y0 - g - ay, ry1 = cbb.y1 + g - ay;
    double s2 = (r + g) * (r + g);
    for (const auto& e : poly.edges) {
        if (e.x0 > rx1 || e.x1 < rx0 || e.y0 > ry1 || e.y1 < ry0) continue;
        work += 1;
        P p1{e.a.x + ax, e.a.y + ay};
        P p2{e.b.x + ax, e.b.y + ay};
        if (pt_seg2(c, p1, p2) < s2) return false;
    }
    if (point_in_poly(c, poly.pts, ax, ay)) return false;
    double dx = poly.pts[0].x + ax - c.x;
    double dy = poly.pts[0].y + ay - c.y;
    return dx * dx + dy * dy >= r * r;
}

// Exact separation check: returns true iff dist(a@(ax,ay), b@(bx,by)) >= g.
inline bool separated(const Form& a, double ax, double ay,
                      const Form& b, double bx, double by,
                      double g, Scratch& sc, uint64_t& work) {
    BB abb = a.bb_at(ax, ay);
    BB bbb = b.bb_at(bx, by);
    if (!abb.near(bbb, g)) return true;
    work += 1;
    if (a.is_circle && b.is_circle) {
        double dx = a.center.x + ax - (b.center.x + bx);
        double dy = a.center.y + ay - (b.center.y + by);
        double s = a.radius + b.radius + g;
        return dx * dx + dy * dy >= s * s;
    }
    if (!a.is_circle && b.is_circle) {
        return poly_circ_separated(a, ax, ay, {b.center.x + bx, b.center.y + by}, b.radius, g, bbb, work);
    }
    if (a.is_circle && !b.is_circle) {
        return poly_circ_separated(b, bx, by, {a.center.x + ax, a.center.y + ay}, a.radius, g, abb, work);
    }
    // Polygon vs Polygon
    sc.ea.clear();
    sc.eb.clear();
    double rax0 = bbb.x0 - g - ax, rax1 = bbb.x1 + g - ax;
    double ray0 = bbb.y0 - g - ay, ray1 = bbb.y1 + g - ay;
    for (uint32_t i = 0; i < (uint32_t)a.edges.size(); ++i) {
        const auto& e = a.edges[i];
        if (e.x0 <= rax1 && e.x1 >= rax0 && e.y0 <= ray1 && e.y1 >= ray0) sc.ea.push_back(i);
    }
    double rbx0 = abb.x0 - g - bx, rbx1 = abb.x1 + g - bx;
    double rby0 = abb.y0 - g - by, rby1 = abb.y1 + g - by;
    for (uint32_t j = 0; j < (uint32_t)b.edges.size(); ++j) {
        const auto& e = b.edges[j];
        if (e.x0 <= rbx1 && e.x1 >= rbx0 && e.y0 <= rby1 && e.y1 >= rby0) sc.eb.push_back(j);
    }
    work += (a.edges.size() + b.edges.size()) / 8;
    double g2 = g * g;
    double dx_ab = ax - bx, dy_ab = ay - by;
    for (uint32_t i : sc.ea) {
        const auto& ea = a.edges[i];
        double ex0 = ea.x0 + dx_ab - g, ex1 = ea.x1 + dx_ab + g;
        double ey0 = ea.y0 + dy_ab - g, ey1 = ea.y1 + dy_ab + g;
        P p1{ea.a.x + dx_ab, ea.a.y + dy_ab};
        P p2{ea.b.x + dx_ab, ea.b.y + dy_ab};
        for (uint32_t j : sc.eb) {
            const auto& eb = b.edges[j];
            if (eb.x1 < ex0 || eb.x0 > ex1 || eb.y1 < ey0 || eb.y0 > ey1) continue;
            work += 1;
            if (seg_dist2(p1, p2, eb.a, eb.b) < g2) return false;
        }
    }
    if (abb.near(bbb, 0.0)) {
        P a0{a.pts[0].x + ax, a.pts[0].y + ay};
        if (point_in_poly(a0, b.pts, bx, by)) return false;
        P b0{b.pts[0].x + bx, b.pts[0].y + by};
        if (point_in_poly(b0, a.pts, ax, ay)) return false;
    }
    return true;
}
