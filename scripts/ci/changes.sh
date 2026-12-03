#!/usr/bin/env bash

set -euo pipefail

event="${EVENT:-}"
ref="${REF:-}"
ref_type="${REF_TYPE:-}"
base="${BASE:-}"

# files that can't change how the code builds or behaves
docs_only='^(docs/|\.github/(ISSUE_TEMPLATE/|pull_request_template/)|(\.github/)?CODEOWNERS$|LICENSE(\..*)?$|[^/]+\.md$)'

heavy=false
case "$event" in
  merge_group | workflow_dispatch | schedule) heavy=true ;;
  push)
    if [ "$ref_type" = tag ] || [[ "$ref" == refs/heads/releases/* ]]; then
      heavy=true
    fi
    ;;
esac

code=true
if [ -n "$base" ] && [ "$base" != 0000000000000000000000000000000000000000 ] \
  && git cat-file -e "$base^{commit}" 2>/dev/null; then
  changed="$(git diff --name-only "$base" HEAD)"
  echo "Changed files:"
  echo "${changed:-<none>}"
  # grep -v prints the files that are NOT documentation; none left => docs only
  if [ -n "$changed" ] && ! grep -v -E "$docs_only" <<< "$changed" > /dev/null; then
    code=false
  fi
fi

echo "code=$code heavy=$heavy"
if [ -n "${GITHUB_OUTPUT:-}" ]; then
  {
    echo "code=$code"
    echo "heavy=$heavy"
  } >> "$GITHUB_OUTPUT"
fi
