#!/usr/bin/env bash
# Uso: bash scripts/check-contencao-057.sh [diretório do Cargo.toml]
set -euo pipefail

desktop=${1:-$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.." && pwd)}
tmp=$(mktemp -d)
trap 'rm -rf -- "$tmp"' EXIT
target=$(cygpath -am "$tmp")/target

cargo build --locked --lib --manifest-path "$desktop/Cargo.toml" --target-dir "$target"
args=(--crate-name probe --edition=2024 --error-format=short
      --extern "live_cmd_echo=$target/debug/liblive_cmd_echo.rlib"
      -L "dependency=$target/debug/deps" --out-dir "$tmp")
for native in "$target"/debug/build/*/out "${CARGO_HOME:-$HOME/.cargo}"/registry/src/*/windows_x86_64_msvc-*/lib; do
    [[ ! -d "$native" ]] || args+=(-L "native=$native")
done

printf '%s\n' 'use live_cmd_echo::migr::Manifest;' 'fn main() { std::hint::black_box(Manifest::default()); }' > "$tmp/probe.rs"
rustc "${args[@]}" "$tmp/probe.rs"
printf '%s\n' 'migr::Manifest: compilou e vinculou'

failed=0
for import in migr::approve_root_local migr::approved_root migr_apply::staging; do
    printf 'use live_cmd_echo::%s;\nfn main() {}\n' "$import" > "$tmp/probe.rs"
    if diagnostic=$(rustc "${args[@]}" "$tmp/probe.rs" 2>&1); then
        printf '%s: import disponível indevidamente\n' "$import" >&2
        failed=1
    else
        printf '%s: %s\n' "$import" "$diagnostic"
        first=${diagnostic%%$'\n'*}
        if [[ $first != *': error[E0432]: '* || ${diagnostic#*$'\n'} != 'error: aborting due to 1 previous error' ]]; then
            failed=1
        fi
    fi
done
exit "$failed"
