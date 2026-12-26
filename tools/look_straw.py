#!/usr/bin/env python3
"""Straw for the ground of dry hills from a CC0 scan of Poly Haven (docs/LOOK.md).

Usage: python3 -I tools/look_straw.py <scans of look_scans.py> <repository>/assets/look
Prints the mean brightness (`KILNS` in src/look.rs).
"""
import sys
import numpy as np
from PIL import Image
from scipy.ndimage import gaussian_filter

D, O = sys.argv[1] + '/cc0_tex/withered_grass_', sys.argv[2] + '/straw_'
c, m, a = [np.asarray(Image.open(D + s + '.jpg').convert('RGB'), float) for s in 'cna']
# no large spots; its colour comes from the ground
c = c.mean(-1)
c = c * c.mean() / np.maximum(gaussian_filter(c, 60, mode='wrap'), 1)
c = np.repeat((132 + (c - c.mean()) * 1.1)[..., None], 3, -1)
m[..., 2] = 185 + (a[..., 0] - a[..., 0].mean()) * 0.5
for t, s, q in ((c, 'c', 72), (m, 'n', 66)):
    im = Image.fromarray(np.clip(t, 0, 255).astype(np.uint8))
    im.save(O + s + '.jpg', quality=q, subsampling=2, optimize=True)
    im.resize((im.width // 2,) * 2, Image.LANCZOS).save(f'{sys.argv[2]}/low/straw_{s}.jpg', quality=q, subsampling=2, optimize=True)
print('mean', round(float(((np.clip(c, 0, 255) / 255) ** 2)[..., 1].mean()), 4))
