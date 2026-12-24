#!/usr/bin/env bash
# Builds beta.mzizi.dev into ./dist. Run from this directory, locally or in Workers Builds
# (root directory mzizi-rs/crates/mzizi-beta; deploy command `npx wrangler deploy`, or
# `npx wrangler versions upload` for a branch preview).
#
# 1. Make sure cargo is there: the Workers Builds image has no Rust, so it downloads the official
#    rustup-init, checks its SHA-256 and installs the minimal profile.
# 2. Run the test suites the beta reports (the Mzizi Roots tests, this crate's tests, and
#    `mz floor` over the pattern stylesheets and the beta's own sheet) into results.tsv. A failing
#    suite is shown on /checks/, it does not stop the build.
# 3. Build the site with mzizi-beta. A page that fails the shell or identity checks stops the
#    build, so a broken page never deploys.
set -euo pipefail
cd "$(dirname "$0")"
repo="$(cd ../../.. && pwd)"

if ! command -v cargo >/dev/null 2>&1; then
  # rustup-init from the Rust project's own server, checked against its published SHA-256
  # before it runs. Nothing is piped into a shell.
  tmp="$(mktemp -d)"
  url="https://static.rust-lang.org/rustup/dist/x86_64-unknown-linux-gnu/rustup-init"
  curl --proto '=https' --tlsv1.2 -sSfL -o "$tmp/rustup-init" "$url"
  curl --proto '=https' --tlsv1.2 -sSfL -o "$tmp/rustup-init.sha256" "$url.sha256"
  expected="$(cut -d ' ' -f 1 "$tmp/rustup-init.sha256")"
  echo "$expected  $tmp/rustup-init" | sha256sum --check --status
  chmod +x "$tmp/rustup-init"
  "$tmp/rustup-init" -y --profile minimal --no-modify-path
  rm -rf "$tmp"
  export PATH="$HOME/.cargo/bin:$PATH"
fi

manifest="$repo/mzizi-rs/Cargo.toml"
results="$PWD/results.tsv"
: > "$results"

# Each suite's full output is kept in ./logs and published at /logs/<slug>.txt, linked from
# /checks/, so a failure can be read on the site.
logs="$PWD/logs"
rm -rf "$logs"
mkdir -p "$logs"

suite() {
  local slug="$1"; shift
  local name="$1"; shift
  local log="$logs/$slug.txt"
  if "$@" >"$log" 2>&1; then
    local passed
    # `|| true`: a log without "N passed" (mz floor's) is not an error under pipefail.
    passed="$({ grep -oE '[0-9]+ passed' "$log" || true; } | awk '{s += $1} END {print s + 0}')"
    if [ "$passed" -gt 0 ]; then
      printf '%s\tpass\t%s tests passed\tlogs/%s.txt\n' "$name" "$passed" "$slug" >>"$results"
    else
      printf '%s\tpass\t%s\tlogs/%s.txt\n' "$name" "$(tail -n 1 "$log" | tr '\t' ' ')" "$slug" >>"$results"
    fi
  else
    printf '%s\tfail\t%s\tlogs/%s.txt\n' "$name" "$(tail -n 3 "$log" | tr '\t\n' '  ')" "$slug" >>"$results"
  fi
}

suite roots-tests "Mzizi Roots tests (cargo test -p mzizi-roots)" \
  cargo test --manifest-path "$manifest" -p mzizi-roots --no-default-features
suite beta-tests "Beta checks' own tests (cargo test -p mzizi-beta)" \
  cargo test --manifest-path "$manifest" -p mzizi-beta
if command -v npx >/dev/null 2>&1; then
  suite mz-floor "mz floor over the pattern stylesheets and beta.css" \
    npx --yes @nyuchi/mzizi-cli floor "$repo/styles/pattern" "$PWD/assets"
else
  printf 'mz floor\tskip\tnpx not available in this build\n' >>"$results"
fi

branch="${WORKERS_CI_BRANCH:-$(git -C "$repo" rev-parse --abbrev-ref HEAD 2>/dev/null || echo local)}"
sha="${WORKERS_CI_COMMIT_SHA:-}"
# A manual build can leave the variable empty or set to something that is not a commit.
if ! [[ "$sha" =~ ^[0-9a-f]{7,40}$ ]]; then
  sha="$(git -C "$repo" rev-parse HEAD 2>/dev/null || echo)"
fi

rm -rf dist
cargo run --release --manifest-path "$manifest" -p mzizi-beta -- \
  --repo "$repo" --out dist --label "$branch" --sha "$sha" --results "$results"
cp -R "$logs" dist/logs
