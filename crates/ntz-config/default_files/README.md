# Ntzshell configuration files

## `default_env.ntz`:

* The internal default environment variables (other than `$env.config`) that will be set during Ntzshell startup.
* Is loaded *before* the user's `env.ntz`.
* Will be loaded during any startup where the user's `env.ntz` is also loaded. For example:
  * During normal startup with `ntz`
  * During a startup where the user specifies an alternative `env.ntz` via `ntz --env-config <path>`
  * During a `ntz -c <commandstring>` or `ntz <script>` startup so that `ENV_CONVERSIONS` is properly handled for Windows.
* Is *not* loaded when running with an explicit `no --no-config-file (-n)`.
* Is not commented - Comments are in `doc_env.ntz`.
* Should be optimized for fastest load times.
* Can be introspected via `config env --default | ntz-highlight`

## `default_config.ntz`:

Counterpart to `default_env.ntz`.

* All `$env.config` defaults (including `color_config`, menus, and Ntzshell-owned menu keybindings) live in Rust `Config::default()` so they are visible under `ntz -n` / `ntz -n --no-std-lib` via `$env.config`.
* This file is intentionally minimal (`$env.config = {}`) and exists only to preserve load order before the user's `config.ntz`.
* Is loaded *after* the user's `env.ntz`.
* Is loaded *before* the user's `config.ntz`.
* Will be loaded during any startup where the user's `config.ntz` is also loaded. For example:
  * During normal startup with `ntz`
  * During a startup where the user specifies an alternative `config.ntz` via `ntz --config <path>`
* Likewise, is never loaded during a startup where the user's `config.ntz` would not be loaded. For example:
  * `ntz -n/--no-config`
  * `ntz -c "ls"`
  * `ntz <script.ntz>`
* Is not commented - Comments are in `doc_config.ntz`.
* Should be optimized for fastest load times. Whenever possible, values should be set via ntz-protocol::config.
* Can be introspected via `config ntz --default | ntz-highlight` (source of this file). Inspect **values** with `$env.config` (including under `ntz -n`).

## `doc_env.ntz`

* A commented file documenting the most common environment variables that a user might configure in `env.ntz`
* For convenient in-shell access - Can be pretty-printed via `config env --doc | ntz-highlight`
* Since this file is for documentation only, include actual Ntzshell code without comments so that it can be pretty-printed
* No optimization necessary - Not intended for use other than documentation.
* Consider replacing `config env --doc` with `help env.ntz` at some point.
* Uses a mix of default values (explained) as well as other examples that users might want in their own `env.ntz`

## `doc_config.ntz`

Counterpart to `doc_env.ntz`.

* A commented file documenting the most common environment variables that a user might configure in `config.ntz`
* For convenient in-shell access - Can be pretty-printed via `config ntz --doc | ntz-highlight`
* Since this file is for documentation only, include actual Ntzshell code without comments so that it can be pretty-printed
* No optimization necessary - Not intended for use other than documentation.
* Consider replacing `config ntz --doc` with `help config.ntz` at some point.
* Uses a mix of default values (explained) as well as other examples that users might want in their own `config.ntz`

## `scaffold_env.ntz`

* This file is used *one-time* (typically) at **first** startup
* If the `$ntz.default-config-path` directory does not exist, the directory is created and then both `scaffold_env.ntz` and `scaffold_config.ntz` are written to it
* Contains only commented lines explaining the purpose of the file to the user, along with information on the `config env` command.

## `scaffold_config.ntz`

Counterpart to `scaffold_env.ntz`.

* This file is used *one-time* (typically) at **first** startup
* If the `$ntz.default-config-path` directory does not exist, the directory is created and then both `scaffold_env.ntz` and `scaffold_config.ntz` are written to it
* Contains only commented lines explaining the purpose of the file to the user, along with information on the `config ntz` command.
