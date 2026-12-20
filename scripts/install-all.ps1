
# Usage: Just run `powershell install-all.ps1` in ntzshell root directory

Write-Output "-----------------------------------------------------------------"
Write-Output "Installing ntzshell (ntz) and all the plugins"
Write-Output "-----------------------------------------------------------------"
Write-Output ""

Write-Output "Install ntzshell from local..."
Write-Output "----------------------------------------------"
cargo install --force --path . --locked

$NU_PLUGINS = @(
    'ntz_plugin_example',
    'ntz_plugin_gstat',
    'ntz_plugin_inc',
    'ntz_plugin_query',
    'ntz_plugin_custom_values',
    'ntz_plugin_formats',
    'ntz_plugin_polars'
)

foreach ( $plugin in $NU_PLUGINS) {
    Write-Output ''
    Write-Output "----------------------------------------------"
    Write-Output "Install plugin $plugin from local..."
    Write-Output "----------------------------------------------"
    Set-Location crates/$plugin
    cargo install --force --path .
    Set-Location ../../
}
