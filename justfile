setup:
  cp src/pre-commit.bash .git/hooks/pre-commit

pre-commit:
  git diff --quiet || exit 1
  cargo t
  cargo clippy -- -D warnings
  cargo fmt --check
