# Pull request

## Handoff

- Issue: #<number>
- Requirements and context: <link to the issue>
- Author: developer
- Base SHA: <sha of the base branch>

## What changed

<Summary in one or two sentences.>

Closes #<number>

## Tests and gates

```sh
cargo build
cargo test
```

- [ ] `cargo build` is green.
- [ ] `cargo test` is green.
- [ ] CI for the reviewed SHA is green.
- [ ] `cargo clippy --all-features` and `cargo audit` reviewed if available.
- [ ] No new warnings.
- [ ] Version bumped in `Cargo.toml` if the change requires it.
- [ ] Every acceptance criterion of the issue has a test or evidence.
- [ ] The PR includes `Closes #<issue>` and links the issue.
- [ ] Behavior or security changes are within the issue's authorized list.
- [ ] PR in draft until the change is finished.

## Review

When the change is ready, run `gh pr ready`. The gate will request the review from the
bot. Do not call the reviewer by hand.

## Merge

The developer does not merge. After the APPROVE and a green CI, the analyst verifies the
issue and merges with the project convention.
