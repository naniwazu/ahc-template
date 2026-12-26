# AHC Template

AtCoder Heuristic Contest 用のプロジェクトテンプレート。Nix flake の devShell で
Rust (cargo)、C++ (g++)、PyPy、Python (uv)、[pahcer](https://github.com/terry-u16/pahcer)
を揃える。

## 環境

`direnv allow` すると自動で devShell に入る（`nix-direnv` 前提）。手動なら:

```bash
nix develop
```

devShell に入るもの:

| 用途 | パッケージ |
| --- | --- |
| Rust | rustc, cargo, clippy, rustfmt, rust-analyzer |
| C++ | gcc (g++), gdb, clang-tools (clangd / clang-format / clang-tidy) |
| PyPy | pypy3（ジャッジと同じ PyPy 3.11-v7.3.20） |
| Python | uv, python3, ruff |
| テスト実行 | pahcer 0.4.0 |

pahcer は nixpkgs に無いので `flake.nix` 内で GitHub のリリースから
`rustPlatform.buildRustPackage` でビルドしている。バージョンを上げるときは
`version` を変えて 2 つのハッシュを空文字にし、`nix build .#pahcer` を 2 回実行して
表示されたハッシュを貼り戻す。

## 新しいコンテストで使う

```bash
cp -r ahc-template ahcXXX && cd ahcXXX
rm -rf .git && git init
```

1. `pahcer_config*.toml` の `problem_name` を実際の問題名に変える（結果ファイル名に使われるだけ）。
   `objective` (Max/Min) と `score_regex` も問題に合わせて確認する。
2. コンテストページの `tools` を展開して `tools/` に置く。
3. `cd tools && cargo run --release --bin gen seeds.txt` でテストケースを生成する。
4. `mkdir -p tools/out tools/err`

`tools/in`・`tools/out`・`tools/err` は git 管理外（入力は `seeds.txt` から再生成できる）。

## テスト実行

```bash
pahcer run                                        # Rust 解 (src/main.rs)
pahcer run --setting-file pahcer_config_cpp.toml  # C++ 解 (cpp/main.cpp)
pahcer run --setting-file pahcer_config_pypy.toml # PyPy 解 (py/main.py)
pahcer run -c "焼きなまし 2s"                      # コメント付き
pahcer list                                       # 過去の結果一覧
```

seed の範囲・スレッド数は `pahcer_config.toml` の `[test]` で調整する。
インタラクティブ問題の場合は `pahcer_config.toml` 末尾のコメントを参照。

## 短期 AHC の生成AI利用ルールへの対応

短期 AHC（AHC070 以降）は開催中の生成AI利用が原則禁止だが、コンテスト前に AI で作ったコードは
「あらかじめ公開し、提出コードの該当部分に URL を明記」すれば使える
（[短期 AtCoder Heuristic Contest 生成AI利用ルール - 20260818版](https://info.atcoder.jp/entry/short-ahc-llm-rules-ja)）。

このテンプレートはその前提で作ってある:

- このリポジトリは **public** にしておく（非公開にするとルールを満たせない）
- `src/main.rs` / `cpp/main.cpp` / `py/main.py` / `snippets/beam/*.rs` の先頭に公開 URL のコメントがある。
  **提出コードから消さない**（コードを削っても URL コメントは残す）
- テンプレートを変更したら、コンテスト開始前に push しておく。公開 URL は `blob/main/...` なので
  push 済みの内容がそのまま「事前に公開したコード」になる
- コンテスト中はこのリポジトリを含め、AI にコードを書かせない・見せない

## VSCode

`.vscode/extensions.json` に推奨拡張を書いてある。開いたときに出る通知から入れる:

- `mkhl.direnv` — devShell の PATH を VSCode に反映する（これがないと下の 3 つが Nix のツールを見つけられない）
- `rust-lang.rust-analyzer` — 保存時 `cargo fmt`、診断は clippy
- `charliermarsh.ruff` — 保存時 ruff format + import 整理
- `llvm-vs-code-extensions.vscode-clangd` — 保存時 clang-format、`.clang-tidy` の bugprone/performance 系チェック。
  コンパイルフラグは `compile_flags.txt`

ビルドタスク (Ctrl+Shift+B) は `cargo build --release` がデフォルト、`g++ cpp/main.cpp` も選べる。
テストタスクは `pahcer run`。

## スニペット

`snippets/` には単ファイル提出向けに `src/main.rs` へ貼り付けて使うコード片を置いている。

- `snippets/beam/`: rhoo 氏の高速ビームサーチライブラリ（normal / incremental / tree の 3 種 + multi 版）。
  出典と使い方は `snippets/beam/README.md` を参照。

## Python (uv)

スコア集計や可視化のスクリプトを書く場合:

```bash
uv init --bare       # pyproject.toml を作る
uv add matplotlib pandas
uv run python analyze.py
```
