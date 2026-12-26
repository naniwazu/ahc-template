// Template prepared before the contest (with generative AI), published at:
//   https://github.com/naniwazu/ahc-template/blob/main/cpp/main.cpp
// Kept in the submission per the short-term AHC generative AI rules:
//   https://info.atcoder.jp/entry/short-ahc-llm-rules-ja

#include <bits/stdc++.h>
using namespace std;

[[maybe_unused]] constexpr double TIME_LIMIT = 1.9;

// ============================================================
//                           Utilities
// ============================================================

struct Timer {
    chrono::steady_clock::time_point start = chrono::steady_clock::now();
    double elapsed() const {
        return chrono::duration<double>(chrono::steady_clock::now() - start).count();
    }
};

// xorshift64
struct Rng {
    uint64_t x;
    explicit Rng(uint64_t seed) : x(seed | 1) {}
    uint64_t next_u64() {
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        return x;
    }
    // Uniform in [0, n)
    size_t next_size(size_t n) { return next_u64() % n; }
    // Uniform in [0, 1)
    double next_f64() { return (next_u64() >> 11) * (1.0 / (1ULL << 53)); }
};

// Simulated annealing driver (maximization). step(threshold) proposes one move,
// computes delta = new_score - old_score, and applies it iff delta >= threshold.
// For minimization, pass delta = old_score - new_score.
// The clock is read every CHECK_INTERVAL steps (a power of two): lower it to 1
// when a single step is slow, or the time limit will be overshot.
template <int CHECK_INTERVAL = 64, class Step>
long long anneal(const Timer& timer, Rng& rng, double time_limit, double temp_start,
                 double temp_end, Step step) {
    static_assert(CHECK_INTERVAL > 0 && (CHECK_INTERVAL & (CHECK_INTERVAL - 1)) == 0);
    const double begin = timer.elapsed();
    double temp = temp_start;
    for (long long iter = 0;; iter++) {
        if ((iter & (CHECK_INTERVAL - 1)) == 0) {
            const double now = timer.elapsed();
            if (now >= time_limit) return iter;
            const double progress = (now - begin) / (time_limit - begin);
            temp = temp_start * pow(temp_end / temp_start, progress);
        }
        // Same as accepting with probability exp(delta / temp); 1 - u avoids log(0).
        step(temp * log(1.0 - rng.next_f64()));
    }
}

// ============================================================
//                             Main
// ============================================================

int main() {
    ios::sync_with_stdio(false);
    cin.tie(nullptr);

    Timer timer;
    Rng rng(20260829);

    int n;
    cin >> n;

    cout << "\n";
    cerr << "elapsed = " << timer.elapsed() << "\n";
    return 0;
}
