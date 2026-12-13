#!/usr/bin/env python3
"""Regenerate fallback pixel runs from attributed, bundled Legacy4J PNGs.

Requires Pillow. Run from any directory; no engine assets are modified.
The panel uses 16-source-pixel borders (12 reference GUI pixels). Raster code applies
its reference-version palette adjustment separately from this asset data.
"""
from pathlib import Path
import subprocess
from PIL import Image

root = Path(__file__).resolve().parent.parent
path = root / 'src/game_options.rs'
source = path.read_text()
start = source.index('// assets/legacy/textures/gui/sprites/')
end = source.index('#[cfg(test)]', start)
blocks = []
for name, key in [('tiles/panel', 'PANEL'), ('widget/tickbox', 'TICKBOX'),
                  ('widget/tickbox_hovered', 'TICKBOX_HOVERED'), ('widget/tick', 'TICK')]:
    asset = f'assets/legacy/textures/gui/sprites/{name}.png'
    im = Image.open(root / asset).convert('RGBA')
    rows = [f'// {asset}', f'const {key}: &[(u8,u8,u8,u32)] = &[']
    for y in range(im.height):
        x = 0
        while x < im.width:
            rgba = im.getpixel((x, y))
            right = x + 1
            while (right < im.width and im.getpixel((right, y)) == rgba
                   and (key != 'PANEL' or right not in (16, 32))):
                right += 1
            r, g, b, a = rgba
            if a:
                rows.append(f'    ({x},{y},{right-x},0x{a:02X}{r:02X}{g:02X}{b:02X}),')
            x = right
    rows.append('];\n')
    blocks.append('\n'.join(rows))
path.write_text(source[:start] + '\n'.join(blocks) + '\n' + source[end:])
subprocess.run(['rustfmt', '--edition', '2024', str(path)], check=True)
