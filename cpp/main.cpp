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
