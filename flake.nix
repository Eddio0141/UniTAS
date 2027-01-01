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
            function (
              import nixpkgs {
                inherit system;
                overlays = [
                  (import rust-overlay)
                ];
              }
            )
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
      devShells = forAllSystems (pkgs: {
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
      });
    };
}
