# Template prepared before the contest (with generative AI), published at:
#   https://github.com/naniwazu/ahc-template/blob/main/py/main.py
# Kept in the submission per the short-term AHC generative AI rules:
#   https://info.atcoder.jp/entry/short-ahc-llm-rules-ja

import sys
from math import log
from random import Random
from time import perf_counter

START = perf_counter()
TIME_LIMIT = 1.8


def elapsed():
    return perf_counter() - START


def anneal(rng, time_limit, temp_start, temp_end, step, check_interval=64):
    """Simulated annealing driver (maximization). Returns the iteration count.

    step(threshold) proposes one move, computes delta = new_score - old_score,
    and applies it iff delta >= threshold. For minimization, use
    delta = old_score - new_score.
    Lower check_interval to 1 when a single step is slow, or the time limit
    will be overshot.
    """
    begin = elapsed()
    iters = 0
    while True:
        now = elapsed()
        if now >= time_limit:
            return iters
        progress = (now - begin) / (time_limit - begin)
        temp = temp_start * (temp_end / temp_start) ** progress
        for _ in range(check_interval):
            # Same as accepting with probability exp(delta / temp); 1 - u avoids log(0).
            step(temp * log(1.0 - rng.random()))
        iters += check_interval


def main():
    input = sys.stdin.readline  # For interactive problems, print with flush=True.
    rng = Random(20260829)  # noqa: F841

    n = int(input())  # noqa: F841

    print()
    print(f"elapsed = {elapsed():.3f}", file=sys.stderr)


if __name__ == "__main__":
    main()
