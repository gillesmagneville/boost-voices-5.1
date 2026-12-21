# Converts the Bandit Plus checkpoint (Music-Source-Separation-Training) to ONNX.
# The complex-valued parts of the network are rewritten with real tensors; the
# exported graph takes a spectrogram (B, 1, 1025, T, re/im) and returns the
# three masked spectrograms (B, speech/music/effects, 1, 1025, T, re/im).
# Usage: export_onnx.py MSST_REPO CONFIG.yaml CHECKPOINT.chpt OUTPUT.onnx
import sys, types, torch, yaml
torch.jit.script = lambda m, *a, **k: m
import torch.nn.functional as F
sys.path.insert(0, sys.argv[1])  # msst repo
from ml_collections import ConfigDict
import os
for name in ["models", "models.bandit", "models.bandit.core"]:
    m = types.ModuleType(name); m.__path__ = [os.path.join(sys.argv[1], *name.split("."))]; sys.modules[name] = m
from models.bandit.core.model import MultiMaskMultiSourceBandSplitRNNSimple
from models.bandit.core.model.bsrnn import bandsplit, maskestim

cfg = ConfigDict(yaml.load(open(sys.argv[2]), Loader=yaml.FullLoader))
model = MultiMaskMultiSourceBandSplitRNNSimple(**cfg.model)
sd = torch.load(sys.argv[3], map_location="cpu", weights_only=False)
if "state_dict" in sd: sd = sd["state_dict"]
model.load_state_dict(sd); model.float().eval()

# --- real-valued patches ---
def bs_forward(self, xr):  # xr: (B,C,F,T,2)
    xr = xr.permute(0, 3, 1, 4, 2)  # B,T,C,2,F
    b, t, c, ri, _ = xr.shape
    zs = []
    for i, nfm in enumerate(self.norm_fc_modules):
        fs, fe = self.band_specs[i]
        xb = xr[..., fs:fe].reshape(b, t, c, -1)
        zs.append(nfm(xb.contiguous()))
    return torch.stack(zs, dim=1)
bandsplit.BandSplitModule.forward = bs_forward

def ro(self, mb):
    b, t, _ = mb.shape
    mb = mb.reshape(b, t, self.in_channel, self.bandwidth, 2)
    return mb.permute(0, 2, 3, 1, 4)  # B,C,bw,T,2
maskestim.NormMLP.reshape_output = ro

def om_forward(self, q, cond=None):
    ml = self.compute_masks(q)
    tot = None
    for im, m in enumerate(ml):
        fs, fe = self.band_specs[im]
        if self.use_freq_weights:
            m = m * self.get_buffer(f"freq_weights/{im}")[:, None, None]
        m = F.pad(m, (0, 0, 0, 0, fs, self.n_freq - fe))
        tot = m if tot is None else tot + m
    return tot
maskestim.OverlappingMaskEstimationModule.forward = om_forward

class Net(torch.nn.Module):
    def __init__(self, core):
        super().__init__(); self.core = core
    def forward(self, xr):  # (B,C,F,T,2) -> (B,S,C,F,T,2)
        b, c, f, t, _ = xr.shape
        x = xr.reshape(-1, 1, f, t, 2)
        q = self.core.tf_model(self.core.band_split(x))
        outs = []
        for stem, mem in self.core.mask_estim.items():
            m = mem(q)
            xr_, xi = x[..., 0], x[..., 1]; mr, mi = m[..., 0], m[..., 1]
            s = torch.stack([xr_ * mr - xi * mi, xr_ * mi + xi * mr], -1)
            outs.append(s.reshape(b, c, f, t, 2))
        return torch.stack(outs, 1)

net = Net(model.bsrnn).eval()
T = 517  # frames for 264600 samples, hop 512, center
dummy = torch.randn(1, 1, 1025, T, 2)
# Static shapes (batch 1, T 517): the app always feeds full chunks. A dynamic
# export adds ~4400 shape-computation nodes (Shape/Gather/Concat...) that ONNX
# Runtime runs on the CPU between GPU kernels; static shapes plus onnxsim
# constant-fold them away (11715 -> ~3350 nodes).
import os, tempfile, onnx, onnxsim
tmp = tempfile.mkdtemp()
raw = os.path.join(tmp, "raw.onnx")
with torch.no_grad():
    torch.onnx.export(net, (dummy,), raw, input_names=["spec"], output_names=["stems"],
                      opset_version=17, dynamo=False)
simple, ok = onnxsim.simplify(onnx.load(raw))
if not ok:
    sys.exit("onnxsim could not validate the simplified model")
onnx.save(simple, sys.argv[4])
print("exported", sys.argv[4], len(simple.graph.node), "nodes")
