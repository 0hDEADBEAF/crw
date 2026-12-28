# crw

## Contributing

### Prerequisites

Please install [precommit](https://pre-commit.com/) and then run:

```bash
pre-commit install
```

Also, install [commitizen](https://commitizen-tools.github.io/commitizen/) and
[cargo-llvm-cov](https://github.com/taiki-e/cargo-llvm-cov) (`cargo install --locked cargo-llvm-cov`).

### Branches and versions

- `main` holds the latest development. It only accepts pull requests, and every one of them
  must pass the CI, so `main` can always be released.
- Work happens on `<type>/<name>` branches, where `<type>` is a conventional commit type
  (`feat`, `fix`, `perf`, `refactor`, `docs`, `test`, `build`, `ci`, `chore`, `style`,
  `revert`) or `release`.
- Releases are signed `vX.Y.Z` tags on `main`: the latest stable version is the latest tag.

Pull requests are merged with a merge commit, never squashed or rebased, so every commit
keeps its hash and its signature.

### Workflow

```bash
git switch main && git pull --ff-only
git switch -c feat/my-feature
# ...signed, conventional commits...
git fetch && git rebase origin/main
git push -u origin feat/my-feature
```

Then open a pull request into `main`. It can be merged when:

- the CI passes (see [Continuous integration](#continuous-integration));
- the branch is up to date with `main`. Rebase it (or use *Update with rebase* on GitHub):
  merging `main` into it adds a merge commit, which the commit message check rejects.

pre-commit already runs `cargo fmt` and `cargo clippy` on every commit. To run another check
locally before pushing, copy its command from `.github/workflows/ci.yml`. Don't run the
"Every commit compiles" script in your working copy: it checks out each commit in place.

### Releasing

```bash
git switch main && git pull --ff-only
git switch -c "release/v$(cz bump --get-next)"
cz bump                  # signed bump commit + signed tag, both local for now
git push -u origin HEAD  # the branch only, not the tag
```

Open a pull request from the release branch into `main` and merge it, then publish the tag:
`git push origin vX.Y.Z`.

The tag stays valid because merge commits keep the bump commit's hash. If the release branch
has to be rebased first, move the tag to the new commit: `git tag -f -s -m vX.Y.Z vX.Y.Z`.

Release tags (`v*`) can't be moved or deleted once pushed.

### Updating dependencies

Dependencies are updated by hand, on a `build/<name>` branch like any other change. Versions
are pinned in:

| What                        | Where                                     | How                                     |
| --------------------------- | ----------------------------------------- | --------------------------------------- |
| Crates                      | `Cargo.lock`, `Cargo.toml`                | `cargo update`; edit `Cargo.toml` for new major versions |
| Rust toolchain              | `rust-toolchain.toml`                     | edit `channel`                          |
| Pre-commit hooks            | `.pre-commit-config.yaml`                 | `pre-commit autoupdate`                 |
| commitizen used by the CI   | `.github/workflows/ci.yml`                | same version as in `.pre-commit-config.yaml` |
| cargo-llvm-cov used by the CI | `.github/workflows/ci.yml`              | edit `tool: cargo-llvm-cov@<version>`   |
| GitHub Actions              | `uses:` lines in `.github/workflows/*.yml` | edit the version tags                  |

### Continuous integration

The workflows in `.github/workflows/` run on every pull request into `main`:

- `CI` (`ci.yml`): formatting, lints, documentation, tests, 100% coverage, and that every
  commit of the pull request compiles and has a conventional message. Its `CI result` job
  fails if any other job failed. It is the check the rulesets require, so adding a job
  doesn't need a ruleset change. It also runs on `main` after each merge, so that pull
  requests reuse its build cache.
- `Branch policy` (`branch-policy.yml`): the name of the source branch. It runs again when
  a pull request is retargeted to another branch.

### Repository rules

The branch and tag rules are configured in *Settings → Rules → Rulesets*, and can be viewed
at <https://github.com/0hDEADBEAF/crw/rules>. `main` requires the `Branch policy` and
`CI result` checks.
