#!/usr/bin/env bash
# Converts the Bandit Plus (DnR) checkpoint from Music-Source-Separation-Training to bandit.onnx.
# Usage: tools/model/convert_model.sh OUTPUT_DIR   (needs python3 with tools/model/requirements.txt installed)
set -euo pipefail
OUT="${1:-dist}"
MSST_COMMIT=629c103b1344de50521bf86881f96a1a1ee14098
REL=https://github.com/ZFTurbo/Music-Source-Separation-Training/releases/download/v.1.0.3
WORK="$(mktemp -d)"
git -C "$WORK" init -q msst
git -C "$WORK/msst" fetch -q --depth 1 https://github.com/ZFTurbo/Music-Source-Separation-Training.git "$MSST_COMMIT"
git -C "$WORK/msst" checkout -q FETCH_HEAD
curl -fsSL -o "$WORK/config.yaml" "$REL/config_dnr_bandit_bsrnn_multi_mus64.yaml"
curl -fsSL -o "$WORK/model.chpt" "$REL/model_bandit_plus_dnr_sdr_11.47.chpt"
mkdir -p "$OUT"
python3 -I "$(dirname "$0")/export_onnx.py" "$WORK/msst" "$WORK/config.yaml" "$WORK/model.chpt" "$OUT/bandit.onnx"
