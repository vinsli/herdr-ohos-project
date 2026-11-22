#!/usr/bin/env python3
"""Check a kitty-graphics image on the device against its source pixels.

The reference image is 120x66 RGBA: 8 blocks of 15x33 device px per row, two
rows, transmitted over the kitty graphics protocol and placed with `c=8,r=2`,
which is exactly one terminal cell (15x33 device px at DPR 1.8) per block, so
the texture is displayed 1:1 and every block is flat:

    row 0 (opaque): red, green, blue, white, black, yellow, cyan, magenta
    row 1 (alpha):  red@128, green@128, blue@128, white@128, black@128,
                    fully transparent, white@64, white@192

Usage:
    scripts/check-kitty-image-pixels.py shot.jpeg [--markdown] [-t 3]
    scripts/check-kitty-image-pixels.py shot.jpeg --z-order

`--z-order` looks at every blob instead: it counts ink inside the black block
(column 4, row 0), where any bright pixel can only be text. With z=-1 the text
must survive, with z=0 it must be covered.

Samples are the median of a 9x9 patch at each block centre, so JPEG ringing at
the block seams cannot move a value. The background for the alpha model is
sampled from the same screenshot, just left of the image.

Two alpha models are printed, so the doc can quote which one holds:
  straight      out = a*src + (1-a)*bg
  premultiplied out = a*(a*src) + (1-a)*bg   (the sprite would look darker)
"""

import argparse
import sys

import numpy as np
from PIL import Image

CELL_W, CELL_H = 15, 33
COLS, ROWS = 8, 2
IMAGE_W, IMAGE_H = COLS * CELL_W, ROWS * CELL_H

SOURCE = {
    (0, 0): ("red", (255, 0, 0, 255)),
    (1, 0): ("green", (0, 255, 0, 255)),
    (2, 0): ("blue", (0, 0, 255, 255)),
    (3, 0): ("white", (255, 255, 255, 255)),
    (4, 0): ("black", (0, 0, 0, 255)),
    (5, 0): ("yellow", (255, 255, 0, 255)),
    (6, 0): ("cyan", (0, 255, 255, 255)),
    (7, 0): ("magenta", (255, 0, 255, 255)),
    (0, 1): ("red a=128", (255, 0, 0, 128)),
    (1, 1): ("green a=128", (0, 255, 0, 128)),
    (2, 1): ("blue a=128", (0, 0, 255, 128)),
    (3, 1): ("white a=128", (255, 255, 255, 128)),
    (4, 1): ("black a=128", (0, 0, 0, 128)),
    (5, 1): ("transparent", (0, 0, 0, 0)),
    (6, 1): ("white a=64", (255, 255, 255, 64)),
    (7, 1): ("white a=192", (255, 255, 255, 192)),
}


def find_blobs(pixels, min_height=40, min_width=100):
    """Horizontal bands of saturated pixels, top to bottom.

    Returns (left, top, right, bottom) per band, restricted to the widest
    horizontal cluster so sidebar glyphs do not merge with the image.
    """
    a = pixels.astype(int)
    sat = (a.max(axis=2) - a.min(axis=2)) > 60
    ys0, xs0 = np.nonzero(sat)
    if ys0.size == 0:
        raise SystemExit("FAIL: no saturated pixels - is the image drawn at all?")
    # Pick the widest horizontal cluster first: the image is 120 px of saturated
    # colour, the sidebar glyphs are a few px, and they can share rows.
    columns = np.unique(xs0)
    best = None
    run_start = run_prev = columns[0]
    for x in columns[1:]:
        if x - run_prev > 40:
            if best is None or run_prev - run_start > best[1] - best[0]:
                best = (run_start, run_prev)
            run_start = x
        run_prev = x
    if best is None or run_prev - run_start > best[1] - best[0]:
        best = (run_start, run_prev)
    keep = (xs0 >= best[0]) & (xs0 <= best[1])
    ys, xs = ys0[keep], xs0[keep]
    order = np.argsort(ys)
    bands, start, prev, members = [], None, None, []
    for i in order:
        if prev is not None and ys[i] - prev > 3:
            bands.append((start, prev, np.array(members)))
            members = []
            start = ys[i]
        if prev is None:
            start = ys[i]
        prev = ys[i]
        members.append(i)
    bands.append((start, prev, np.array(members)))
    out = []
    for top, bottom, idx in bands:
        if bottom - top < min_height:
            continue
        bx = xs[idx]
        left, right = int(bx.min()), int(bx.max())
        if right - left < min_width:
            continue
        out.append((left, int(top), right, int(bottom)))
    return out


def patch_median(pixels, cx, cy, hw=CELL_W // 2 - 3, hh=CELL_H // 2 - 6):
    """Median of the flat interior of a block (never touches the seams)."""
    p = pixels[cy - hh: cy + hh + 1, cx - hw: cx + hw + 1].reshape(-1, 3)
    return np.median(p, axis=0)


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("shot")
    ap.add_argument("--markdown", action="store_true")
    ap.add_argument("-t", "--tolerance", type=int, default=8,
                    help="opaque tolerance; 8 because snapshot_display only writes "
                         "JPEG (4:2:0), whose chroma loss moves saturated primaries a few units")
    ap.add_argument("--alpha-tolerance", type=int, default=8)
    ap.add_argument("--blob", type=int, default=0)
    ap.add_argument("--z-order", action="store_true")
    args = ap.parse_args()

    img = np.asarray(Image.open(args.shot).convert("RGB"))
    bands = find_blobs(img)
    if not bands:
        raise SystemExit("FAIL: no image blob found")
    print("blobs (left, top, right, bottom):", bands)

    if args.z_order:
        # Ink inside the black block (col 4, row 0): only text can be bright there.
        for n, (left, top, right, bottom) in enumerate(bands):
            cx = left + 4 * CELL_W + CELL_W // 2 + 2
            cy = top + CELL_H // 2 + 2
            cell = img[cy - CELL_H // 2 + 2: cy + CELL_H // 2 - 2,
                       cx - CELL_W // 2 + 2: cx + CELL_W // 2 - 2].astype(int)
            lum = cell.max(axis=2)
            ink = int((lum > 80).sum())
            print(f"blob {n}: black-cell ink px (>80 luminance) = {ink} of {cell.shape[0] * cell.shape[1]},"
                  f" 99th pct luminance = {int(np.percentile(lum, 99))}")
        return 0

    left, top, right, bottom = bands[args.blob]
    print(f"blob {args.blob}: saturated bbox {left}..{right} x {top}..{bottom}"
          f" (image is {IMAGE_W}x{IMAGE_H} device px)")
    # 1:1 image: its device rect starts at the first saturated column/row of the
    # opaque row; JPEG bleed makes the bbox up to 2 px wide, so snap to the cell.
    origin_x = left - 1
    origin_y = top - 2
    bgpatch = img[origin_y + CELL_H: origin_y + CELL_H * 2,
                  max(0, origin_x - 45):origin_x - 15]
    bg = np.median(bgpatch.reshape(-1, 3), axis=0)
    print(f"image rect origin ({origin_x}, {origin_y}); 8 cells of {CELL_W}x{CELL_H} px")
    print(f"background (left of the image, alpha row): {tuple(int(v) for v in bg)}")

    rows, worst = [], -1
    for (sx, sy), (label, rgba) in sorted(SOURCE.items(), key=lambda kv: (kv[0][1], kv[0][0])):
        cx = origin_x + sx * CELL_W + CELL_W // 2
        cy = origin_y + sy * CELL_H + CELL_H // 2
        meas = patch_median(img, cx, cy)
        r, g, b, a = rgba
        alpha = a / 255.0
        straight = alpha * np.array([r, g, b]) + (1 - alpha) * bg
        premul = alpha * np.array([r * alpha, g * alpha, b * alpha]) + (1 - alpha) * bg
        if a == 255:
            exp, tol, model = np.array([r, g, b], float), args.tolerance, "opaque"
        elif a == 0:
            exp, tol, model = bg, args.alpha_tolerance, "transparent"
        else:
            exp, tol, model = straight, args.alpha_tolerance, "straight"
        diff = np.abs(meas - exp).max()
        worst = max(worst, diff)
        rows.append((label, (cx, cy), tuple(int(v) for v in meas),
                     tuple(int(round(v)) for v in exp), diff, tol, model,
                     tuple(int(round(v)) for v in premul)))

    if args.markdown:
        print("\n| block | sample px | measured | expected | max diff | tol | model | premultiplied would be |")
        print("| --- | --- | --- | --- | --- | --- | --- | --- |")
        for label, (cx, cy), meas, exp, diff, tol, model, pm in rows:
            flag = "" if diff <= tol else " **FAIL**"
            print(f"| {label} | ({cx}, {cy}) | {meas} | {exp} | {int(diff)}{flag} | {tol} | {model} | {pm} |")
    else:
        for label, (cx, cy), meas, exp, diff, tol, model, pm in rows:
            flag = "" if diff <= tol else "FAIL"
            print(f"{label:14s} @({cx},{cy}) measured={meas} expected={exp} diff={int(diff)} tol={tol} {model} premul_would_be={pm} {flag}")

    fails = [r[0] for r in rows if r[4] > r[5]]
    print(f"\nworst channel error: {int(worst)} sRGB (tolerance {args.tolerance} opaque / {args.alpha_tolerance} alpha)")
    if fails:
        print("FAIL: " + ", ".join(fails))
        return 1
    print("PASS: all 16 blocks within tolerance")
    return 0


if __name__ == "__main__":
    sys.exit(main())
