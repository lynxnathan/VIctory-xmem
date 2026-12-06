---
completed: 2026-12-06T15:28:00.000Z
created: 2026-12-06T14:53:49.458Z
title: Record the priors method: open PRs and git log
area: docs
severity: minor
files:
  - AGENTS.md
---

## Problem

The cheapest source of design context in this repository is its own history,
and it is not being read first. On 2026-12-06 alone:

- the frame-cap rule was already written, tested and committed (`31af38b5`);
- the residency and staging switches we were about to design already existed in
  nine merged PR branches and in `origin/pr/*`;
- the action-table layout we "discovered" was described in a `wip:` commit's own
  doc comment, and the same switch had been attempted before.

`origin` carries 470 PR heads (`refs/pull/*/head`, anonymous read works),
38 commits of upstream `main` we were behind, and dozens of local `pr/*`
branches. `git log --grep`, `git log -S<code>`, and `git log --all` against
those refs answer "has this been tried?" in seconds — before a line is written,
not after a review says so.

## Solution

Write it into `AGENTS.md` as a short "Priors before you write" section, with the
commands that work here:

- `git log --all --oneline --grep=<word>` and `git log --all -S'<code>'`
  (pickaxe finds code that existed and was deleted)
- `git fetch origin '+refs/pull/*/head:refs/remotes/origin/pr/*'` then the same
  greps with `--all`, to search open *and* closed PR branches
- `gh pr list --search` for bodies and review threads when the token is valid
- the local `.planning/ROADMAP.md` N-track and `.planning/todos/` for what this
  attempt already decided

Keep it short enough that an agent reads it before touching code.
