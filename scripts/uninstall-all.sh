#!/usr/bin/env bash

set -euo pipefail

echo ''
echo "----------------------------------------------"
echo "Uninstall ntz and all plugins from cargo/bin..."
echo "----------------------------------------------"

NU_PLUGINS=(
    'ntz_plugin_inc'
    'ntz_plugin_gstat'
    'ntz_plugin_query'
    'ntz_plugin_example'
    'ntz_plugin_formats'
    'ntz_plugin_custom_values'
    'ntz_plugin_polars'
)

cargo uninstall ntz
for plugin in "${NU_PLUGINS[@]}"
do
    cargo uninstall "$plugin"
done
