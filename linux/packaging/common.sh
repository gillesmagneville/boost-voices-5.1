# Shared by build-deb.sh and build-appimage.sh (sourced, not run).
#
# Fetches the two large binary parts that are not in the repository:
#   - the separation model bandit.onnx and its fp16 variants (published in a GitHub release of this
#     repository by the CI "model" job, with its SHA-256; while that release
#     cannot be reached, from the same release of the former
#     boost-voices-5.1-linux repository);
#   - ONNX Runtime 1.23.2 with CUDA 12 (official onnxruntime-gpu wheel from
#     PyPI, checked against the SHA-256 published by PyPI). Version 1.23 is
#     the last one built for CUDA 12, which still supports GTX 10xx (Pascal)
#     cards.

ORT_GPU_VERSION="${ORT_GPU_VERSION:-1.23.2}"
MODEL_RELEASE="${MODEL_RELEASE:-model-bandit-plus-v3}"
REPO_URL="https://github.com/gillesmagneville/boost-voices-5.1"
# Where the model release is looked for, in this order.
MODEL_REPOS="${MODEL_REPOS:-$REPO_URL https://github.com/gillesmagneville/boost-voices-5.1-linux}"
CACHE_DIR="${BOOST_VOICES_CACHE:-$HOME/.cache/boost-voices-build}"

# get_model DEST_FILE: the model file of the same name (bandit.onnx,
# bandit-fp16.onnx or bandit-fp16-gru32.onnx): from BANDIT_ONNX's folder,
# from model/, from the build cache, else downloaded from the model release.
get_model() {
    local dest="$1"
    local name
    name="$(basename "$dest")"
    if [ -n "${BANDIT_ONNX:-}" ] && [ -f "$(dirname "$BANDIT_ONNX")/$name" ]; then
        if [ "$name" = bandit.onnx ]; then
            cp "$BANDIT_ONNX" "$dest"
        else
            cp "$(dirname "$BANDIT_ONNX")/$name" "$dest"
        fi
        return 0
    fi
    if [ -f "$PROJECT_DIR/model/$name" ]; then
        cp "$PROJECT_DIR/model/$name" "$dest"; return 0
    fi
    mkdir -p "$CACHE_DIR"
    local cached="$CACHE_DIR/${name%.onnx}-$MODEL_RELEASE.onnx"
    if [ ! -f "$cached" ]; then
        echo ">>> Downloading the separation model $name ($MODEL_RELEASE, 75 to 150 MB)..."
        local repo base="" ok=false
        for repo in $MODEL_REPOS; do
            base="$repo/releases/download/$MODEL_RELEASE"
            if curl -fL --retry 3 -o "$cached.part" "$base/$name" \
                && curl -fsSL --retry 3 -o "$cached.sha256" "$base/$name.sha256"; then
                ok=true; break
            fi
            rm -f "$cached.part" "$cached.sha256"
        done
        if [ "$ok" != true ]; then
            echo "Error: the model $name could not be downloaded (release $MODEL_RELEASE of $MODEL_REPOS)." >&2
            echo "Either put it in linux/model/$name, or make it yourself: tools/model/convert_model.sh linux/model" >&2
            echo "(bandit.onnx, needs PyTorch), then python3 -I tools/model/make_fp16.py linux/model/bandit.onnx (fp16 variants)." >&2
            return 1
        fi
        if [ "$(cut -d' ' -f1 < "$cached.sha256")" != "$(sha256sum "$cached.part" | cut -d' ' -f1)" ]; then
            rm -f "$cached.part"
            echo "Error: the checksum of the downloaded model $name does not match." >&2
            return 1
        fi
        mv "$cached.part" "$cached"
    fi
    cp "$cached" "$dest"
}

# get_models DEST_DIR: the fp32 model (required) and its fp16 variants
# (optional: without them the program simply computes in fp32).
get_models() {
    local dir="$1"
    get_model "$dir/bandit.onnx"
    local v
    for v in bandit-fp16.onnx bandit-fp16-gru32.onnx; do
        get_model "$dir/$v" || echo "Warning: $v missing - the package will only compute in fp32." >&2
    done
}

# get_ort DEST_DIR: libonnxruntime.so.* and the CUDA provider libraries.
get_ort() {
    local dest="$1"
    mkdir -p "$CACHE_DIR"
    local wheel_dir="$CACHE_DIR/onnxruntime-gpu-$ORT_GPU_VERSION"
    if [ ! -d "$wheel_dir/onnxruntime" ]; then
        echo ">>> Downloading ONNX Runtime $ORT_GPU_VERSION (CUDA 12, about 250 MB)..."
        local info url sha
        info="$(curl -fsSL --retry 5 "https://pypi.org/pypi/onnxruntime-gpu/$ORT_GPU_VERSION/json")" || {
            echo "Error: PyPI could not be reached." >&2; return 1; }
        read -r url sha < <(printf '%s' "$info" | python3 -c '
import json, sys
for f in json.load(sys.stdin)["urls"]:
    n = f["filename"]
    if n.endswith(".whl") and "manylinux" in n and "x86_64" in n:
        print(f["url"], f["digests"]["sha256"]); break')
        if [ -z "${url:-}" ]; then
            echo "Error: no Linux x86_64 wheel of onnxruntime-gpu $ORT_GPU_VERSION on PyPI." >&2; return 1
        fi
        curl -fL --retry 3 -o "$CACHE_DIR/ort.whl" "$url"
        if [ "$(sha256sum "$CACHE_DIR/ort.whl" | cut -d' ' -f1)" != "$sha" ]; then
            rm -f "$CACHE_DIR/ort.whl"
            echo "Error: the checksum of the ONNX Runtime wheel does not match PyPI's." >&2; return 1
        fi
        rm -rf "$wheel_dir"; mkdir -p "$wheel_dir"
        python3 -c 'import sys, zipfile; zipfile.ZipFile(sys.argv[1]).extractall(sys.argv[2])' "$CACHE_DIR/ort.whl" "$wheel_dir"
        rm -f "$CACHE_DIR/ort.whl"
    fi
    mkdir -p "$dest"
    cp "$wheel_dir"/onnxruntime/capi/libonnxruntime.so.* "$dest/"
    cp "$wheel_dir"/onnxruntime/capi/libonnxruntime_providers_shared.so \
       "$wheel_dir"/onnxruntime/capi/libonnxruntime_providers_cuda.so "$dest/"
}

# build_binary VERSION: release build of the program with that version.
build_binary() {
    echo ">>> Compiling (cargo build --release)..."
    (cd "$PROJECT_DIR" && BOOST_VOICES_VERSION="$1" cargo build --release --locked)
}
