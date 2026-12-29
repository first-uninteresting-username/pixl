{pkgs, ...}: {
  packages = [
    pkgs.git
    pkgs.bacon # Re-runs check/clippy/test in a terminal whenever you save.
    pkgs.tombi # TOML formatter, linter and language server (Cargo.toml).
  ];

  # Provides rustc, cargo, clippy, rustfmt and rust-analyzer.
  languages.rust.enable = true;

  git-hooks.hooks = {
    check-added-large-files.enable = true;
    check-merge-conflicts.enable = true;
    detect-private-keys.enable = true;
    # Patches need their exact whitespace: blank context lines are a single space.
    end-of-file-fixer = {
      enable = true;
      excludes = ["devenv.lock" "\\.patch$"];
    };
    trim-trailing-whitespace = {
      enable = true;
      excludes = ["\\.patch$"];
    };
    check-json.enable = true;
    check-yaml.enable = true;
    alejandra.enable = true;
    rustfmt.enable = true;
    clippy.enable = true;
    # git-hooks.nix has no built-in Tombi hooks, so define them here.
    tombi-format = {
      enable = true;
      name = "tombi format";
      entry = "${pkgs.tombi}/bin/tombi format";
      files = "\\.toml$";
    };
    tombi-lint = {
      enable = true;
      name = "tombi lint";
      entry = "${pkgs.tombi}/bin/tombi lint";
      files = "\\.toml$";
    };
  };
}
