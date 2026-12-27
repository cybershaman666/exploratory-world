#!/usr/bin/env bash
set -euo pipefail

# Some development environments prepend a private C++ runtime to LD_LIBRARY_PATH.
# GTK and Mesa must use the system runtime instead.
unset LD_LIBRARY_PATH
unset LD_PRELOAD

cd "$(dirname "${BASH_SOURCE[0]}")/.."
exec cargo run -p exploratory-world -- "$@"
