#!/usr/bin/env bash
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
DIST="$ROOT/dist"

echo "[1/3] Building pure Rust WebAssembly engine (wasm32-unknown-unknown --release)..."
cargo build --manifest-path "$ROOT/rust-engine/Cargo.toml" --target wasm32-unknown-unknown --release

echo "[2/3] Ensuring crisp PWA PNG icons..."
if python3 -c "import PIL" 2>/dev/null; then
python3 - "$ROOT/web/icons" << 'PY'
import os, sys, math
from PIL import Image, ImageDraw

out_dir = sys.argv[1]
os.makedirs(out_dir, exist_ok=True)

def make_icon(size, maskable=False):
    img = Image.new("RGBA", (size, size), (7, 19, 36, 255))
    draw = ImageDraw.Draw(img)
    # Rich Osaka Bay gradient background
    for y in range(size):
        t = y / max(1, size - 1)
        r = int(7 + 16 * (1 - t))
        g = int(20 + 48 * (1 - t))
        b = int(42 + 86 * (1 - t))
        draw.line([(0, y), (size, y)], fill=(r, g, b, 255))

    pad = size * (0.20 if maskable else 0.12)
    cx, cy = size * 0.5, size * 0.52
    w = size - 2 * pad

    # Golden Osaka Bay sun horizon glow
    sun_r = w * 0.22
    draw.ellipse([cx - sun_r, cy - w * 0.28 - sun_r, cx + sun_r, cy - w * 0.28 + sun_r], fill=(56, 189, 248, 90))

    # Stylized Renzo Piano Terminal 1 Sweeping Silver Wing Roof Arc!
    pts_top = []
    pts_bot = []
    for i in range(41):
        f = i / 40.0
        x = pad + f * w
        arch = math.sin(f * math.pi) ** 0.75
        wave = math.sin(f * math.pi * 2.0) * (w * 0.035)
        yt = cy - arch * (w * 0.22) + wave
        yb = yt + w * (0.065 + 0.03 * arch)
        pts_top.append((x, yt))
        pts_bot.append((x, yb))
    draw.polygon(pts_top + list(reversed(pts_bot)), fill=(238, 244, 252, 255))

    # Twin KIX Parallel Runways below the wing
    rw_y1 = cy + w * 0.17
    rw_y2 = cy + w * 0.28
    draw.rounded_rectangle([pad + w*0.06, rw_y1, size - pad - w*0.06, rw_y1 + w*0.055], radius=int(size*0.015), fill=(125, 211, 252, 235))
    draw.rounded_rectangle([pad + w*0.14, rw_y2, size - pad - w*0.14, rw_y2 + w*0.045], radius=int(size*0.015), fill=(56, 189, 248, 195))

    # Sleek Control Tower silhouette
    tx = cx + w * 0.26
    draw.rectangle([tx - w*0.025, cy - w*0.30, tx + w*0.025, cy - w*0.05], fill=(224, 236, 248, 255))
    draw.ellipse([tx - w*0.042, cy - w*0.35, tx + w*0.042, cy - w*0.266], fill=(255, 255, 255, 255))
    return img

make_icon(192, False).save(os.path.join(out_dir, "icon-192.png"), optimize=True)
make_icon(512, False).save(os.path.join(out_dir, "icon-512.png"), optimize=True)
make_icon(512, True).save(os.path.join(out_dir, "icon-maskable-512.png"), optimize=True)
PY
else
  echo "  (PIL not installed; using committed pre-generated icons in web/icons/)"
fi

echo "[3/3] Assembling static production bundle in $DIST..."
rm -rf "$DIST"
mkdir -p "$DIST/pkg"
cp -r "$ROOT/web/." "$DIST/"
cp "$ROOT/rust-engine/target/wasm32-unknown-unknown/release/kix_engine.wasm" "$DIST/pkg/kix_engine.wasm"

echo "Build complete! Bundle size:"
du -sh "$DIST"
ls -lh "$DIST/pkg/kix_engine.wasm"
