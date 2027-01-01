"""Check STL files for printing and render a preview picture.

    uv run python tools/check_stl.py exports/part.stl [more.stl ...] [--png out.png]

Reports size, contact area with the plate, and downward faces steeper than
about 45 degrees (they may need supports). Assumes the STL is in print position.
"""

import argparse
import re
from pathlib import Path

import numpy as np
from PIL import Image


def load(path):
    data = Path(path).read_bytes()
    if data[:5] == b"solid" and b"vertex" in data[:1000]:
        found = re.findall(rb"vertex\s+(\S+)\s+(\S+)\s+(\S+)", data)
        return np.array(found, dtype=float).reshape(-1, 3, 3)
    count = int.from_bytes(data[80:84], "little")
    kind = np.dtype([("f", "<f4", (4, 3)), ("a", "<u2")])
    return np.frombuffer(data[84:84 + 50 * count], dtype=kind)["f"][:, 1:].astype(float)


def report(path, tri):
    tri = tri - [0, 0, tri[..., 2].min()]
    cross = np.cross(tri[:, 1] - tri[:, 0], tri[:, 2] - tri[:, 0])
    area = np.linalg.norm(cross, axis=1) / 2
    nz = cross[:, 2] / (2 * area + 1e-12)
    z = tri[..., 2].mean(1)
    size = np.ptp(tri.reshape(-1, 3), axis=0)
    steep = (nz < -0.75) & (z > 0.05)
    where = f" at Z {z[steep].min():.1f}-{z[steep].max():.1f}" if steep.any() else ""
    print(f"{Path(path).name}: {size[0]:.1f} x {size[1]:.1f} x {size[2]:.1f} mm, "
          f"plate contact {area[(nz < -0.99) & (z < 0.05)].sum():.0f} mm2, "
          f"steep overhang {area[steep].sum():.1f} mm2{where}")


def render(tri, azimuth, elevation, width=500, height=500):
    a, e = np.radians([azimuth, elevation])
    d = np.array([np.cos(e) * np.cos(a), np.cos(e) * np.sin(a), np.sin(e)])
    r = np.array([-np.sin(a), np.cos(a), 0])
    u = np.cross(d, r)
    p = np.stack([tri @ r, tri @ u, tri @ d], -1)
    lo, hi = p.reshape(-1, 3).min(0), p.reshape(-1, 3).max(0)
    scale = min((width - 20) / (hi[0] - lo[0]), (height - 20) / (hi[1] - lo[1]))
    xs = 10 + (p[..., 0] - lo[0]) * scale
    ys = height - 10 - (p[..., 1] - lo[1]) * scale
    normal = np.cross(tri[:, 1] - tri[:, 0], tri[:, 2] - tri[:, 0])
    normal /= np.linalg.norm(normal, axis=1, keepdims=True) + 1e-12
    shade = 0.3 + 0.7 * np.clip(normal @ (d * 0.7 + r * 0.3 + u * 0.6), 0, 1)
    depth = np.full((height, width), -1e9)
    image = np.full((height, width, 3), 255.0)
    for x, y, z, c in zip(xs, ys, p[..., 2], shade):
        x0, x1 = max(int(x.min()), 0), min(int(x.max()) + 2, width)
        y0, y1 = max(int(y.min()), 0), min(int(y.max()) + 2, height)
        det = (y[1] - y[2]) * (x[0] - x[2]) + (x[2] - x[1]) * (y[0] - y[2])
        if abs(det) < 1e-9:
            continue
        gx, gy = np.meshgrid(np.arange(x0, x1), np.arange(y0, y1))
        k0 = ((y[1] - y[2]) * (gx - x[2]) + (x[2] - x[1]) * (gy - y[2])) / det
        k1 = ((y[2] - y[0]) * (gx - x[2]) + (x[0] - x[2]) * (gy - y[2])) / det
        k2 = 1 - k0 - k1
        zz = k0 * z[0] + k1 * z[1] + k2 * z[2]
        area = depth[y0:y1, x0:x1]
        hit = (k0 >= -1e-6) & (k1 >= -1e-6) & (k2 >= -1e-6) & (zz > area)
        area[hit] = zz[hit]
        image[y0:y1, x0:x1][hit] = np.array([255, 165, 40]) * c
    return image.astype("uint8")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("stl", nargs="+")
    parser.add_argument("--png", help="save front and back previews, one row per file")
    args = parser.parse_args()
    rows = []
    for name in args.stl:
        mesh = load(name)
        report(name, mesh)
        if args.png:
            rows.append(np.hstack([render(mesh, -35, 25), render(mesh, 145, 25)]))
    if args.png:
        Image.fromarray(np.vstack(rows)).save(args.png)
        print("Saved", args.png)
