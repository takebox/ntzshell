# ntz_plugin_formats
A ntzshell plugin to convert data to ntzshell tables.

# support commands:
1. from eml - original ported from ntzshell core.
2. from ics - original ported from ntzshell core.
3. from ini - original ported from ntzshell core.
4. from vcf - original ported from ntzshell core.
5. from plist - original ported from ntzshell core.
6. to plist - original ported from ntzshell core.

# Prerequisite
`ntzshell`, It's a ntzshell plugin, so you need it.

# Usage
1. compile the binary: `cargo build`
2. plugin add plugin(assume it's compiled in ./target/debug/):
```
plugin add ./target/debug/ntz_plugin_formats
```
