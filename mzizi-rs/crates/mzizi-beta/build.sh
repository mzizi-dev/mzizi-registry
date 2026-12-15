#!/usr/bin/env bash
# Builds beta.mzizi.dev into ./dist. Run from this directory, locally or in Workers Builds
# (root directory mzizi-rs/crates/mzizi-beta; deploy command `npx wrangler deploy`, or
# `npx wrangler versions upload` for a branch preview).
#
# 1. Make sure cargo is there: the Workers Builds image has no Rust, so it takes the official
#    rustup installer, minimal profile.
# 2. Run the test suites the beta reports (the Mzizi Roots tests, this crate's tests, and
#    `mz floor` over the pattern stylesheets and the beta's own sheet) into results.tsv. A failing
#    suite is shown on /checks/, it does not stop the build.
# 3. Build the site with mzizi-beta. A page that fails the shell or identity checks stops the
#    build, so a broken page never deploys.
set -euo pipefail
cd "$(dirname "$0")"
repo="$(cd ../../.. && pwd)"

if ! command -v cargo >/dev/null 2>&1; then
  curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y --profile minimal
  # shellcheck disable=SC1091
  . "$HOME/.cargo/env"
fi

manifest="$repo/mzizi-rs/Cargo.toml"
results="$PWD/results.tsv"
: > "$results"

suite() {
  local name="$1"; shift
  local log
  log="$(mktemp)"
  if "$@" >"$log" 2>&1; then
    local passed
    passed="$(grep -oE '[0-9]+ passed' "$log" | awk '{s += $1} END {print s + 0}')"
    if [ "$passed" -gt 0 ]; then
      printf '%s\tpass\t%s tests passed\n' "$name" "$passed" >>"$results"
    else
      printf '%s\tpass\t%s\n' "$name" "$(tail -n 1 "$log" | tr '\t' ' ')" >>"$results"
    fi
  else
    printf '%s\tfail\t%s\n' "$name" "$(tail -n 3 "$log" | tr '\t\n' '  ')" >>"$results"
  fi
  rm -f "$log"
}

suite "Mzizi Roots tests (cargo test -p mzizi-roots)" \
  cargo test --manifest-path "$manifest" -p mzizi-roots --no-default-features
suite "Beta checks' own tests (cargo test -p mzizi-beta)" \
  cargo test --manifest-path "$manifest" -p mzizi-beta
if command -v npx >/dev/null 2>&1; then
  suite "mz floor over the pattern stylesheets and beta.css" \
    npx --yes @nyuchi/mzizi-cli floor "$repo/styles/pattern" "$PWD/assets"
else
  printf 'mz floor\tskip\tnpx not available in this build\n' >>"$results"
fi

branch="${WORKERS_CI_BRANCH:-$(git -C "$repo" rev-parse --abbrev-ref HEAD 2>/dev/null || echo local)}"
sha="${WORKERS_CI_COMMIT_SHA:-$(git -C "$repo" rev-parse HEAD 2>/dev/null || echo)}"

rm -rf dist
cargo run --release --manifest-path "$manifest" -p mzizi-beta -- \
  --repo "$repo" --out dist --label "$branch" --sha "$sha" --results "$results"
