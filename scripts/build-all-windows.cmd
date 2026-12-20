@echo off
echo -------------------------------------------------------------------
echo Building ntzshell (ntz.exe) and all the plugins
echo -------------------------------------------------------------------
echo.

echo Building ntzshell.exe
cargo build --locked
echo.

call :build crates\ntz_plugin_example ntz_plugin_example.exe
call :build ..\..\crates\ntz_plugin_gstat ntz_plugin_gstat.exe
call :build ..\..\crates\ntz_plugin_inc ntz_plugin_inc.exe
call :build ..\..\crates\ntz_plugin_query ntz_plugin_query.exe
call :build ..\..\crates\ntz_plugin_custom_values ntz_plugin_custom_values.exe

cd ..\..
exit /b 0

:build
    setlocal
    set "location=%~1"
    set "target=%~2"

    cd "%location%"
    echo Building %target%
    cargo build
    echo.
    endlocal
exit /b 0
