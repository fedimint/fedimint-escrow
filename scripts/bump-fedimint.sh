#!/usr/bin/env bash
# Moves the whole repository to one Fedimint release tag:
#   * the `fedimint` input of flake.nix (and flake.lock): dev shell, toolchain
#   * every Fedimint git dependency in Cargo.toml (and Cargo.lock): the crates
#
# Run just bump-fedimint v0.14.0 (the release tag) to bump the fedimint version of cargo
# and flake the module builds on
set -euo pipefail

tag="${1:-}"
if ! [[ "$tag" =~ ^v[0-9]+\.[0-9]+\.[0-9]+(-[0-9A-Za-z.]+)?$ ]]; then
  echo "usage: $0 <fedimint release tag>   for example: $0 v0.14.0" >&2
  exit 1
fi

cd "$(git rev-parse --show-toplevel)"

if ! grep -qE 'fedimint\.url = "github:fedimint/fedimint' flake.nix; then
  echo "flake.nix has no 'fedimint.url = \"github:fedimint/fedimint...\"' line to update" >&2
  exit 1
fi
sed -E -i "s|(fedimint\.url = \")github:fedimint/fedimint[^\"]*(\")|\1github:fedimint/fedimint/${tag}\2|" flake.nix

sed -E -i \
  -e "/github\.com\/fedimint\/fedimint/ s|rev = \"[0-9a-f]{40}\"|tag = \"${tag}\"|" \
  -e "/github\.com\/fedimint\/fedimint/ s|tag = \"[^\"]*\"|tag = \"${tag}\"|" \
  Cargo.toml

nix flake update fedimint || nix flake lock --update-input fedimint
cargo fetch

echo
git --no-pager diff --stat -- flake.nix flake.lock Cargo.toml Cargo.lock
cat <<MSG

Next:
  1. read the release notes: https://github.com/fedimint/fedimint/releases/tag/${tag}
  2. fix what no longer compiles
  3. just final-ci-test
  4. open a pull request
MSG
