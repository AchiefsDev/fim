# AGENTS.md — FIM

Working rules for agents in this repository. Code, identifiers and commit messages are
written in English; all documentation is written in English too.

All GitHub-visible content — issue titles and bodies, pull request titles and bodies,
reviews, comments, repository documentation and the `.github/` issue and pull request
templates — is written in English. Agents working in this repository follow the same
rule.

## Sources of truth

- `README.md` — what FIM is, installation, configuration and contribution.
- `Cargo.toml` — dependencies, edition and package version.
- `.github/workflows/` — the actual CI gates.
- `config/` — sample configuration per platform.
- `test/` — unit and system tests.

There is no `docs/PLAN.md` or `docs/REGLAS.md`. If they are added, they become sources
of truth and are read before touching code.

Before changing anything, read the README, `Cargo.toml` and the related workflow. If the
change contradicts documented behavior, touches a security decision or modifies
monitoring configuration, stop and ask the owner.

## Agent Forge pipeline

This project follows the Agent Forge pipeline:

1. **Analyst** (`analyst`, profile `oca`) — reads the request, the README, the code and
   the configuration, and opens an issue with requirements, acceptance criteria,
   authorized rules and context. Then dispatches the developer with
   `agent-forge-dispatch <issue>`.
2. **Developer** (`developer`) — implements in its own worktree per issue, writes the
   test first when the change allows it, runs the gates and leaves a draft PR with
   `Closes #<issue>`. Does not merge.
3. **Reviewer** (`agent-forge-reviewer`, profile `ocr`) — reviews the issue and the PR
   at the pinned SHA, checks the authorized rules, reviews the CI evidence and publishes
   the verdict. Does not edit code or rules.
4. **Analyst** — after the APPROVE, verifies the issue, the gates and the `Closes`, and
   merges. Then removes the issue worktree to keep the repository clean.

The developer does not merge. The reviewer does not accept rule changes on its own.
Product, security and behavior decisions remain the owner's.

Issue worktrees are ephemeral: one per issue. A new change starts with a new issue and a
new worktree.

## Authorized rules

The analyst declares in the issue which rules or documents the change may modify. This
repository has no `docs/REGLAS.md`; `AGENTS.md` and security behavior are treated as the
project contract. Any change outside the authorized list is a blocker.

## Gates

The hard CI gates are:

```sh
cargo build
cargo test
```

Additional review when `cargo` is installed:

```sh
cargo clippy --all-features
cargo audit
```

- The current CI runs on every push to the branch. Check the run for the pinned SHA, not
  just the PR checks.
- If `cargo` is not installed on the machine, use the CI result for the pinned SHA and
  say so in the review; do not invent local evidence.
- The `test/system/` tests require root, auditd and a real installation. Run them when
  the change touches monitoring, audit, database, indexers or service; if it is not
  possible, rely on CI and state it.
- Do not weaken monitoring or security checks to make a test pass.

## Conventions

- Typed and safe Rust. Do not introduce `unsafe` without justifying it and without the
  owner's approval.
- Commits with Conventional Commits: `test:`, `feat:`, `fix:`, `refactor:`, `docs:`,
  `chore:`.
- One commit per coherent step. No `git add -A` and no files unrelated to the change.
- The version lives in `Cargo.toml`. Bump it when the change is user-visible or when the
  owner asks for it. The tag and the release are only created when the owner confirms it.
- No secrets, tokens or credentials in the repository.

## Human gates

- Behavior, security or monitoring configuration changes.
- New integrations or dependencies with operational impact.
- Version, tag and release.
- Any doubt about the issue scope.
