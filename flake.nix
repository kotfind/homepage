{
  inputs = {
    nixpkgs.url = "github:nixos/nixpkgs/nixos-unstable";
    flake-utils.url = "github:numtide/flake-utils";
    fenix = {
      url = "github:nix-community/fenix";
      inputs.nixpkgs.follows = "nixpkgs";
    };
  };

  outputs = {
    self,
    nixpkgs,
    flake-utils,
    fenix,
    ...
  }:
    flake-utils.lib.eachDefaultSystem (system: let
      pkgs = import nixpkgs {inherit system;};

      inherit (pkgs) mkShell;

      rustToolchain = with fenix.packages.${system};
        combine (with stable; [
          rustc
          cargo
          rustfmt
          clippy
          rust-src
          rust-analyzer
        ]);

      rustPlatform = pkgs.makeRustPlatform {
        cargo = rustToolchain;
        rustc = rustToolchain;
      };

      shell = mkShell {
        name = "homepage-shell";
        buildInputs =
          [rustToolchain]
          ++ (with pkgs; [
            cargo-machete

            openssl
            pkg-config
          ]);
      };

      homepage = rustPlatform.buildRustPackage {
        pname = "homepage-cli";
        version = "0.1.0";
        src = ./.;
        cargoLock.lockFile = ./Cargo.lock;
      };
    in {
      packages.default = homepage;
      devShells.default = shell;
    })
    // {
      nixosModules.default = {
        config,
        lib,
        pkgs,
        ...
      }: let
        inherit (lib) mkEnableOption mkIf mkOption types;

        cfg = config.services.homepage;
      in {
        options.services.homepage = {
          enable = mkEnableOption "homepage server";

          package = mkOption {
            type = types.package;
            default = self.packages.${pkgs.stdenv.hostPlatform.system}.default;
            description = "The homepage package to use";
          };

          address = mkOption {
            type = types.str;
            default = "127.0.0.1:3333";
            description = "Address to bind the server to (ip:port)";
          };
        };

        config = mkIf cfg.enable {
          systemd.services.homepage = {
            wantedBy = ["multi-user.target"];
            serviceConfig.ExecStart = "${cfg.package}/bin/homepage-cli server ${cfg.address}";
          };
        };
      };
    };
}
