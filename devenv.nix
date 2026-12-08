{ pkgs, ... }: {
  packages = [ pkgs.pkg-config pkgs.udev ];
  languages.rust.enable = true;
}
