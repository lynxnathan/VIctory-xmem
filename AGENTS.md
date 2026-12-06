# Notes for agents working in this tree

Short, operational, and true of this checkout. Where it disagrees with a story about the
project, the code and `.planning/` win.

## Priors before you write

This repository's own history is the cheapest design context available, and it is usually
already there: the rule you are about to invent, the switch you are about to add, and the
attempt that failed last month. Read it before the first line, not after the review says so.

```sh
# has this been tried? (all branches, including PR heads; -S is the code, not the message)
git log --all --oneline --grep='residency'
git log --all -S'frame_cap_ms' --oneline
git log --all --oneline -- path/to/file.rs

# open and closed pull requests as refs (anonymous read works; no token needed)
git fetch origin '+refs/pull/*/head:refs/remotes/origin/pr/*'
git log --all --oneline | grep -i 'perf(gpu)'     # 470 PR heads at 2026-12-06

# bodies, review threads, and which are still open (needs a valid `gh auth`)
gh pr list --state open --search 'input'
gh pr view 655 --comments
```

Then read what this checkout already decided: `.planning/ROADMAP.md` (phases and the Nadine
track), `.planning/STATE.md` (decisions, blockers), `.planning/todos/`, and
`.planning/evidence/`. If a change contradicts a recorded decision, say so out loud instead of
quietly reverting it.

Offsets and addresses have their own priors: `docs/RE-INPUT-ACTIONS.md`, and `tools/xref.c`
finds which code uses an RVA in about a second.

## Do not restart the title without asking

The user playtests in this checkout. Never launch or restart the title (`./run.sh play`,
`./run.sh shaders`), never kill a running `victory.exe` or its `wineserver`, and never run a
`setup.sh`/`build.sh` step that replaces the installed binaries out from under a session,
without asking first.

Builds are fine — a frame dip from `cargo` is expected and accepted. Static analysis, git, and
anything that only reads files are fine too.

When in doubt, ask. A paused build costs a sentence; a killed session costs a playtest.

## Verify, and say what ran

```sh
cargo test -p victory-shader           # native Linux host tests
cargo xtask policy                     # asset policy, pre-commit hook
./build.sh check                       # MSVC target check for `victory`
PKG=victory-gpu ./build.sh test --lib  # one crate's tests under Wine (needs ./setup.sh sdk)
```

`victory`, `victory-loader`, `victory-hle`, `victory-gpu` and friends build for
`x86_64-pc-windows-msvc`; only `victory-shader` (without `host`) and `xtask` build natively.
Follow `CONTRIBUTING.md` on stating plainly what compiled and what actually ran — a clean
`clippy` is not a passing test.

## Committing

One subject per commit, conventional-prefix style as the log already uses (`gpu:`, `shader:`,
`docs:`, `fix(area):`, `perf(area):`). `.planning/` is committed alongside the code it describes.
`feat/nadine-60` is where the current work lives; `main` tracks upstream and should stay
fast-forwardable so `./update.sh` never has to merge.
