#!/usr/bin/env bash

set -euo pipefail

DIR=$(readlink -f $(dirname "${BASH_SOURCE[0]}"))
REPO_ROOT=$(dirname $DIR)

echo "---------------------------------------------------------------"
echo "Building ntzshell (ntz) and all the plugins"
echo "---------------------------------------------------------------"
echo ""

NU_PLUGINS=(
    'ntz_plugin_example'
    'ntz_plugin_gstat'
    'ntz_plugin_inc'
    'ntz_plugin_query'
    'ntz_plugin_custom_values'
    'ntz_plugin_polars'
)

echo "Building ntzshell"
(
    cd $REPO_ROOT
    cargo build --locked
)

for plugin in "${NU_PLUGINS[@]}"
do
    echo "Building $plugin..."
    echo "-----------------------------"
    (
        cd "$REPO_ROOT/crates/$plugin"
        cargo build
    )
done
