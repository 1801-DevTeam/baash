#!/usr/bin/env python3
# SPDX-License-Identifier: GPL-3.0-or-later
"""Render the site's front-facing ASCII ram into two fixed terminal cell grids."""
import json
from pathlib import Path

HERE = Path(__file__).resolve().parent
ROWS = json.loads((HERE.parent / 'website/source.json').read_text(encoding='utf-8'))
RAMP = ' ..::clodxkO0KXNWWMM'
RIDGE = ['ff8755', 'ffad70', 'ffda96', 'ff6938', 'e3ecff', 'b8cae8', '96aaca']


def cell(x, y, width, height):
    # The source has 170 columns, 62 rows and two 64-level shading ramps.
    # Reduce the left half, then reflect to preserve the eyes and muzzle.
    values = []
    for row in range(round(62*y/height), round(62*(y+1)/height)):
        text, shade = ROWS[row]
        for col in range(round(170*x/width), round(170*(x+1)/width)):
            values.append(ord(shade[col])-35 if col < len(text) and text[col] != ' ' else -1)
    ink = [v for v in values if v >= 0]
    if len(ink) < len(values)*.26:
        return '', ' '
    warm = [v % 64 for v in ink if v >= 64]
    horn = len(warm)*2 >= len(ink)
    tones = warm if horn else [v for v in ink if v < 64]
    value = sum(tones)/len(tones)
    intensity = (.76*value+.24*max(tones))*(len(ink)/len(values))**.62
    if horn:
        color = '4' if value < 34 else '1' if value < 39 else '2' if value < 46 else '3'
    else:
        color = '7' if value < 25 else '6' if value < 36 else '5'
    symbol = RAMP[max(1,min(19,round((intensity-14)*.46)))]
    return color, symbol


def draw(width, height):
    lines = []
    for y in range(height):
        half = [cell(x,y,width,height) for x in range(width//2)]
        # Give the small high-contrast eye and nostril details a full cell.
        eye = round(62*width/170)
        if y == round(29.5*height/62):
            half[eye-2:eye+3] = [('1','x'), ('5','N'), ('',' '), ('5','@'), ('7',':')]
        if y == round(45*height/62):
            half[-5:-1] = [('5','W'), ('',' '), ('7',':'), ('7','-')]
        if y == round(49*height/62):
            half[-4:] = [('5','N'), ('5','M'), ('5','W'), ('7','o')]
        line = active = ''
        for color, symbol in half+half[::-1]:
            if color and color != active:
                line += '$' + color
                active = color
            line += symbol
        lines.append(line.rstrip())
    return '\n'.join(lines)


def main():
    for name, width, height in [('hook',62,22), ('mini',52,19)]:
        path = HERE / (name+'.jsonc')
        config = json.loads(path.read_text())
        config['logo']['source'] = draw(width,height)
        colors = {str(i): '38;2;' + ';'.join(map(str,bytes.fromhex(color)))
                  for i,color in enumerate(RIDGE,1)}
        config['logo']['color'] = colors
        config['display']['color']['keys'] = colors['1']
        path.write_text(json.dumps(config,indent=2)+'\n', encoding='utf-8')


if __name__ == '__main__':
    main()
