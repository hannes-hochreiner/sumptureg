{
  description = "Sumptureg development environment";

  inputs = {
    nixpkgs.url = "github:nixos/nixpkgs?ref=nixos-unstable";
    fenix = {
      url = "github:nix-community/fenix";
      inputs.nixpkgs.follows = "nixpkgs";
    };
    crane.url = "github:ipetkov/crane";
  };

  outputs = { self, nixpkgs, fenix, crane, ... }:
  let
    system = "x86_64-linux";
    name = "sumptureg";
    pkgs = import nixpkgs {
      inherit system;
      config.allowUnfree = true;
    };
    rustToolchain = with fenix.packages.${system}; combine [
      latest.cargo
      latest.rustc
      latest.rust-analyzer
      latest.rustfmt
      latest.clippy
      # latest.completeToolchain
      targets.wasm32-unknown-unknown.latest.rust-std
    ];
    devDeps = with pkgs; [
      rustToolchain
      wasm-pack
      nushell
      trunk
      openssl
      pkg-config
      bash # default shell for vscode terminal, required as the builder for the dev shell, and for scripts Claude may generate.
      firefox
      geckodriver
      git
      gh
      (pkgs.writeShellScriptBin "code" ''
        exec ${vscode-with-extensions.override {
          vscodeExtensions = with pkgs.vscode-extensions; [
            rust-lang.rust-analyzer
            anthropic.claude-code
            streetsidesoftware.code-spell-checker
            fill-labs.dependi
            tamasfe.even-better-toml
            bbenoist.nix
            thenuprojectcontributors.vscode-nushell-lang
          ];
        }}/bin/code --no-sandbox "$@"
      '')
    ];
    craneLib = (crane.mkLib pkgs).overrideToolchain rustToolchain;

    serverSrc = craneLib.cleanCargoSource ./.;

    # Pre-vendor all Cargo dependencies (including git deps like rustend)
    cargoVendorDir = craneLib.vendorCargoDeps { src = serverSrc; };

    # wasm-bindgen CLI at exact version required by sumptureg-app (0.2.125)
    wasmBindgenCli = pkgs.stdenv.mkDerivation {
      name = "wasm-bindgen-cli-0.2.125";
      src = pkgs.fetchurl {
        url = "https://github.com/rustwasm/wasm-bindgen/releases/download/0.2.125/wasm-bindgen-0.2.125-x86_64-unknown-linux-musl.tar.gz";
        hash = "sha256-Idge90FKClhYYaYOpK4reXDsyu0J1KTgX4vEsVmCfeo=";
      };
      dontBuild = true;
      installPhase = ''
        mkdir -p $out/bin
        tar -xzf $src --strip-components=1 -C $out/bin
        chmod +x $out/bin/wasm-bindgen $out/bin/wasm-bindgen-test-runner || true
      '';
    };

    # Step 1: build the WASM frontend with Trunk
    # Use the raw workspace source (not cleanCargoSource) so trunk can find
    # index.html, Trunk.toml, and other non-Rust assets.
    frontend = pkgs.stdenv.mkDerivation {
      name = "sumptureg-frontend";
      src = ./.;
      nativeBuildInputs = [ rustToolchain pkgs.trunk wasmBindgenCli ];
      HOME = "/tmp/trunk-home";
      # Run trunk in offline mode — trunk will use the wasm-bindgen binary from PATH
      # (provided by wasmBindgenCli above) rather than trying to download it
      TRUNK_OFFLINE = "true";
      buildPhase = ''
        # Set up offline cargo vendoring so trunk's cargo metadata works in the sandbox
        export CARGO_HOME=/tmp/cargo-home
        mkdir -p $CARGO_HOME
        cp ${cargoVendorDir}/config.toml $CARGO_HOME/config.toml
        cd crates/sumptureg-app
        trunk build --release
        cd ../..
      '';
      installPhase = "cp -r crates/sumptureg-app/dist $out";
    };

    # Step 2: build the server binary with the frontend embedded
    server = craneLib.buildPackage {
      src = serverSrc;
      pname = "sumptureg-server";
      cargoExtraArgs = "-p sumptureg-server";
      # Integration tests require Docker and a live PostgreSQL instance;
      # skip tests in the Nix sandbox where neither is available.
      doCheck = false;
      preBuild = ''
        mkdir -p crates/sumptureg-app/dist
        cp -r ${frontend}/* crates/sumptureg-app/dist/
      '';
      buildInputs = [ pkgs.openssl pkgs.postgresql.lib ];
      nativeBuildInputs = [ pkgs.pkg-config ];
      PKG_CONFIG_PATH = "${pkgs.openssl.dev}/lib/pkgconfig";
    };
  in {
    packages.${system} = {
      default = server;
      frontend = frontend;
    };

    nixosModules.default = { pkgs, lib, ... }: {
      imports = [ ./nixos-module.nix ];
      services.sumptureg.package = lib.mkDefault self.packages.${pkgs.system}.default;
    };

    devShells.${system}.default = builtins.derivation {
      inherit name;
      inherit system;
      builder = "${pkgs.bash}/bin/bash";
      __structuredAttrs = true;

      shellHook = ''
        export PATH="${pkgs.lib.makeBinPath devDeps}:$PATH"
        export OPENSSL_DEV=${pkgs.openssl.dev}
        export PKG_CONFIG_PATH="${pkgs.openssl.dev}/lib/pkgconfig"
        export LD_LIBRARY_PATH="${pkgs.lib.makeLibraryPath [pkgs.openssl]}:$LD_LIBRARY_PATH"
        export name="${name}"
        export SHELL="${pkgs.nushell}/bin/nu"
        exec nu -e "source start.nu"
      '';
    };
  };
}
