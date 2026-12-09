#!/usr/bin/env bash

set -euo pipefail

# jq is on the CI runners; in a dev shell fall back to fetching it
jq_cmd=(jq)
if ! command -v jq > /dev/null; then
  jq_cmd=(nix run nixpkgs#jq --)
fi

locked="$("${jq_cmd[@]}" -r '.nodes.fedimint.locked.rev // empty' flake.lock)"
flake_ref="$("${jq_cmd[@]}" -r '.nodes.fedimint.original.ref // empty' flake.lock)"
if [ -z "$locked" ]; then
  echo "::error::flake.lock has no locked 'fedimint' input"
  exit 1
fi

fix_hint() {
  echo "Update both together with: just bump-fedimint <tag>   (see scripts/bump-fedimint.sh)"
}

crates="$(grep -oE 'git\+https://github.com/fedimint/fedimint[^"#]*#[0-9a-f]{40}' Cargo.lock \
  | grep -oE '[0-9a-f]{40}$' | sort -u || true)"
if [ -n "$crates" ]; then
  bad=0
  while read -r rev; do
    if [ "$rev" != "$locked" ]; then
      echo "::error::Cargo.lock uses Fedimint $rev but flake.lock has $locked"
      bad=1
    fi
  done <<< "$crates"
  if [ "$bad" != 0 ]; then
    fix_hint
    exit 1
  fi
  echo "OK: flake.lock and Cargo.lock both use Fedimint commit $locked"
  exit 0
fi

core_version="$(awk '$0 == "name = \"fedimint-core\"" { getline; gsub(/version = |"/, ""); print; exit }' Cargo.lock)"
if [ -z "$core_version" ]; then
  echo "No fedimint-core in Cargo.lock, nothing to compare"
  exit 0
fi
if [ -z "$flake_ref" ]; then
  echo "::warning::fedimint-core is $core_version from crates.io but the flake pins a commit, not a release tag"
  exit 0
fi
if [ "$flake_ref" != "v$core_version" ]; then
  echo "::error::Cargo.lock has fedimint-core $core_version but the flake is pinned to $flake_ref"
  fix_hint
  exit 1
fi
echo "OK: flake and Cargo.lock both use Fedimint $flake_ref"
