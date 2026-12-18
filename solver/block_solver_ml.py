#!/usr/bin/env python3
"""block_solver có model chọn cấu hình.

    python3 solver/block_solver_ml.py INPUT.json OUTPUT.json [--effort F] [--seed N] [--deadline-s S]

Model xem hình học của bài, chọn 2 cấu hình chạy thử 12 s; sau đó block_solver mặc định chạy 90 s như khi
không có model; giữ n cao nhất. Phần model hỏng thì vẫn còn lượt mặc định. Chỉ cần thư viện chuẩn của Python.
Cần biên dịch trước: make -C solver. Cách train và số đo: experiments/P004/BAO_CAO.md.

  --effort F      nhân mọi thời gian chạy với F (0.1 để thử nhanh)
  --deadline-s S  tổng thời gian chạy solver, cả lượt thử lẫn lượt mặc định (mặc định 102; lớn hơn thì vẫn là 102)
"""
import time
T0 = time.time()
import argparse, json, math, os, re, shutil, subprocess, sys, tempfile

DAY = os.path.dirname(os.path.abspath(__file__))
SOLVER = os.path.join(DAY, "block_solver")
CHECKER = next((p for p in (os.path.join(DAY, "..", "checker", "checker.py"), os.path.join(DAY, "checker.py")) if os.path.exists(p)), "")
HAN_CUNG = 114.0        # giây kể từ lúc bắt đầu: quá mốc này thì dừng solver, nộp kết quả đang có


# ---------------------------------------------------------------- đặc trưng: chỉ từ hình học
def dien_tich(v):
    return abs(sum(a[0] * b[1] - b[0] * a[1] for a, b in zip(v, v[1:] + v[:1]))) / 2


def bao_loi(v):
    p = sorted(set(map(tuple, v)))
    def nua(ds):
        h = []
        for q in ds:
            while len(h) > 1 and (h[-1][0] - h[-2][0]) * (q[1] - h[-2][1]) - (h[-1][1] - h[-2][1]) * (q[0] - h[-2][0]) <= 0:
                h.pop()
            h.append(q)
        return h[:-1]
    return nua(p) + nua(p[::-1])


def hop_nho_nhat(h):
    """(cạnh ngắn, cạnh dài) của hình chữ nhật bao có diện tích nhỏ nhất."""
    tot = None
    for a, b in zip(h, h[1:] + h[:1]):
        d = math.hypot(b[0] - a[0], b[1] - a[1])
        if d < 1e-9:
            continue
        c, s = (b[0] - a[0]) / d, (b[1] - a[1]) / d
        x = [c * q[0] + s * q[1] for q in h]
        y = [c * q[1] - s * q[0] for q in h]
        w, k = max(x) - min(x), max(y) - min(y)
        if tot is None or w * k < tot[0] * tot[1]:
            tot = (min(w, k), max(w, k))
    return tot


def dac_trung(bai):
    L, W, m = bai["L"], bai["W"], []
    for p in bai["pieces"]:
        if "radius" in p:
            r = p["radius"]
            m.append(dict(q=p["quantity"], a=math.pi * r * r, lom=0.0, ngan=2 * r, dai=2 * r, dinh=0, tron=1))
        else:
            v = [tuple(x) for x in p["vertices"]]
            h = bao_loi(v)
            a, (ngan, dai) = dien_tich(v), hop_nho_nhat(h)
            m.append(dict(q=p["quantity"], a=a, lom=1 - a / dien_tich(h), ngan=ngan, dai=dai, dinh=len(v), tron=0))
    so = sum(x["q"] for x in m)
    bo = sum(x["q"] * x["a"] for x in m)
    tb = lambda f: sum(x["q"] * x["a"] * f(x) for x in m) / bo       # trung bình theo diện tích
    lon = max(m, key=lambda x: x["a"])
    buoc = bo / W                                                    # bề dài vải tối thiểu cho một bộ
    return {
        "so_manh": so, "so_loai": len(m),
        "bo_tren_tam": bo / (L * W),
        "lom_tb": tb(lambda x: x["lom"]), "lom_max": max(x["lom"] for x in m), "lom_manh_lon": lon["lom"],
        "dai_rong_tb": tb(lambda x: x["dai"] / x["ngan"]), "dai_rong_manh_lon": lon["dai"] / lon["ngan"],
        "lap_day_hop_tb": tb(lambda x: x["a"] / (x["ngan"] * x["dai"])),
        "manh_lon_tren_bo": lon["a"] / bo, "dt_loai_lon_tren_bo": lon["a"] * lon["q"] / bo,
        "dai_manh_lon_tren_kho": lon["dai"] / W, "ngan_manh_lon_tren_kho": lon["ngan"] / W,
        "ngan_max_tren_buoc": max(x["ngan"] for x in m) / buoc,
        "ti_le_manh_nho": sum(x["q"] for x in m if x["a"] < 0.1 * lon["a"]) / so,
        "dt_so_luong_chan": sum(x["q"] * x["a"] for x in m if x["q"] % 2 == 0) / bo,
        "ti_le_hinh_tron": sum(x["q"] for x in m if x["tron"]) / so,
        "so_dinh_tb": sum(x["q"] * x["dinh"] for x in m) / so, "so_dinh_max": max(x["dinh"] for x in m),
    }


# ---------------------------------------------------------------- model: cây LightGBM đọc từ JSON
def mo_ta_cau_hinh(c):
    """Cấu hình -> số cho model. goc: 0 = hai góc, 1 = tám góc, 2 = góc mịn."""
    return {"c_goc": 2 if c["rot"] else (0 if c.get("ang") == 2 else 1), "c_cap": c["pair"], "c_so_le": c["brick"], "c_so_bo": c["mmax"]}


def du_doan(cay, x):
    s = 0.0
    for nut in cay:
        while "leaf_value" not in nut:
            nut = nut["left_child"] if x[nut["split_feature"]] <= nut["threshold"] else nut["right_child"]
        s += nut["leaf_value"]
    return s


def xep_hang(model, bai):
    f = dac_trung(bai)
    diem = {}
    for ten, c in model["cau_hinh"].items():
        d = {**f, **mo_ta_cau_hinh(c)}
        diem[ten] = du_doan(model["cay"], [d[k] for k in model["cot"]])
    return sorted(diem, key=lambda t: -diem[t])


# ---------------------------------------------------------------- chạy solver và checker
def lenh_solver(inp, out, giay, seed, cong_tac, luong=None):
    c = [SOLVER, inp, out, "--deadline-s", "%g" % giay, "--seed", str(seed)]
    if luong:
        c += ["--threads", str(luong)]
    for k, v in cong_tac.items():
        c += ["--set", "%s=%g" % (k, v)]
    return c


def chay_nhieu(viec, giay_toi_da):
    """Chạy song song các lệnh; trả về n của từng lệnh (0 nếu lỗi). Quá giờ thì dừng và đếm số bộ đã ghi."""
    t, ps = time.time(), []
    for lenh in viec:
        log = tempfile.TemporaryFile("w+")
        ps.append((subprocess.Popen(lenh, stdout=subprocess.DEVNULL, stderr=log), log, lenh[2]))
    kq = []
    for p, log, out in ps:
        try:
            p.wait(max(0.1, giay_toi_da - (time.time() - t)))
        except subprocess.TimeoutExpired:
            p.kill()
            p.wait()
        log.seek(0)
        x = re.search(r"^n=(\d+)", log.read(), re.M)
        log.close()
        if x:
            kq.append(int(x[1]))
        else:
            try:
                with open(out) as f:
                    kq.append(len({q["set_id"] for q in json.load(f)["placements"]}))
            except Exception:
                kq.append(0)
    return kq


def hop_le(inp, out, giay_toi_da=60):
    """Checker --strict. True / False, hoặc None nếu không có checker hoặc checker không kịp chạy."""
    if not CHECKER:
        return None
    try:
        return subprocess.run([sys.executable, CHECKER, inp, out, "--strict"],
                              stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL, timeout=max(0.1, giay_toi_da)).returncode == 0
    except subprocess.TimeoutExpired:
        return None


def luot_ngan(inp, thu_muc, cac_cau_hinh, chung, giay, seed0=1):
    """Chạy các cấu hình song song, 1 luồng mỗi lượt; dư luồng CPU thì lặp lại với seed khác. Trả về (n, file)."""
    so = max(len(cac_cau_hinh), min(4, os.cpu_count() or 1))
    viec = []
    for i in range(so):
        c = {**cac_cau_hinh[i % len(cac_cau_hinh)], **chung}
        viec.append(lenh_solver(inp, os.path.join(thu_muc, "ngan%d.json" % i), giay, seed0 + i // len(cac_cau_hinh), c, 1))
    n = chay_nhieu(viec, giay + 5)
    i = max(range(so), key=lambda j: n[j])
    return n[i], viec[i][2]


def nop(nguon, dich):
    shutil.copyfile(nguon, dich + ".tam")
    os.replace(dich + ".tam", dich)


def giai(inp, out, model_path, tk, effort=1.0, seed=1, han=1e9):
    with open(out, "w") as f:
        f.write('{"placements":[]}\n')
    with tempfile.TemporaryDirectory() as tam:
        n_model, f_model = 0, None
        M = {"t_ngan": 12, "t_mac_dinh": 90}        # dùng khi không đọc được model
        try:
            with open(model_path, encoding="utf-8") as f:
                M = json.load(f)
        except Exception as e:
            tk["loi_model"] = repr(e)
        t_ngan = M["t_ngan"] * effort
        t_mac_dinh = max(1.0, min(M["t_mac_dinh"] * effort, han * effort - t_ngan))
        try:                                        # phần có model: hỏng thì bỏ qua
            if "loi_model" in tk:
                raise RuntimeError(tk["loi_model"])
            with open(inp, encoding="utf-8") as f:
                bai = json.load(f)
            chon = xep_hang(M, bai)[:M["top_k"]]
            tk["chon"] = chon
            n_model, f_model = luot_ngan(inp, tam, [M["cau_hinh"][c] for c in chon], M["chung"], t_ngan, seed)
            if n_model:
                nop(f_model, out)
        except Exception as e:
            tk["loi_model"] = repr(e)
            print("Bo qua model:", repr(e), file=sys.stderr)
        tk["n_model"], tk["giay_model"] = n_model, time.time() - T0

        f_md = os.path.join(tam, "mac_dinh.json")   # phần mặc định: y hệt khi không có model
        t = time.time()
        n_md = chay_nhieu([lenh_solver(inp, f_md, t_mac_dinh, seed, {})], HAN_CUNG - (t - T0))[0]
        tk["n_mac_dinh"], tk["giay_mac_dinh"] = n_md, time.time() - t

        # n cao trước, hoà thì ưu tiên bản mặc định; chỉ nộp bản đầu tiên mà checker không báo sai
        ung_vien = sorted([(n_md, 1, f_md), (n_model, 0, f_model)], key=lambda z: z[:2], reverse=True)
        tk["n"], tk["hop_le"] = 0, False
        for n, la_md, f in ung_vien:
            if not n:
                continue
            ok = hop_le(inp, f, HAN_CUNG + 3 - (time.time() - T0))
            if ok is not False:
                nop(f, out)
                tk.update(n=n, hop_le=ok, nguon="mac_dinh" if la_md else "model")
                break
        else:
            with open(out, "w") as f:
                f.write('{"placements":[]}\n')
    tk["giay"] = time.time() - T0


if __name__ == "__main__":
    ap = argparse.ArgumentParser()
    ap.add_argument("input")
    ap.add_argument("output")
    ap.add_argument("--model", default=os.path.join(DAY, "model.json"))
    ap.add_argument("--thong_ke", help="ghi số liệu của lượt chạy ra file JSON")
    ap.add_argument("--effort", type=float, default=1.0)
    ap.add_argument("--seed", type=int, default=1)
    ap.add_argument("--deadline-s", type=float, default=102.0)
    a = ap.parse_args()
    tk = {}
    if not os.path.exists(SOLVER):
        sys.exit("Chua bien dich solver. Hay chay: make -C solver")
    giai(a.input, a.output, a.model, tk, min(1.0, a.effort), a.seed, a.deadline_s)
    print(json.dumps(tk), file=sys.stderr)
    if a.thong_ke:
        with open(a.thong_ke, "w") as f:
            json.dump(tk, f)
