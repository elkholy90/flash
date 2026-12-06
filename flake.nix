{
  description = "Flash: Deterministic local Rust Causal Proof Engine and operating system for AI coding agents";

  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";
    flake-utils.url = "github:numtide/flake-utils";
  };

  outputs = { self, nixpkgs, flake-utils }:
    flake-utils.lib.eachDefaultSystem (system:
      let
        pkgs = nixpkgs.legacyPackages.${system};
        flashPkg = pkgs.rustPlatform.buildRustPackage {
          pname = "flash";
          version = "0.1.0";
          src = ./.;
          cargoLock.lockFile = ./Cargo.lock;
          cargoBuildFlags = [ "-p" "flash-mcp" "--bin" "flash" ];
          doCheck = false;
          meta = with pkgs.lib; {
            description = "Deterministic Rust causal proof engine, zero-cloud GitHub PR bots, and fail-closed agent Execution Leases";
            homepage = "https://github.com/elkholy90/flash";
            license = licenses.mit;
            mainProgram = "flash";
          };
        };
      in
      {
        packages = {
          default = flashPkg;
          flash = flashPkg;
        };

        apps.default = {
          type = "app";
          program = "${flashPkg}/bin/flash";
        };
      }
    ) // {
      homeManagerModules.default = { config, lib, pkgs, ... }:
        let
          cfg = config.programs.flash;
        in
        {
          options.programs.flash = {
            enable = lib.mkEnableOption "Flash deterministic causal proof engine";
          };
          config = lib.mkIf cfg.enable {
            home.packages = [ self.packages.${pkgs.system}.default ];
          };
        };
    };
}
