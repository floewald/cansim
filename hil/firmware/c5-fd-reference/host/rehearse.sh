#!/bin/sh
# Compile and run on the host only. No SDK, serial interface or device discovery.
set -eu
source_dir=$(cd "$(dirname "$0")/.." && pwd)
scratch=$(mktemp -d "${TMPDIR:-/tmp}/cansim-c5-host.XXXXXXXX")
trap 'rm -rf "$scratch"' EXIT
cc -std=c11 -Wall -Wextra -Werror -pedantic -I"$source_dir/core" \
    "$source_dir/core/c5_fd.c" "$source_dir/host/rehearse.c" -o "$scratch/rehearse"
"$scratch/rehearse" "$@"
