# Plugin Example

Crate with a simple example of the Plugin trait that needs to be implemented
in order to create a binary that can be registered into ntzshell declaration list

## `example config`

This subcommand demonstrates sending configuration from the ntzshell `$env.config` to a plugin.

To make use of the plugin after building `ntzshell` run:

```ntzshell
plugin add target/debug/ntz_plugin_example
# or then either restart your current ntzshell session or run:
plugin use target/debug/ntz_plugin_example
```

The configuration for the plugin lives in `$env.config.plugins.example`:

```ntzshell
$env.config = {
  plugins: {
    example: [
      some
      values
    ]
  }
}
```

To list plugin values run:

```ntzshell
example config
```

