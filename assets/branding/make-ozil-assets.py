"""Generate the Ozil application assets from the approved master logo.

Master: 4096x4096 RGB PNG, flat near-black background (6,4,14), no glow halo.
The mark itself never gets darker than (118,0,0), so it separates from the
background by a wide margin and can be matted out without touching its shape.

Outputs (all in this folder):
  ozil-logo-4096.png          the untouched master, dark background kept
  ozil-logo-transparent.png   1024, extracted alpha
  ozil-<n>.png                every icon size, plus 512, transparent
  ozil.ico                    16/20/24/32/40/48/64/128/256, PNG-compressed frames

Run:  python assets\\branding\\make-ozil-assets.py
"""
import io
import struct
from pathlib import Path

import numpy as np
from PIL import Image

HERE = Path(__file__).resolve().parent
# The approved master lives next to this script so the repo is self-contained.
MASTER = HERE / "ozil-logo-4096.png"

# Measured from the master: background median, and the dimmest colour that is
# genuinely inside the mark rather than on its edge.
BG = np.array([6.0, 4.0, 14.0])
T0 = 40.0          # channel excess below this is background noise, not artwork
K = 105.0          # excess at which the mark is fully solid again

# Icon sizes the project already ships, so nothing downstream has to change shape.
ICO_SIZES = [16, 20, 24, 32, 40, 48, 64, 128, 256]


def fill(n: int) -> float:
    """How much of the tile the mark takes at size `n`.

    Small icons need to run closer to the edge or the flame tips vanish, but the
    curve has to be smooth: the interface picks one of these tiles and stretches
    it to the box it was given, so a step here would make a bigger box draw a
    smaller mark.
    """
    return 0.80 + 0.14 * min(1.0, 32.0 / n)


def load_master() -> Image.Image:
    if not MASTER.exists():
        raise SystemExit(f"master logo not found: {MASTER}")
    im = Image.open(MASTER)
    if im.size != (4096, 4096):
        print(f"note: master is {im.size[0]}x{im.size[1]}, expected 4096x4096")
    return im.convert("RGB")


def matte(rgb: np.ndarray) -> np.ndarray:
    """Split the flat dark background off into real alpha, recovering the colour.

    The master is a normal composite: pixel = a*fg + (1-a)*bg. Solving for a needs
    fg, so we estimate a from how far the pixel sits above the background and then
    un-premultiply. The ramp runs from T0 (pure background) to K (solid mark), so
    the anti-aliased shoulder survives and the near-black noise does not.
    """
    p = rgb.astype(np.float64)
    excess = np.clip(p - BG, 0.0, None)
    raw = excess.sum(axis=2)

    a = np.clip((raw - T0) / (K - T0), 0.0, 1.0)

    # Un-premultiply only where there is real coverage; divide-by-zero guarded.
    safe = np.maximum(a, 1.0 / 255.0)[..., None]
    fg = BG + (p - BG) / safe
    fg = np.where(a[..., None] > 0, np.clip(fg, 0.0, 255.0), 0.0)

    out = np.dstack([fg, a * 255.0]).astype(np.uint8)

    # Nudge the alpha shoulder up a touch. A soft ramp makes the thin flame tip
    # and the umlaut dots look faded once the mark is reduced.
    edge = (a > 0.02) & (a < 0.98)
    out[..., 3] = np.where(edge, np.clip(a * 255.0 * 1.18, 0.0, 255.0), a * 255.0).astype(np.uint8)
    return out


def crop_square(rgba: np.ndarray, margin: float) -> Image.Image:
    """Trim to the mark, then centre it on a square canvas with room to breathe.

    The box comes from strongly-covered pixels only. Measuring it on any faint
    pixel lets a stray background fleck drag the crop across the whole canvas and
    shrink the mark into a couple of pixels.
    """
    alpha = rgba[..., 3]
    ys, xs = np.nonzero(alpha > 150)
    if not len(xs):
        raise SystemExit("matte found no solid artwork; check T0/K against the master")
    x0, y0, x1, y1 = xs.min(), ys.min(), xs.max(), ys.max()
    print(f"  solid bbox {x1 - x0 + 1}x{y1 - y0 + 1} at ({x0},{y0})")
    mark = rgba[y0:y1 + 1, x0:x1 + 1]
    side = max(mark.shape[0], mark.shape[1])
    pad = int(side * margin)
    canvas = np.zeros((side + 2 * pad, side + 2 * pad, 4), np.uint8)
    oy = (canvas.shape[0] - mark.shape[0]) // 2
    ox = (canvas.shape[1] - mark.shape[1]) // 2
    canvas[oy:oy + mark.shape[0], ox:ox + mark.shape[1]] = mark
    return Image.fromarray(canvas, "RGBA")


def shrink(src: Image.Image, size: int, fill: float) -> Image.Image:
    """Downscale in premultiplied space so thin strokes keep their opacity.

    Pillow interpolates every channel on its own. On straight RGBA the empty
    background then drags the colour of edge pixels towards black, and a stroke
    that is only a couple of pixels wide ends up half transparent - which reads as
    a pale smear on a light theme. Premultiply once, filter, un-premultiply once.
    """
    side = max(1, int(round(size * fill)))
    arr = np.asarray(src).astype(np.float64)
    a = arr[..., 3:4] / 255.0
    prem = np.dstack([arr[..., :3] * a, arr[..., 3]])

    # Step down no more than half at a time; Lanczos over a big jump rings.
    while prem.shape[0] > side * 2:
        n = max(side, prem.shape[0] // 2)
        im = Image.fromarray(np.uint8(np.clip(prem, 0, 255)), "RGBA").resize((n, n), Image.LANCZOS)
        prem = np.asarray(im).astype(np.float64)

    if prem.shape[0] != side:
        prem = np.asarray(
            Image.fromarray(np.uint8(np.clip(prem, 0, 255)), "RGBA").resize((side, side), Image.LANCZOS)
        ).astype(np.float64)

    al = np.clip(prem[..., 3:4] / 255.0, 1.0 / 255.0, None)
    straight = np.dstack([np.clip(prem[..., :3] / al, 0, 255), prem[..., 3]])
    tile = Image.new("RGBA", (size, size), (0, 0, 0, 0))
    mark = Image.fromarray(np.uint8(np.clip(straight, 0, 255)), "RGBA")
    off = (size - side) // 2
    tile.paste(mark, (off, off), mark)
    return tile


def write_ico(images: list[Image.Image], path: Path) -> None:
    head = struct.pack("<HHH", 0, 1, len(images))
    entries, blobs, at = b"", b"", 6 + 16 * len(images)
    for im in images:
        ms = io.BytesIO()
        im.save(ms, "PNG")
        blob = ms.getvalue()
        w = 0 if im.width >= 256 else im.width
        h = 0 if im.height >= 256 else im.height
        entries += struct.pack("<BBBBHHII", w, h, 0, 0, 1, 32, len(blob), at)
        blobs += blob
        at += len(blob)
    path.write_bytes(head + entries + blobs)


def main() -> None:
    HERE.mkdir(parents=True, exist_ok=True)
    rgb = np.asarray(load_master())
    rgba = matte(rgb)
    square = crop_square(rgba, margin=0.06)
    print(f"matted square {square.size}")

    square.resize((1024, 1024), Image.LANCZOS).save(HERE / "ozil-logo-transparent.png")

    # The big marks keep the artwork at its natural size; the tiny ones need to
    # fill the tile or the flame tips disappear.
    tiles = []
    for n in ICO_SIZES:
        t = shrink(square, n, fill(n))
        tiles.append(t)
        t.save(HERE / f"ozil-{n}.png")
    shrink(square, 512, fill(512)).save(HERE / "ozil-512.png")

    write_ico(tiles, HERE / "ozil.ico")
    print("ico frames:", [t.size[0] for t in tiles])
    print("done - run _proof.py for a light/dark comparison sheet")


if __name__ == "__main__":
    main()
