{ pkgs, ... }: {
  packages = [ pkgs.pkg-config pkgs.udev pkgs.lldb ];
  languages.rust.enable = true;
  env.LLDB_EXE_PATH = "${pkgs.lldb}/bin/lldb-dap";
}
