# The tracing models and the ONNX Runtime the Rust binary loads at run time.
#
# The weights are the same fixed-output derivations the legacy Tracefinity build pinned
# (upstream names/md5s in that flake), fetched by sha256 and cross-checked by md5. Two models
# ship: `birefnet-general-lite` (the default, the strongest local one) and `isnet` (fast).
# `onnxruntime` is nixpkgs' CPU build; the binary loads `libonnxruntime.so` from it through
# `ORT_DYLIB_PATH`, which the wrapper in backend.nix sets.
{
  pkgs,
  ...
}:
let
  models = {
    isnet-general-use = pkgs.fetchurl {
      name = "isnet-general-use.onnx";
      url = "https://github.com/danielgatis/rembg/releases/download/v0.0.0/isnet-general-use.onnx";
      hash = "sha256-YJIOmcRUZPK6V77irQjJGaUrv4UnOelpR/u0NYwNlko=";
    };
    birefnet-general-lite = pkgs.fetchurl {
      name = "birefnet-general-lite.onnx";
      url = "https://github.com/danielgatis/rembg/releases/download/v0.0.0/BiRefNet-general-bb_swin_v1_tiny-epoch_232.onnx";
      hash = "sha256-VgACQ3b1cqVXhwpesK+x5ZYWNr704eIhMgJUZ9DwMzM=";
    };
  };
in
{
  packages.models =
    # Named after the rembg session names, which are the files' basenames the binary resolves.
    pkgs.runCommand "sporvaerk-models" { } ''
      mkdir -p $out
      cp ${models.isnet-general-use} $out/isnet-general-use.onnx
      cp ${models.birefnet-general-lite} $out/birefnet-general-lite.onnx
      chmod u+w $out/*.onnx
      cd $out
      printf '%s  %s\n' \
        "fc16ebd8b0c10d971d3513d564d01e29" "isnet-general-use.onnx" \
        "4fab47adc4ff364be1713e97b7e66334" "birefnet-general-lite.onnx" | md5sum -c -
    '';

  # The shared library the binary dlopens: `libonnxruntime.so` from nixpkgs' CPU build.
  _module.args.ortLib = "${pkgs.onnxruntime}/lib/libonnxruntime.so";
}
