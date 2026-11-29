{
  description = "AHC (AtCoder Heuristic Contest) project template";

  inputs = {
    nixpkgs.url = "github:nixos/nixpkgs/nixpkgs-unstable";
  };

  outputs = { self, nixpkgs }:
    let
      system = "x86_64-linux";
      pkgs = import nixpkgs { inherit system; };

      # pahcer is not packaged in nixpkgs, so it is built from its GitHub release.
      # To bump: change version, blank out the two hashes, then `nix build .#pahcer`
      # twice and paste back the hashes it reports.
      pahcer = pkgs.rustPlatform.buildRustPackage rec {
        pname = "pahcer";
        version = "0.4.0";

        src = pkgs.fetchFromGitHub {
          owner = "terry-u16";
          repo = "pahcer";
          tag = "v${version}";
          hash = "sha256-y+BPwiqCSRavk7QtatDGzEtyDbfvx8fZ97ABtLWoyv0=";
        };

        cargoHash = "sha256-cuGm0LbxXfnyGUCWREVwg6PznaIIXgKaH0uxKYjp3XI=";

        meta = {
          description = "Local test runner for AtCoder Heuristic Contests";
          homepage = "https://github.com/terry-u16/pahcer";
          license = with pkgs.lib.licenses; [ mit asl20 ];
          mainProgram = "pahcer";
        };
      };
    in
    {
      packages.${system} = {
        inherit pahcer;
        default = pahcer;
      };

      devShells.${system}.default = pkgs.mkShell {
        packages = with pkgs; [
          # Rust: solution and the contest tools/ crate
          rustc
          cargo
          clippy
          rustfmt
          rust-analyzer

          # C++: alternative solution language
          gcc
          gdb
          clang-tools # clangd, clang-format, clang-tidy for the editor

          # Python: visualization and analysis scripts
          uv
          python3
          ruff

          # PyPy: alternative solution language (AtCoder judge: PyPy 3.11-v7.3.20)
          pypy3

          # Local test runner
          pahcer
        ];

        env = {
          RUST_BACKTRACE = "1";
          # Prefer the python3 from this shell over uv-downloaded interpreters.
          UV_PYTHON_PREFERENCE = "system";
        };

        shellHook = ''
          echo "AHC dev shell: $(cargo --version), g++ $(g++ -dumpversion), $(uv --version), pahcer $(pahcer --version | cut -d' ' -f2)"
        '';
      };
    };
}
