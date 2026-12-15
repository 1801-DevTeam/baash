#!/usr/bin/env python3
"""Generate opt-in terminal profiles from the shared Ridge or Glacial palette."""
# SPDX-License-Identifier: GPL-3.0-or-later
import argparse
import json
from pathlib import Path
import plistlib
import uuid

root = Path(__file__).resolve().parents[1]
parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("output", type=Path)
parser.add_argument("theme", nargs="?", choices=("ridge", "glacial"), default="ridge")
args = parser.parse_args()
palette = json.loads((root / "brand/palettes" / (args.theme + ".json")).read_text())
out = args.output
out.mkdir(parents=True, exist_ok=True)
keys = "black red green yellow blue purple cyan white".split()
names = keys + ["bright" + k.title() for k in keys]
ansi = [palette[k] for k in names]
bg, fg, cursor, selection = (palette[k] for k in
                             ("background", "foreground", "cursorColor", "selectionBackground"))


def components(hexcolor):
    return [int(hexcolor[i:i+2], 16) / 255 for i in (1, 3, 5)]


def iterm(color):
    return dict(zip(["Red Component", "Green Component", "Blue Component"],
                    components(color)), **{"Color Space": "sRGB", "Alpha Component": 1.0})


def terminal(color, alpha=1.0):
    # Terminal exports NSColor as nested keyed archives.
    values = " ".join(map(str, components(color) + [alpha])).encode() + b"\0"
    uid = plistlib.UID
    return plistlib.dumps({
        "$archiver": "NSKeyedArchiver", "$version": 100000, "$top": {"root": uid(1)},
        "$objects": ["$null", {"$class": uid(2), "NSColorSpace": 2, "NSRGB": values},
                     {"$classes": ["NSColor", "NSObject"], "$classname": "NSColor"}],
    }, fmt=plistlib.FMT_BINARY)


profiles = []
for mode, opacity in (("Solid", 1.0), ("Glass", 0.88)):
    name = palette["name"] + " " + mode
    directory = out / mode
    directory.mkdir(exist_ok=True)
    colors = {"BackgroundColor": terminal(bg, opacity), "TextColor": terminal(fg),
              "TextBoldColor": terminal(ansi[15]), "CursorColor": terminal(cursor),
              "SelectionColor": terminal(selection)}
    for k, color in zip(names, ansi):
        key = k[0].upper() + k[1:]
        colors["ANSI" + key.replace("Purple", "Magenta") + "Color"] = terminal(color)
    profile = dict(colors, name=name, type="Window Settings", columnCount=108, rowCount=32,
                   UseBrightBold=False, useOptionAsMetaKey=True)
    (directory / (name + ".terminal")).write_bytes(plistlib.dumps(profile))
    profiles.append({
        "Name": name, "Guid": str(uuid.uuid5(uuid.NAMESPACE_URL, f"baash:{args.theme}:{mode}")),
        "Background Color": iterm(bg), "Foreground Color": iterm(fg),
        "Cursor Color": iterm(cursor), "Selection Color": iterm(selection),
        "Transparency": round(1 - opacity, 2), "Option Key Sends": 2,
        "Right Option Key Sends": 0, "Columns": 108, "Rows": 32,
        **{f"Ansi {i} Color": iterm(c) for i, c in enumerate(ansi)},
    })
    (directory / "ghostty.conf").write_text(f"""background = {bg}
foreground = {fg}
cursor-color = {cursor}
selection-background = {selection}
selection-foreground = {fg}
background-opacity = {opacity}
window-padding-x = 12
window-padding-y = 10
macos-option-as-alt = left
""" + "".join(f"palette = {i}={color}\n" for i, color in enumerate(ansi)))
    (directory / "kitty.conf").write_text(f"""background {bg}
foreground {fg}
cursor {cursor}
selection_background {selection}
selection_foreground {fg}
background_opacity {opacity}
window_padding_width 10
macos_option_as_alt left
""" + "".join(f"color{i} {color}\n" for i, color in enumerate(ansi)))
    (directory / "wezterm.lua").write_text(f"""return {{
  window_background_opacity = {opacity},
  send_composed_key_when_left_alt_is_pressed = false,
  send_composed_key_when_right_alt_is_pressed = true,
  window_padding = {{ left = 12, right = 12, top = 10, bottom = 10 }},
  colors = {{
    foreground = '{fg}', background = '{bg}',
    cursor_bg = '{cursor}', cursor_fg = '{bg}', cursor_border = '{cursor}',
    selection_bg = '{selection}', selection_fg = '{fg}',
    ansi = {{ {', '.join(map(repr, ansi[:8]))} }},
    brights = {{ {', '.join(map(repr, ansi[8:]))} }},
  }},
}}
""")
(out / "BAASH-iTerm2.json").write_text(json.dumps({"Profiles": profiles}, indent=2) + "\n")
