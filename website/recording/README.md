# Recording the BAASH terminal examples

The files in [media](../media/) come from two interactive sessions in
tmux. You can build the website without recording them again.

The capture script drives the real shell in two temporary homes. It saves
the text, colors and cursor position of a 76-column terminal after each
step. The renderer draws those cells in JetBrains Mono against the Ridge
background. It adds shortcut labels and sets the pace for reading. Clip
lengths and typing speeds do not measure shell performance.

## Capture on Linux

Run from the root of the BAASH repository. Use a built BAASH executable
with the Ridge theme, Python 3.11 or later, tmux, Git, PHP and a trusted
fresh Laravel 12 skeleton with its development dependencies installed.
The project demo runs tests and Artisan commands inside a temporary copy.
Use a disposable example app without credentials or links to a real project.
The script creates no commits in either source checkout.

Set the two input paths to your local builds. Choose an empty output
directory outside the source tree.

~~~sh
binary="$HOME/baash-build/baash"
laravel="$HOME/laravel-demo"
captures="$(mktemp -d)"
python3 website/recording/record.py "$binary" "$laravel" "$captures"
~~~

The project demo modifies a unit test, checks the Git diff, inserts the
suggested Artisan command and runs both tests. The two other shell views
show a pipeline with no matching lines and a directory history search.
The Script demo runs the [inventory example](../../examples/script/report.baax)
and its native test. The command `expand -t 24` aligns the tab-separated
output for display.

## Render the assets

Use Pillow with the regular, bold, italic and bold italic TTF files from
JetBrains Mono. Supply a directory that contains `JetBrainsMono-Regular.ttf`
and its variants. The renderer uses FFmpeg with libx264 or the executable
provided by the Python package `imageio-ffmpeg`. It reads only the captured
JSON and local fonts and colors, so rendering can run on a different host.

~~~sh
fonts="$HOME/fonts/JetBrainsMono"
python3 website/recording/render.py "$captures" "$fonts" \
  brand/palettes/ridge.json "$captures/media"
~~~

Inspect the four PNGs, both silent MP4s and the looping GIF before copying
them into `website/media/`. The GIF opens on the project picker so its first
frame works in a static preview. Actual run times and the number of menu
choices vary by machine and Laravel version. Keep the existing file names
when replacing the examples. Delete the temporary captures after review.
