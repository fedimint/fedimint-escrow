#!/usr/bin/env bash

set -euo pipefail

# jq is on the CI runners; in a dev shell fall back to fetching it
jq_cmd=(jq)
if ! command -v jq > /dev/null; then
  jq_cmd=(nix run nixpkgs#jq --)
fi

locked="$("${jq_cmd[@]}" -r '.nodes.fedimint.locked.rev // empty' flake.lock)"
if [ -z "$locked" ]; then
  echo "::error::flake.lock has no locked 'fedimint' input"
  exit 1
fi

crates="$(grep -oE 'git\+https://github.com/fedimint/fedimint[^"#]*#[0-9a-f]{40}' Cargo.lock \
  | grep -oE '[0-9a-f]{40}$' | sort -u || true)"
if [ -z "$crates" ]; then
  echo "No Fedimint git dependencies in Cargo.lock (crates.io release?), nothing to compare"
  exit 0
fi

bad=0
while read -r rev; do
  if [ "$rev" != "$locked" ]; then
    echo "::error::Cargo.lock uses Fedimint $rev but flake.lock has $locked"
    bad=1
  fi
done <<< "$crates"

if [ "$bad" != 0 ]; then
  echo "Update both together: the 'fedimint' input in flake.nix (then \`nix flake update fedimint\`)"
  echo "and every Fedimint dependency in Cargo.toml (then \`cargo update\`)."
  exit 1
fi
echo "OK: flake.lock and Cargo.lock both use Fedimint $locked"
