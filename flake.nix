{
  description = "partners development shell — public crates for defrag partner projects";

  inputs = {
    defrag-nix.url = "github:defrag-au/defrag-nix";
  };

  outputs =
    { defrag-nix, ... }:
    let
      systems = [
        "aarch64-darwin"
        "x86_64-darwin"
        "x86_64-linux"
        "aarch64-linux"
      ];
      # The same `rust-worker-stack` shell shared-crates uses, so the toolchain
      # matches the repos that consume these crates. The crates here are pure
      # today; the wasm tooling is for the workers and pages built on them.
      mkShells = system: {
        default = defrag-nix.devShells.${system}.rust-worker-stack;
      };
    in
    {
      devShells = builtins.listToAttrs (
        map (system: {
          name = system;
          value = mkShells system;
        }) systems
      );
    };
}
