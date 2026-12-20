#!/usr/bin/env bash

set -euo pipefail

DIR=$(readlink -f $(dirname "${BASH_SOURCE[0]}"))
REPO_ROOT=$(dirname $DIR)

echo "-----------------------------------------------------------------"
echo "Installing ntzshell (ntz) and all the plugins"
echo "-----------------------------------------------------------------"
echo ""

echo "Install ntzshell from local..."
echo "----------------------------------------------"
cargo install --force --path "$REPO_ROOT" --locked

NU_PLUGINS=(
    'ntz_plugin_inc'
    'ntz_plugin_gstat'
    'ntz_plugin_query'
    'ntz_plugin_example'
    'ntz_plugin_custom_values'
    'ntz_plugin_formats'
    'ntz_plugin_polars'
)

for plugin in "${NU_PLUGINS[@]}"
do
    echo ''
    echo "----------------------------------------------"
    echo "Install plugin $plugin from local..."
    echo "----------------------------------------------"
    cargo install --force --path "$REPO_ROOT/crates/$plugin"
done
