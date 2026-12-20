# Ntzshell REPL

This directory contains the main Ntzshell REPL (read eval print loop) as part of the CLI portion of Ntzshell, which creates the `ntz` binary itself.

Current versions of the `ntz` binary will use the Nu argument parsing logic to parse the commandline arguments passed to `ntz`, leaving the logic here to be a thin layer around what the core libraries.
