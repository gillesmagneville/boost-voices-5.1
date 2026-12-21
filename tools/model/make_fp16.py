#!/usr/bin/env python3
"""Makes the fp16 variants of the separation model, next to it.

    python3 -I tools/model/make_fp16.py model/bandit.onnx

writes bandit-fp16.onnx (fp16 everywhere) and bandit-fp16-gru32.onnx (fp16
except the GRU layers, kept in fp32). Inputs and outputs stay in fp32, so the
program feeds every variant the same way. In automatic mode the program
times each variant on the graphics card and keeps the fastest one.

Needs: pip install -r tools/model/requirements-fp16.txt
"""
import sys
import warnings
from pathlib import Path

import onnx
from onnxconverter_common import float16

warnings.filterwarnings("ignore")
src = Path(sys.argv[1])
for suffix, block in (("-fp16", None), ("-fp16-gru32", ["GRU"])):
    # Reloaded each time: the converter changes the graph in place.
    model = float16.convert_float_to_float16(
        onnx.load(str(src)), keep_io_types=True, op_block_list=block
    )
    out = src.with_name(f"{src.stem}{suffix}.onnx")
    onnx.save(model, str(out))
    onnx.checker.check_model(str(out))
    print(f"{out} ({out.stat().st_size // 1_000_000} MB)")
