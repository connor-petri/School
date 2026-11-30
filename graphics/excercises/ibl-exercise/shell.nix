# NixOS-only helper: macroquad's miniquad backend dlopen()s X11/GL/xkb
# libraries by bare name at runtime, which NixOS doesn't expose globally.
# `nix-shell` here puts them on LD_LIBRARY_PATH so `cargo run` finds them.
# (Harmless / unused on non-NixOS machines.)
# cargo/rustc are intentionally NOT in buildInputs: use your own rustup/cargo
# toolchain (~/.cargo). Pulling the nixpkgs Rust toolchain here forces a large,
# redundant copy from the nix store on first entry (the "copying paths" slowness).
{ pkgs ? import <nixpkgs> { } }:
pkgs.mkShell {
  LD_LIBRARY_PATH = pkgs.lib.makeLibraryPath (with pkgs; [
    libx11
    libxi
    libxcursor
    libxrandr
    libGL
    libxkbcommon
    # Wayland backend (miniquad dlopen()s these too); needed so the F key
    # can leave fullscreen, which the X11 backend cannot do.
    wayland
    libglvnd
  ]);
}
