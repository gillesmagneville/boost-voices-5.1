import sys, types, os, time, torch, yaml, numpy as np, onnxruntime as ort
torch.jit.script = lambda m, *a, **k: m
sys.path.insert(0, sys.argv[1])
for name in ["models", "models.bandit", "models.bandit.core"]:
    m = types.ModuleType(name); m.__path__ = [os.path.join(sys.argv[1], *name.split("."))]; sys.modules[name] = m
from ml_collections import ConfigDict
from models.bandit.core.model import MultiMaskMultiSourceBandSplitRNNSimple
cfg = ConfigDict(yaml.load(open(sys.argv[2]), Loader=yaml.FullLoader))
model = MultiMaskMultiSourceBandSplitRNNSimple(**cfg.model)
sd = torch.load(sys.argv[3], map_location="cpu", weights_only=False)
model.load_state_dict(sd.get("state_dict", sd)); model.eval()
torch.manual_seed(0)
n = 264600; t = torch.arange(n) / 44100
import soundfile as sf
sp = torch.from_numpy(sf.read(sys.argv[5], dtype="float32")[0][:n])
x = (sp + 0.05 * torch.randn(n) + 0.15 * torch.sin(2 * np.pi * 110 * t) + 0.1 * torch.sin(2 * np.pi * 330 * t))[None, None].float()
with torch.no_grad():
    t0 = time.time(); ref = model(x)[0, :, 0].numpy(); t1 = time.time()  # stems, samples
win = torch.hann_window(2048)
X = torch.stft(x[0], 2048, 512, 2048, win, center=True, pad_mode="constant", normalized=True, return_complex=True)
spec = torch.view_as_real(X)[None].numpy().astype(np.float32)  # 1,1,F,T,2
sess = ort.InferenceSession(sys.argv[4], providers=["CPUExecutionProvider"])
t2 = time.time(); out = sess.run(None, {"spec": spec})[0]; t3 = time.time()  # 1,S,1,F,T,2
for i, s in enumerate(["speech", "music", "effects"]):
    S = torch.view_as_complex(torch.from_numpy(out[0, i, 0]).contiguous())
    y = torch.istft(S, 2048, 512, 2048, win, center=True, normalized=True, length=n).numpy()
    err = np.abs(y - ref[i]).max(); rel = 20 * np.log10(np.sqrt(np.mean((y - ref[i])**2)) / np.sqrt(np.mean(ref[i]**2)) + 1e-12)
    print(f"{s}: ecart max {err:.2e}, erreur relative {rel:.1f} dB, rms {np.sqrt(np.mean(ref[i]**2)):.3f}")
print(f"torch {t1-t0:.1f}s, onnx {t3-t2:.1f}s pour 6 s d'audio (CPU)")
