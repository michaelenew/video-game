#!/usr/bin/env python3
"""calibrate: how fast is this machine, in one number, so that a time in docs/context/operations/check-times.md can be read
against the machine it was measured on (2027-01-02: the same gate took 1,185 s on one four-core container and 2,605 s on
another). Prints `calibration N.N s`: a fixed single-thread integer loop, about two seconds on the reference machine, and the
same loop on every core at once (`all cores N.N s`), which is slower when the host keeps cores back."""
import multiprocessing as mp, os, time

def work(_):
    t = time.perf_counter()
    x = 0
    for i in range(12_000_000):
        x = (x * 31 + i) & 0xFFFFFFFF
    return time.perf_counter() - t

if __name__ == "__main__":
    one = work(0)
    with mp.Pool(os.cpu_count() or 1) as p:
        many = max(p.map(work, range(os.cpu_count() or 1)))
    print(f"calibration {one:.2f} s; all {os.cpu_count()} cores at once {many:.2f} s")
