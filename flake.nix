{
  description = "Bloodclaat: Rust to Blood translator, written in Blood";
  inputs.nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";
  outputs = { nixpkgs, ... }:
    let pkgs = nixpkgs.legacyPackages.x86_64-linux; in {
      # Blood itself comes from ~/.blood. It needs clang, and lld because GNU ld
      # rejects the TLS symbols in Blood's std archive.
      devShells.x86_64-linux.default = pkgs.mkShell {
        packages = [ pkgs.clang pkgs.lld pkgs.zstd ];
        shellHook = ''
          export PATH="$HOME/.blood/bin:$PATH" BLOOD_CC=${pkgs.clang}/bin/clang
        '';
      };
    };
}
