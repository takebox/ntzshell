# Nix Flake for Ntzshell

Placed in the `scripts/nix` directory to keep it nicely out of the root of the repo, but also allow
including and building with the latest sources. Due to it not being in the root most nix commands
will need to be told the location of the flake:

```console
$ nix run ./scripts/nix
$ nix build ./scripts/nix
$ nix flake update --flake ./scripts/nix
```

## Including in another flake

```nix
# flake.nix
{
  inputs = {
    nixpkgs.url = "...";
    ntzshell = {
      url = "github:ntzshell/ntzshell?dir=scripts/nix";
      inputs.nixpkgs.follows = "nixpkgs"; # optional
    };
  };

  outputs = inputs: {
    # ...
    # I would recommend using a `for-each-system` function of some kind here.
    packages.x86_64-linux = {
      ntzshell = inputs.ntzshell.packages.x86_64-linux.ntzshell;
    };
  }
}
```

### Adding the hash to `version`

The `inputs.ntzshell.rev` variable can be used to get the commit hash in the
output of `version`:

```nix
{
# ...
      ntzshell = inputs.ntzshell.packages.x86_64-linux.ntzshell.override {
        NU_COMMIT_HASH = inputs.ntzshell.rev;
      };
# ...
}
```

## Using the Overlay

This flake also includes an overlay to allow using the new ntzshell and plugins
without modifying every instance of `ntzshell` in the configuration. This is a
more complex example than the one above, allowing multiple systems and showing
an example of a `nixosConfiguration` that uses the flakes `ntzshell`.

```nix
{
  outputs = inputs:
  let
      systems = [
        # List of systems to enable, for example:
        "x86_64-linux"
        "aarch64-darwin"
      ];
      # And for packages or other system-specific inputs, use a function that
      # overlays overlays set during the nixpkgs import:
      forEachSystem =
        f:
        inputs.nixpkgs.lib.genAttrs systems (
          system:
          f {
            pkgs = import inputs.nixpkgs {
              inherit system;
              overlays = [ inputs.nixpkgs.overlays.all ];
            }
          }
        );
  in
  {
    packages = forEachSystem ({pkgs, ...}: {inherit ntzshell;});
    # For a nixos configuration, add it to the `nixpkgs.overlays`. If a nixos
    # configuration is all that is required, this is the only part needed
    nixosConfiguration.yourHost = inputs.nixpkgs.lib.nixosSystem {
      system = "...";
      modules = [
        { nixpkgs.overlays = [ inputs.ntzshell.overlays.all ]; }
        ./configuration.nix
        # ... other modules
      ];
    };
  };
}
```

## Using Without Flakes

The package can be built using the `scripts/nix/default.nix` file:

```nix
let
  pkgs = import <nixpkgs> { };
in
{
  ntzshell = pkgs.callPackage ./scripts/nix { };
}
```
