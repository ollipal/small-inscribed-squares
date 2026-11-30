#!/usr/bin/env python3
"""The hub family H(m) for every integer m in a range, one polygon at a time.

verify_all_m.py proves the theorem for every real m beyond a threshold. This script
covers the integers below it. For each m it checks, exactly:
  * the polygon is simple and contains the disc of radius 2m about (3m, -4m)   (verify.py);
  * it has exactly seven inscribed squares, no sliding family, and the largest is the
    one on sides 0, 6, 11, 11, whose corners do not depend on m   (quasicircles/exact).

Usage: python3 check_range.py [FROM=135] [TO=12711] [JOBS=8]
Needs the Rust program: cd quasicircles && cargo build --release
"""
import os, re, subprocess, sys
from concurrent.futures import ThreadPoolExecutor
from fractions import Fraction as F
import verify

HERE = os.path.dirname(os.path.abspath(__file__))
EXACT = os.path.join(HERE, "quasicircles", "target", "release", "exact")
SPEC = os.path.join(HERE, "data", "hub16.txt")
LARGEST = "side^2 3988088116/2405601  side 40.716512751  edges [0, 6, 11, 11]"


def check(m):
    V = verify.family(m, SPEC)
    centre = (F(3 * m), F(-4 * m))
    if not (verify.is_simple(V) and verify.is_inside(V, centre) and verify.inner_radius_squared(V, centre) >= (2 * m) ** 2):
        return m, "not simple, or the disc does not fit"
    text = ";".join(f"{x},{y}" for x, y in V)
    out = subprocess.run([EXACT, text, "--squares-only"], capture_output=True, text=True).stdout
    head = re.search(r"inscribed squares (\d+)   edge quadruples leaving a family of squares (\d+)", out)
    if not head or head.groups() != ("7", "0"):
        return m, "squares: " + (" ".join(head.groups()) if head else out[:60])
    first = [line.strip() for line in out.splitlines() if line.strip().startswith("side^2 ")][0]
    return m, None if first.startswith(LARGEST) else "largest square: " + first[:60]


if __name__ == "__main__":
    lo, hi, jobs = (int(a) for a in (sys.argv[1:] + ["135", "12711", "8"][len(sys.argv) - 1:]))
    with ThreadPoolExecutor(jobs) as pool:
        bad = [(m, why) for m, why in pool.map(check, range(lo, hi + 1)) if why]
    for m, why in bad[:20]:
        print(f"  m = {m}: {why}")
    print(f"m = {lo} .. {hi}: {hi - lo + 1 - len(bad)} of {hi - lo + 1} polygons as claimed")
    print("ALL CHECKS PASSED" if not bad else f"{len(bad)} FAILED")
    sys.exit(1 if bad else 0)
