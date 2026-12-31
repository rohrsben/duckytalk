{ pkgs, ... }: {
  packages = [ pkgs.pkg-config pkgs.udev pkgs.lldb ];
  languages.rust.enable = true;
}
