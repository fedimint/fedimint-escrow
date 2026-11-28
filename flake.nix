
{
  nixConfig = {
    extra-substituters = [ "https://fedimint.cachix.org" ];
    extra-trusted-public-keys = [
      "fedimint.cachix.org-1:FpJJjy1iPVlvyv4OMiN5y9+/arFLPcnZhZVVCHCDYTs="
    ];
  };

  inputs = {
    fedimint.url = "github:fedimint/fedimint?rev=9eb6733eeb8c371c015ba1aa35f6dfc717626733";
    flake-utils.url = "github:numtide/flake-utils";
  };

  outputs = { self, fedimint, flake-utils, ... }:
    flake-utils.lib.eachDefaultSystem (system:
      let
        # Import the devShells from the Fedimint flake
        devShells = fedimint.devShells.${system};
      in {
        devShells = {
          default = devShells.default.overrideAttrs (old: {
            nativeBuildInputs = (old.nativeBuildInputs or []) ++ [
              fedimint.packages.${system}.devimint
              fedimint.packages.${system}.gateway-pkgs
              fedimint.packages.${system}.fedimint-pkgs
              fedimint.packages.${system}.client-pkgs
              fedimint.packages.${system}.fedimint-recurringd
              fedimint.packages.${system}.fedimint-recurringdv2
            ];

            shellHook = (old.shellHook or "") + ''
              if [ -f "$PWD/misc/git-hooks/pre-commit" ]; then
                hooks_dir="$(git rev-parse --git-path hooks)"
                mkdir -p "$hooks_dir"
                cp "$PWD/misc/git-hooks/pre-commit" "$hooks_dir/pre-commit"
                chmod +x "$hooks_dir/pre-commit"
              fi
            '';
          });
        };
      }
    );
}
