{
  inputs = {
    nixpkgs.url = "nixpkgs";
    flake-utils.url = "github:numtide/flake-utils";
    fenix = {
      url = "github:nix-community/fenix";
      inputs.nixpkgs.follows = "nixpkgs";
    };
  };

  outputs = {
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
    in {
      devShells.default = shell;
    });
}
