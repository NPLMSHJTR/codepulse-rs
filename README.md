# codepulse-rs

> **Ultra-fast, zero-dependency, single-binary Rust polyglot codebase analyzer for 46 languages — state-machine LOC counter, McCabe Cyclomatic Complexity hotspots, TODO/FIXME tech-debt radar, Markdown/JSON/SVG badges, CI complexity gates, and a 100% offline WebAssembly folder auditor.**

[![CI](https://github.com/NPLMSHJTR/codepulse-rs/actions/workflows/ci.yml/badge.svg)](https://github.com/NPLMSHJTR/codepulse-rs/actions/workflows/ci.yml)
[![Release](https://img.shields.io/github/v/release/NPLMSHJTR/codepulse-rs)](https://github.com/NPLMSHJTR/codepulse-rs/releases)
[![WASM Size](https://img.shields.io/badge/WASM-102%20KB-38bdf8.svg)](https://nplmshjtr.github.io/codepulse-rs/)
[![Zero Dependencies](https://img.shields.io/badge/Cargo%20Deps-0%20Crates-10b981.svg)](Cargo.toml)
[![License: MIT](https://img.shields.io/badge/License-MIT-blue.svg)](LICENSE)

**Audit Any Local Project Folder 100% Offline in Browser (Zero Upload, Rust WASM):** https://nplmshjtr.github.io/codepulse-rs/

<p align="center">
  <img src="docs/assets/preview.png" alt="codepulse-rs 100% Offline Rust WebAssembly Polyglot Auditor" width="900" />
</p>

<p align="center">
  <img src="docs/assets/cli-demo.svg" alt="codepulse-rs native CLI terminal output (0.51 ms)" width="840" />
</p>

---

## Why `codepulse-rs`?

- **46 Languages Out of the Box**: Rust, Python, TypeScript, JavaScript, TSX/JSX, Go, C, C++, C#, Java, Kotlin, Swift, Dart, Scala, Zig, Ruby, PHP, Shell, PowerShell, Lua, SQL, Haskell, OCaml, Elixir, Julia, Nim, R, Solidity, Terraform, Dockerfile, Makefile, Protobuf, GraphQL, Vue, Svelte, HTML, CSS/SCSS, JSON, YAML, TOML, Markdown, Assembly.
- **Real Lexical State Machine**: Properly handles string escapes, nested block comments (`/* /* */ */` in Rust/Swift/Kotlin/Scala), Python triple-quoted docstrings, and Lua `--[[ ]]` — never miscounting keywords or comment tokens inside strings.
- **Actionable Engineering Signals**:
  - **McCabe Cyclomatic Complexity (`CC`)** per file & hotspot ranking with Maintainability Health Grades (`A`–`F`).
  - **Tech-Debt Radar**: Extracts `TODO`, `FIXME`, `HACK`, `BUG`, `XXX` directly from comments with exact `file:line`.
  - **CI Quality Gates**: Fail pull requests automatically when any file exceeds `--max-complexity <N>`.
  - **1-Click Reporting**: Terminal Table, GitHub-Flavored Markdown (`--format markdown`), JSON (`--format json`), and standalone **shields.io-style SVG badges** (`--badge pulse.svg`).
- **Tiny Single Binary (~305 KB, 0 Crates)**: Multi-threaded via `std::thread::scope` across all CPU cores — self-audits 14 files across 7 languages in **0.51 ms**.

## Quick Start

Download prebuilt binaries from [Releases](https://github.com/NPLMSHJTR/codepulse-rs/releases) (Windows `.exe`, Linux, macOS Apple Silicon):

```bash
# Audit current repository across all CPU cores
codepulse .

# Include full TODO/FIXME/HACK tech-debt listing
codepulse . --debt

# Enforce a complexity gate in CI (exit 1 if any file CC > 45)
codepulse . --max-complexity 45

# Export a Markdown PR summary or SVG README badge
codepulse . --format markdown --output AUDIT.md
codepulse . --badge codepulse.svg
```

## License

MIT — see [LICENSE](LICENSE).
