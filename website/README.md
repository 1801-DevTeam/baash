# BAASH website

[baashell.com](https://baashell.com/) is a single static HTML file. The homepage, 25 documentation pages, search, front-facing ram, icons and fonts all work offline.

## Build locally

Use Python 3.11 or later. Run these commands from this folder on Linux or macOS with an active virtual environment.

```sh
python3 -m pip install -r requirements.txt
python3 build.py
```

Open `index.html` in a browser. The output is ignored by Git. Only that file needs to be served. Building the site leaves the shell and the server unchanged.

## Edit a page

The heading `%% group|id|title|short title` in `pages.md` starts a page. Keep existing IDs stable so saved links keep working. Use a level-two heading to add an entry to the section guide. The shortcuts table comes from `keys.md`. Use relative hash links such as `#history/save-across-sessions` between guides.

`shell.html` contains the landing page. `app.js` handles search, navigation, light and dark mode and playback. The character data lives in `source.json` and `poise.js` draws it. The bundled fonts are licensed under the SIL Open Font License. Keep each matching OFL text file with its font.

Before publishing, check light and dark mode, keyboard navigation, reduced motion, narrow screens, search, code copying and section links. Check the getting started commands against the current shell build.
