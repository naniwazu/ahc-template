# ビームサーチライブラリ (rhoo 氏作)

出典: rhoo 氏「爆速ビームサーチライブラリを作る」
- 記事: https://qiita.com/rhoo/items/2f647e32f6ff2c6ee056
- 完成形: https://github.com/rhoo19937/beam-search-library (commit efb4c39)

記事本文より: 「本記事に記載されたコード並びに完成形のコードは自由に使用・改変して頂いて
構いませんが、それに伴ういかなる結果にも筆者は責任を負いません。」

ファイルは上流からコピーし、先頭に出典コメント 3 行を足しただけ。差し替えるときは上流の最新を取り直す。
上流の `partial_sort.rs` / `select_nth.rs`（古い Rust 向けの選択・部分ソート）は現行環境では
std の `select_nth_unstable_by_key` で足りるため入れていない。

## 使い方

各 `*_beam*.rs` は単体で完結したスニペット。`struct Input` は自分で定義し、
必要なファイル 1 つを `src/main.rs` に貼り付けて `todo!()` を埋める
（`State::new/apply/revert`, `Cand::raw_score`, `BeamSearch::append_cands` など）。
`rustc_hash::FxHashSet` を使うので `Cargo.toml` の `rustc-hash` 依存が必要
（テンプレートには追加済み、AtCoder 環境と同じ 1.1.0）。

| ファイル | 特徴 | 向いている問題 |
| --- | --- | --- |
| `normal_beam.rs` | 毎ターン State を clone する普通のビーム | State が小さい / まず動かしたい |
| `incremental_beam.rs` | 親からの 1 手だけ差分更新 | State が大きく、1 手の適用が軽い |
| `tree_beam.rs` | 木上を DFS しながら apply/revert で状態を再現（最速） | 差分更新 + undo が書ける |
| `*_multi.rs` | dp[i] から dp[i+1] 以外へも遷移できる版 | 1 手で複数ターン進む問題 |

補助:
- `nop_hash.rs`: ハッシュ計算しない HashMap/HashSet（キーが既にハッシュ値のとき）

## 共通の制約 (上流 README より)

- 1 つの Node からの遷移先は 255 個以下
- ビーム幅が常に `MAX_WIDTH` を超えない
- 同時に存在するノードが常に `MAX_NODES` を超えない
- `MAX_NODES <= uint::MAX`（`uint` 型エイリアスは `u16` がデフォルト、足りなければ `u32` に）
