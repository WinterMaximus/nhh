{
  description = "Rust dev flake";
  inputs = {
    nixpkgs.url = "nixpkgs/nixos-unstable";
    fenix = {
      url = "github:nix-community/fenix";
      inputs.nixpkgs.follows = "nixpkgs";
    };
  };
  outputs = {
    nixpkgs,
    fenix,
    ...
  }: let
    system = "x86_64-linux";
    pkgs = nixpkgs.legacyPackages.${system};
    nightly = false;
    rustToolchain =
      if nightly
      then fenix.packages.${system}.complete.toolchain
      else fenix.packages.${system}.stable.toolchain;
    rust = pkgs.makeRustPlatform {
      cargo = rustToolchain;
      rustc = rustToolchain;
    };

    cargoToml = (fromTOML (builtins.readFile ./Cargo.toml)).package;
    pname = cargoToml.name;
    version = cargoToml.version;
    src = ./.;
    cargoLock = {
      lockFile = ./Cargo.lock;
      outputHashes = {
        # For git deps in Cargo.toml
        # "somecrate-0.1.0" = lib.fakeHash;
      };
    };
    default = pkgs.rustPlatform.buildRustPackage {
      inherit pname version src cargoLock;
      buildInputs = [
        # Additional build deps for linux
      ];
    };

    linux-debug = rust.buildRustPackage {
      inherit pname version src cargoLock;
      buildInputs = [
        # Additional build deps for linux
      ];
    };

    winPkgs = pkgs.pkgsCross.mingwW64;
    windows = winPkgs.rustPlatform.buildRustPackage {
      # Will not use nightly
      inherit pname version src cargoLock;
      buildInputs = [
        # Additional build deps for windows
      ];
    };
  in {
    packages.${system} = {
      default = default;
      linux = linux-debug;
      windows = windows;
    };

    devShells.${system}.default = pkgs.mkShell {
      packages = with pkgs; [
        rustToolchain
        pkg-config
        openssl
        (pkgs.writeShellScriptBin "run" "cargo run") # For debug
        (pkgs.writeShellScriptBin "build" "nix build .#linux")
        (pkgs.writeShellScriptBin "build-win" "nix build .#windows")
        (pkgs.writeShellScriptBin "nix-run" "nix run .#linux")

        (pkgs.writeShellScriptBin "cln" ''
          cargo clean
          rm -f result
          cargo check
        '')
        (pkgs.writeShellScriptBin "test" "cargo test")
        (pkgs.writeShellScriptBin "check" "cargo check")
        (pkgs.writeShellScriptBin "bench" "cargo bench")
        (pkgs.writeShellScriptBin "upd" "cargo update")
        (pkgs.writeShellScriptBin "fmt" "cargo fmt")
        (pkgs.writeShellScriptBin "pkg" "cargo package")
        (pkgs.writeShellScriptBin "publish" "cargo publish")
        (pkgs.writeShellScriptBin "doc" "cargo doc")
        (pkgs.writeShellScriptBin "lint" "cargo clippy")
        (pkgs.writeShellScriptBin "login" "cargo login")
        (pkgs.writeShellScriptBin "logout" "cargo logout")
      ];
      env.RUST_SRC_PATH = "${pkgs.rustPlatform.rustLibSrc}";
      env.NHH_DEVSHELLS_DIR = "~/nixconf/devshells/scripts";
      env.NHH_NIXOS_DIR = "~/nixconf";
      shellHook = ''
        cargo check
        echo "Entering rust environment. Using:"
        rustc --version
      '';
    };
  };
}
