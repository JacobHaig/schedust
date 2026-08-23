{
  description = "A very basic flake";

  inputs = {
    # 1. This grabs the latest packages from the NixOS unstable channel
    nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";

    # 2. This is a helper library that makes writing flakes for multiple OS architectures cleaner
    flake-utils.url = "github:numtide/flake-utils";

    # 3. This community overlay allows us to install specific or custom Rust toolchains (like stable, nightly, etc.)
    rust-overlay = {
      url = "github:oxalica/rust-overlay";
      inputs.nixpkgs.follows = "nixpkgs";
    };
  };

  outputs = { self, nixpkgs, flake-utils, rust-overlay, ... }:
    let
      # Here we create an "overlay" that teaches Nix how to understand
      # the custom Rust toolchain commands provided by the rust-overlay input.
      system = "x86_64-linux";

      # We initialize `pkgs` (the collection of all Nix packages)
      # for your current system architecture, injecting our Rust overlay into it.
      pkgs = import nixpkgs {
        inherit system;
        overlays = [ (import rust-overlay) ];
      };

      # Here we define the exact Rust toolchain we want to use.
      # We grab the latest stable Rust version and attach useful extensions like rust-analyzer.
      rustToolchain = pkgs.rust-bin.stable.latest.default.override {
        extensions = [ "rust-src" "rust-analyzer" "cargo" "rustc" ];
      };
    in
    {
      packages.${system}.default = pkgs.rustPlatform.buildRustPackage {
        pname = "schedust";
        version = "0.1.0";
        src = ./.;

        cargoLock.lockFile = ./Cargo.lock;

        nativeBuildInputs = [ pkgs.pkg-config ];
        buildInputs = [ pkgs.openssl pkgs.sqlite ];
      };

      # devShells.default defines what happens when you type `nix develop` in your terminal.
      devShells.${system}.default = pkgs.mkShell {
        # buildInputs are the software packages injected into your isolated terminal session.
        buildInputs = with pkgs; [
          rustToolchain   # Gives you cargo, rustc, and rust-analyzer
          openssl         # Crucial system library often needed by async Rust crates (like tokio)
          pkg-config      # Helps Rust find system libraries like OpenSSL
          sqlite
        ];

        # shellHook runs a command automatically the moment you enter the shell.
        shellHook = ''
          echo "🦀 Arch Linux + Nix: Schedust development environment loaded!"
          export RUST_BACKTRACE=1
        '';
      };
    };
}
