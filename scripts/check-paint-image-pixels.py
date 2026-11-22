#!/usr/bin/env python3
"""Compare the capability page's `05 image (paint_image)` pixels against
expected colours.

The probe paints a 40x40 test image (see `swatch_image()` in
`probe/src/lib.rs`) whose byte layout and expected device pixels are fixed:

    TL red | TR green
    BL blue| BR white         1px white border
    alpha probe  (30,30)..(38,38) half-transparent red -> 0.5*red + 0.5*page bg
    hole probe   (4,26)..(12,34)  fully transparent     -> the page bg itself

Usage:
    scripts/check-paint-image-pixels.py capability-page.jpeg [-t 3] [--markdown]

The image is located by colour-hunting its green quadrant, so the script does
not need the window geometry. The alpha probes are checked against the page
background sampled from the same screenshot just left of the image, because a
sprite cannot blend with its own texels: only the destination frame buffer can
be the backdrop.
"""

import argparse
import sys

import numpy as np
from PIL import Image

# (name, x, y, expected rgb) in source pixels of the 40x40 test image.
# `None` means "derive from the measured page background".
# Fields: name, source x, source y, expected rgb (None = derive from the
# measured page background), sampling radius in screenshot pixels, tolerance.
# The alpha probes are only 8 source pixels (about 15 device pixels) wide next
# to pure white, and `snapshot_display` can only write JPEG (4:2:0 chroma
# subsampling), which crushes their chroma; their tolerance is therefore wider
# than the quadrants', where the tolerance is the ±3 the task asks for.
SAMPLES = [
    ("top-left red", 10, 10, (255, 0, 0), 4, 3),
    ("top-right green", 30, 10, (0, 255, 0), 4, 3),
    ("bottom-left blue", 16, 37, (0, 0, 255), 4, 3),
    ("bottom-right white", 25, 25, (255, 255, 255), 4, 3),
    ("alpha 0.5 red over background", 34, 34, None, 3, 8),
    ("transparent hole -> background", 8, 30, None, 3, 8),
]

SOURCE_SIDE = 40
QUADRANT = SOURCE_SIDE // 2


def locate(pixels):
    """Return (left, top, scale) of the test image in screenshot pixels."""
    green = (pixels[:, :, 1] > 200) & (pixels[:, :, 0] < 70) & (pixels[:, :, 2] < 70)
    ys, xs = np.nonzero(green)
    if ys.size == 0:
        raise SystemExit("FAIL: no green quadrant found - is paint_image drawing anything?")
    # The green quadrant spans source x QUADRANT..SOURCE_SIDE, y 0..QUADRANT.
    scale = (xs.max() - xs.min() + 1) / float(QUADRANT)
    left = xs.min() - QUADRANT * scale
    top = ys.min()
    return left, top, scale


def sample(pixels, left, top, scale, sx, sy, radius=4):
    cx, cy = int(round(left + sx * scale)), int(round(top + sy * scale))
    patch = pixels[cy - radius:cy + radius + 1, cx - radius:cx + radius + 1]
    return np.median(patch.reshape(-1, 3), axis=0).astype(int), (cx, cy)


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("screenshot")
    ap.add_argument("-t", "--tolerance", type=int, default=3)
    ap.add_argument("--markdown", action="store_true")
    args = ap.parse_args()

    pixels = np.asarray(Image.open(args.screenshot).convert("RGB")).astype(int)
    left, top, scale = locate(pixels)
    print(
        f"image origin=({left:.1f},{top:.1f}) scale={scale:.3f} "
        f"size={SOURCE_SIDE * scale:.1f}px"
    )

    # Page background: a few device pixels left of the image, same rows.
    bx = int(round(left)) - 12
    by = int(round(top + 20 * scale))
    background = np.median(
        pixels[by - 3:by + 4, bx - 3:bx + 4].reshape(-1, 3), axis=0
    ).astype(int)
    print(f"page background={tuple(int(v) for v in background)}")

    rows, worst = [], 0
    for name, sx, sy, expected, radius, tolerance in SAMPLES:
        got, at = sample(pixels, left, top, scale, sx, sy, radius)
        if expected is None:
            # Half-transparent red: 0.5*red + 0.5*background. Fully transparent:
            # the background itself. Both come from the probe's test image.
            expected = (
                tuple(int(round(v)) for v in (0.5 * 255 + 0.5 * background[0],
                                              0.5 * background[1],
                                              0.5 * background[2]))
                if sx == 34
                else tuple(int(v) for v in background)
            )
        diff = int(np.abs(got - np.array(expected)).max())
        worst = max(worst, diff / float(tolerance))
        rows.append((name, at, tuple(int(v) for v in got), expected, diff, tolerance))

    if args.markdown:
        print()
        print("| sample | screenshot px | measured | expected | max diff | tolerance |")
        print("| --- | --- | --- | --- | --- | --- |")
        for name, at, got, expected, diff, tolerance in rows:
            print(f"| {name} | {at} | {got} | {expected} | {diff} | {tolerance} |")
    else:
        for name, at, got, expected, diff, tolerance in rows:
            print(
                f"  {name:30} at={at} got={got} expected={expected} "
                f"diff={diff} tolerance={tolerance}"
            )

    if worst > 1.0:
        print("FAIL: rendered pixels do not match the expected image")
        return 1
    print("PASS: channels, alpha blending and destination passthrough are all correct")
    return 0


if __name__ == "__main__":
    sys.exit(main())
