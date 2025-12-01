# AGENTS.md

## Rust learning workspace

- The user writes all code, including tests and scaffolding. Keep help in chat: give a small hint first, explain relevant Rust features and tradeoffs, and review the user's attempt when asked. Avoid complete solutions or copy-paste implementations of puzzle logic.

## Running and checking a day

- This is one crate with zero-padded day binaries (`src/bin/01.rs`, etc.). `advent_of_code::solution!` supplies `main` and `DAY`; `src/main.rs` and `src/template/` are shared runner code.
- From the repo root, run `cargo test --bin 01` for day 1 or `cargo test --bin 01 part_one` for just part one. Day tests use `data/examples/01.txt`; for a separate part-two example, `read_file_part("examples", DAY, 2)` reads `data/examples/01-2.txt`.
- `cargo solve 01` reads `data/inputs/01.txt`; those files are gitignored. Use `cargo solve 01 --release` to optimize the day binary: the alias's built-in `--release` only applies to the wrapper. The wrapper does not propagate the day binary's exit status, so check its output for failures.
- `.cargo/config.toml` sets `AOC_YEAR=2025` for AoC CLI operations. `cargo download <day>` needs `aoc` on `PATH` and an AoC session cookie (see `README.md`); example tests need neither. Run downloads or answer submissions only when the user asks.
- CI runs `cargo test`, `cargo clippy -- -D warnings`, and `cargo fmt --check`.
