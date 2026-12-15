#!/usr/bin/env python3
"""check_env.py - kiem tra moi truong da san sang: Python + thu vien, Rust + solver build duoc, checker, dataset, manifest.

    python tools/check_env.py            # kiem tra
    python tools/check_env.py --build    # build solver Rust (release) neu chua co

Thoat 0 neu moi thu OK, 1 neu co loi.
"""
import glob
import importlib
import json
import os
import shutil
import subprocess
import sys

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
ok = True


def report(name, good, detail=""):
    global ok
    ok = ok and good
    print("[%s] %-28s %s" % ("OK " if good else "LOI", name, detail))


def cargo_env():
    env = dict(os.environ)
    cb = os.path.join(os.path.expanduser("~"), ".cargo", "bin")
    env["PATH"] = cb + os.pathsep + env.get("PATH", "")
    return env


def main():
    report("Python >= 3.11", sys.version_info >= (3, 11), sys.version.split()[0])
    for mod in ("numpy", "shapely", "matplotlib"):
        try:
            m = importlib.import_module(mod)
            report("thu vien " + mod, True, getattr(m, "__version__", ""))
        except ImportError:
            report("thu vien " + mod, False, "pip install -r requirements.txt")
    env = cargo_env()
    for tool in ("rustc", "cargo"):
        exe_path = shutil.which(tool, path=env["PATH"])
        if not exe_path:
            report(tool, False, "chua cai: xem docs/PROTOCOL.md muc Moi truong")
            continue
        v = subprocess.run([exe_path, "--version"], capture_output=True, text=True, env=env).stdout.strip()
        report(tool, bool(v), v)
    exe_name = "tile_solver.exe" if os.name == "nt" else "tile_solver"
    exe = os.path.join(ROOT, "solver", "target", "release", exe_name)
    if not os.path.exists(exe) and "--build" in sys.argv:
        subprocess.run([shutil.which("cargo", path=env["PATH"]) or "cargo", "build", "--release"], cwd=os.path.join(ROOT, "solver"), env=env)
    report("solver Rust da build", os.path.exists(exe), os.path.relpath(exe, ROOT))
    for sub, want in (("official/train", 1000), ("extra", 45), ("tile_cases", 20)):
        n = len(glob.glob(os.path.join(ROOT, "dataset", sub, "*.json")))
        report("dataset/" + sub, n == want, "%d file (can %d)" % (n, want))
    for tier in ("smoke", "dev", "val", "hard", "holdout"):
        p = os.path.join(ROOT, "bench", "manifests", tier + ".json")
        if os.path.exists(p):
            report("manifest " + tier, True, "%d test" % len(json.load(open(p, encoding="utf-8"))["tests"]))
        else:
            report("manifest " + tier, False, "chay: python tools/make_manifests.py")
    report("checker", os.path.exists(os.path.join(ROOT, "checker", "checker.py")))
    report("git", shutil.which("git") is not None)
    print("\n" + ("MOI TRUONG SAN SANG" if ok else "CO LOI: sua cac dong [LOI] o tren"))
    sys.exit(0 if ok else 1)


if __name__ == "__main__":
    main()
