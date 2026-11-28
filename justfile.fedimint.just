# workaround: https://github.com/casey/just/issues/1669
[private]
default-fedi:
  just default

# check if ulimit is set correctly
check-ulimit:
  #!/usr/bin/env bash
  if [ "$(ulimit -Sn)" -lt "1024" ]; then
      >&2 echo "⚠️  ulimit too small. Run 'ulimit -Sn 1024' to avoid problems running tests"
  fi

cargo_sort_defaults := "-w -g --order package,features,bin,lib,test,bench,dependencies,dev-dependencies,build-dependencies"
taplo_opts := "-o indent_string=\"    \""

cargo-sort-fix *ARGS="":
  cargo sort {{cargo_sort_defaults}} {{ARGS}}
  shopt -s globstar && RUST_LOG=taplo=warn taplo fmt {{taplo_opts}} -- **/Cargo.toml

cargo-sort-check *ARGS="":
  cargo sort {{cargo_sort_defaults}} --check {{ARGS}}
  shopt -s globstar && RUST_LOG=taplo=warn taplo fmt {{taplo_opts}} --check -- **/Cargo.toml

# test the way CI does
ci-test:
  cargo nextest run --workspace --all-targets --profile ci
  cargo test --doc --workspace

# start mprocs with a dev federation. Default: 4 guardians, `-n 1` for one
mprocs *PARAMS: check-ulimit
  ./scripts/dev/mprocs/run.sh {{PARAMS}}

# exit mprocs session
exit-mprocs:
  mprocs --ctl '{c: quit}' --server 127.0.0.1:4050
