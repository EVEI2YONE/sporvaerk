# The tracing models and the ONNX Runtime the Rust binary loads at run time.
#
# The weights are fetched from the upstream BiRefNet V2 repositories on Hugging Face
# (ZhengPeng7, MIT) by sha256 and cross-checked by md5. Two models ship: `birefnet-v2`
# (the full DINOv3-L backbone, the default) and `birefnet-v2-lite` (the DINOv3-S+ one,
# faster). `onnxruntime` is nixpkgs' CPU build; the binary loads `libonnxruntime.so` from
# it through `ORT_DYLIB_PATH`, which the wrapper in backend.nix sets.
{
  pkgs,
  ...
}:
let
  # Both V2 weights are the fp32 `onnx/model.onnx` export of the upstream repos: fp16 is
  # the same mask (fp32 vs fp16 agreed on 1048572 of 1048576 pixels) at half the bytes,
  # but it needs float16 support in the runtime's CPU kernels and the fp32 export is the
  # one the upstream README documents for ONNX.
  models = {
    birefnet-v2 = pkgs.fetchurl {
      name = "birefnet-v2.onnx";
      url = "https://huggingface.co/ZhengPeng7/BiRefNet-V2-DIS5K/resolve/main/onnx/model.onnx";
      hash = "sha256-fQ455dr5NJHwJmQkkI5qvZrhhxvKV4BFnTR+K+ppV2o=";
    };
    birefnet-v2-lite = pkgs.fetchurl {
      name = "birefnet-v2-lite.onnx";
      url = "https://huggingface.co/ZhengPeng7/BiRefNet-V2_lite-DIS5K/resolve/main/onnx/model.onnx";
      hash = "sha256-dqtxwlWNnMd/U7Y3JO3NK/ekLaju2kirxBszMtQuilI=";
    };
  };
in
{
  packages.models =
    # The files are named after the model choice the binary resolves: `<name>.onnx`.
    pkgs.runCommand "sporvaerk-models" { } ''
      mkdir -p $out
      cp ${models.birefnet-v2} $out/birefnet-v2.onnx
      cp ${models.birefnet-v2-lite} $out/birefnet-v2-lite.onnx
      chmod u+w $out/*.onnx
      cd $out
      printf '%s  %s\n' \
        "413db3a4a71aeac8306481582a081a36" "birefnet-v2.onnx" \
        "6cf58a0028a6a5678637e818298eda18" "birefnet-v2-lite.onnx" | md5sum -c -
    '';

  # The shared library the binary dlopens: `libonnxruntime.so` from nixpkgs' CPU build.
  _module.args.ortLib = "${pkgs.onnxruntime}/lib/libonnxruntime.so";
}
