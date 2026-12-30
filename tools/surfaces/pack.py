"""Writes the baked surfaces as pictures for the page:  pack.py desk|case FOLDER"""
import os, subprocess, sys, tempfile
from common import *
name, to = sys.argv[1:3]; d = np.load(f"{BAKED}{name}.npz"); col, slope, third = (d[k].astype(np.float32) for k in ("col", "slope", "rough")); STEEP = 1.5
srgb = lambda c: np.where(c <= .0031308, c * 12.92, 1.055 * np.clip(c, 1e-6, None) ** (1 / 2.4) - .055)
r = np.random.default_rng(5); byte = lambda a: np.clip(a * 255 + r.uniform(-.0, 1., a.shape), 0, 255).astype(np.uint8)
def write(a, file, q, more):
    with tempfile.NamedTemporaryFile(suffix=".png") as t: Image.fromarray(byte(a)).save(t.name, compress_level=1); subprocess.run(["avifenc", "-q", str(q), "-s", "5", "-y", "444", "-d", "8", "-j", "8", *more, t.name, file], check=True, stdout=subprocess.DEVNULL)
    print(file.split("/")[-1], a.shape[1], a.shape[0], os.path.getsize(file))
s = np.sign(slope) * np.sqrt(np.clip(np.abs(slope) / STEEP, 0, 1)); fine = np.dstack([s * .5 + .5, third])
write(srgb(col), f"{to}/{name}-color.avif", {"desk": 50, "case": 62}[name], ["--cicp", "1/13/1"])
write(fine, f"{to}/{name}-fine.avif", {"desk": 30, "case": 52}[name], ["--cicp", "1/13/0", "-r", "full"])
if name == "desk": print("DESK in light.ts:", (col.mean((0, 1))).round(4).tolist())
