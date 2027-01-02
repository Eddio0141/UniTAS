{
  inputs = {
    rust-overlay = {
      url = "github:oxalica/rust-overlay";
      inputs.nixpkgs.follows = "nixpkgs";
    };
    nixpkgs.url = "github:NixOS/nixpkgs";
  };

  outputs =
    {
      nixpkgs,
      rust-overlay,
      ...
    }:
    let
      forAllSystems =
        function:
        nixpkgs.lib.genAttrs
          [
            "x86_64-linux"
          ]
          (
            system:
            function {
              inherit system;
              pkgs = (
                import nixpkgs {
                  inherit system;
                  overlays = [
                    (import rust-overlay)
                  ];
                }
              );
            }
          );

      # rust = pkgs: pkgs.rust-bin.selectLatestNightlyWith (t: t.default);
      rust = pkgs: pkgs.rust-bin.stable.latest.default;

      # the correct rust-doc command is made, no need to modify this
      rust-doc =
        pkgs:
        pkgs.writeShellApplication {
          name = "rust-doc";
          text = ''
            xdg-open "${rust pkgs}/share/doc/rust/html/index.html"
          '';
        };
    in
    {
      devShells = forAllSystems (
        { pkgs, system, ... }: {
          default = pkgs.mkShell {
            packages = with pkgs; [
              dotnet-sdk_10
              ((rust pkgs).override {
                extensions = [
                  "rust-analyzer"
                  "rust-src"
                ];
              })
              (rust-doc pkgs)
              roslyn-ls
              just
              openssl
              pkg-config
              unzip
              curl
              nushell
              ffmpeg
              xvfb-run
              zip
            ];
          };

          cross-mingw-x86_64 =
            let
              pkgs = import nixpkgs {
                inherit system;
                crossSystem = {
                  config = "x86_64-w64-mingw32";
                };
                overlays = [
                  (import rust-overlay)
                ];
              };
            in
            pkgs.mkShell {
              nativeBuildInputs = [
                pkgs.rust-bin.stable.latest.default
              ];

              depsBuildBuild = [ pkgs.wine64 ];
              buildInputs = [ pkgs.windows.pthreads ];

              CARGO_BUILD_TARGET = "x86_64-pc-windows-gnu";
              CARGO_TARGET_X86_64_PC_WINDOWS_GNU_LINKER = "${pkgs.stdenv.cc.targetPrefix}cc";
              CARGO_TARGET_X86_64_PC_WINDOWS_GNU_RUNNER = "wine64";
            };

          cross-mingw-i686 =
            let
              pkgs = import nixpkgs {
                inherit system;
                crossSystem = {
                  config = "i686-w64-mingw32";
                };
                overlays = [ (import rust-overlay) ];
              };
              wine = pkgs.pkgsBuildBuild.wineWow64Packages.stable;
            in
            pkgs.mkShell {
              nativeBuildInputs = [
                (pkgs.pkgsBuildHost.rust-bin.stable.latest.minimal.override {
                  targets = [ "i686-pc-windows-gnu" ];
                })
              ];

              depsBuildBuild = [ wine ];
              buildInputs = [
                pkgs.windows.pthreads
              ];

              CARGO_BUILD_TARGET = "i686-pc-windows-gnu";
              CARGO_TARGET_I686_PC_WINDOWS_GNU_LINKER = "${pkgs.stdenv.cc.targetPrefix}cc";
              CARGO_TARGET_I686_PC_WINDOWS_GNU_RUNNER = "wine";
              CARGO_TARGET_I686_PC_WINDOWS_GNU_RUSTFLAGS = builtins.concatStringsSep " " [
                "-C link-arg=-l:libmcfgthread.a"
                "-C link-arg=-lmingwex"
                "-C link-arg=-lmsvcrt"
                "-C link-arg=-lkernel32"
                "-C link-arg=-lntdll"
              ];
            };
        }
      );
    };
}
