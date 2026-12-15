#!/usr/bin/env python3
"""Typeset tmux cell captures and encode the website assets. No shell is emulated."""
# SPDX-License-Identifier: GPL-3.0-or-later
import argparse
import json
from pathlib import Path
import re
import shutil
import subprocess

from PIL import Image, ImageDraw, ImageFont

SIZE = (1600, 640)
CELL = 20
FPS = 25
STYLE = re.compile(r'\x1b\[([\d;]*)m')
NAMES = ['black', 'red', 'green', 'yellow', 'blue', 'purple', 'cyan', 'white']


class Terminal:
    def __init__(self, fonts, palette):
        self.palette = json.loads(palette.read_text())
        self.fonts = [ImageFont.truetype(str(fonts / f'JetBrainsMono-{style}.ttf'), 33)
                      for style in ('Regular', 'Bold', 'Italic', 'BoldItalic')]
        self.key = ImageFont.truetype(str(fonts / 'JetBrainsMono-Bold.ttf'), 28)
        self.bg, self.fg = self.palette['background'], self.palette['foreground']

    def render(self, frame, name):
        height = 40 if name == 'script' else 44
        fg, bg, bold, italic = self.fg, self.bg, False, False
        image = Image.new('RGB', SIZE, self.bg)
        draw = ImageDraw.Draw(image)
        # One captured cell per glyph. The recordings contain no wide characters.
        for i, line in enumerate(frame['ansi'].splitlines()):
            x, y = 40, 40 + height * i
            parts = STYLE.split(line)
            for j, part in enumerate(parts):
                if not j % 2:
                    if not part:
                        continue
                    if '\t' in part or '\x1b' in part:
                        raise ValueError('unsupported control in screen capture')
                    length = CELL * len(part)
                    if bg != self.bg:
                        draw.rectangle((x, y, x + length - 1, y + height - 1), fill=bg)
                    font = self.fonts[int(bold) + 2 * int(italic)]
                    for char in part:
                        if char != ' ':
                            draw.text((x, y + height // 2 + 12), char, font=font, anchor='ls', fill=fg)
                        x += CELL
                    continue
                params = iter(int(v or 0) for v in part.split(';'))
                for code in params:
                    if code == 0:
                        fg, bg, bold, italic = self.fg, self.bg, False, False
                    elif code == 1:
                        bold = True
                    elif code == 3:
                        italic = True
                    elif code == 39:
                        fg = self.fg
                    elif code == 49:
                        bg = self.bg
                    elif code in (38, 48):
                        if next(params) != 2:
                            raise ValueError('expected true color')
                        value = tuple(next(params) for _ in range(3))
                        if code == 38:
                            fg = value
                        else:
                            bg = value
                    elif 30 <= code <= 37:
                        fg = self.palette[NAMES[code - 30]]
                    elif 40 <= code <= 47:
                        bg = self.palette[NAMES[code - 40]]
                    elif 90 <= code <= 97:
                        fg = self.palette['bright' + NAMES[code - 90].title()]
                    else:
                        raise ValueError(f'unknown SGR {code}')
        col, row = frame['cursor']
        x, y = 40 + col * CELL, 40 + row * height
        draw.rectangle((x, y + 2, x + 3, y + height - 3), fill=self.palette['cursorColor'])
        # Key legends are annotations, separate from the captured terminal text.
        x = SIZE[0] - 50
        for key in reversed(frame['keys']):
            width = max(60, self.key.getlength(key) + 34)
            draw.rounded_rectangle((x - width, 538, x, 594), 10,
                                   fill='#25334C', outline='#6379AB', width=2)
            draw.text((x - width / 2, 576), key, anchor='ms', font=self.key, fill=self.fg)
            x -= width + 12
        return image


def video(terminal, frames, dest):
    ffmpeg = shutil.which('ffmpeg')
    if not ffmpeg:
        import imageio_ffmpeg
        ffmpeg = imageio_ffmpeg.get_ffmpeg_exe()
    cmd = [ffmpeg, '-v', 'error', '-y', '-f', 'rawvideo', '-pix_fmt', 'rgb24',
           '-video_size', '%dx%d' % SIZE, '-framerate', str(FPS), '-i', '-']
    if dest.suffix == '.gif':
        # Start the looping README example at the selected test for static viewers.
        start = next(i for i, frame in enumerate(frames) if frame['poster'])
        frames = frames[start:] + frames[:start]
        cmd += ['-filter_complex', 'fps=16,scale=1200:480:flags=lanczos,split[a][b];'
                '[a]palettegen[p];[b][p]paletteuse=dither=none:diff_mode=rectangle',
                '-loop', '0']
    else:
        cmd += ['-an', '-c:v', 'libx264', '-pix_fmt', 'yuv420p', '-preset', 'slow',
                '-crf', '15', '-threads', '4', '-movflags', '+faststart']
    cmd.append(str(dest))
    elapsed, count = 0, 0
    with subprocess.Popen(cmd, stdin=subprocess.PIPE) as encoder:
        for frame in frames:
            pixels = terminal.render(frame, dest.stem).tobytes()
            elapsed += frame['ms']
            while count < round(elapsed * FPS / 1000):
                encoder.stdin.write(pixels)
                count += 1
        encoder.stdin.close()
        if encoder.wait():
            raise RuntimeError(f'Failed to encode {dest}')


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('captures', type=Path)
    parser.add_argument('fonts', type=Path)
    parser.add_argument('palette', type=Path)
    parser.add_argument('output', type=Path)
    parser.add_argument('--stills-only', action='store_true')
    args = parser.parse_args()
    args.output.mkdir(parents=True, exist_ok=True)
    terminal = Terminal(args.fonts, args.palette)
    for name in ['project', 'script', 'pipeline', 'history']:
        frames = json.loads((args.captures / f'{name}.json').read_text(encoding='utf-8'))
        poster, = [f for f in frames if f['poster']]
        terminal.render(poster, name).quantize(256, dither=Image.Dither.NONE).save(
            args.output / f'{name}.png', optimize=True)
        if not args.stills_only and len(frames) > 1:
            video(terminal, frames, args.output / f'{name}.mp4')
            if name == 'project':
                video(terminal, frames, args.output / 'project.gif')
