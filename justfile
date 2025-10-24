setup:
  cp src/pre-commit.bash .git/hooks/pre-commit

clippy:
  cargo clippy -- -D warnings

fmt:
  rustup toolchain install nightly-2025-09-14 --profile minimal --component rustfmt
  cargo +nightly-2025-09-14 fmt --check

pre-commit:
  git diff --quiet || exit 1
  cargo t
  just clippy
  just fmt
