# BAASH website

[baashell.com](https://baashell.com/) is a static site. The homepage, 26 guides, search, animated ram, icons and fonts are built into one HTML file. Local media files provide the demo loops and screenshots.

## Build locally

Use Python 3.11 or later. Run these commands from this folder on Linux or macOS with an active virtual environment.

```sh
python3 -m pip install -r requirements.txt
python3 build.py
```

Open `index.html` in a browser. The output is ignored by Git. Keep the sibling `media/` folder beside it for offline use. Serve `index.html`, the PNGs and the two MP4s on the same origin. Allow those files in the server’s image and media policies and support byte ranges for video. The project GIF is for GitHub. See [recording instructions](recording/README.md) to regenerate the demos. Building the site leaves the shell and the server unchanged.

## Edit a page

The heading `%% group|id|title|short title` in `pages.md` starts a page. Keep existing IDs stable so saved links keep working. Use a level-two heading to add an entry to the section guide. The shortcuts table comes from `keys.md`. Use relative hash links such as `#history/save-across-sessions` between guides.

`shell.html` contains the common layout. `home.html` and `home.css` define the homepage. Run the build from a full checkout, since the theme gallery uses the palettes under `brand/` and the code excerpt comes from `examples/script/report.baax`. `app.js` handles search, navigation, light and dark mode and playback. The character data lives in `source.json` and `poise.js` draws it. The bundled fonts are licensed under the SIL Open Font License. Keep each matching OFL text file with its font.

Before publishing, check that the six theme previews agree on the homepage and in the theme guide. Try keyboard selection and copy the matching TOML. Check that the ram, recordings and code blocks stay dark in light mode. Test keyboard navigation, reduced motion, narrow screens, search, code copying and section links. Check the getting started commands against the current shell build.

## Preview downloads

Follow the [release procedure](../release/README.md). `preview.txt` pins a published GitHub prerelease for offline use and network failures. The live download pages request the public release list without credentials or a referrer. Allow `connect-src https://api.github.com/repos/Fibonoir/baash/releases` in the site policy. The site accepts complete BAASH preview sets, builds download links using the project’s fixed GitHub URL and keeps the selected release consistent once a download starts. GitHub’s latest-release alias excludes prereleases.

Before deployment, verify links with GitHub unavailable and with a newer complete preview. Confirm the Linux copy command, package links and SHA256SUMS all refer to the same tag. Verify the four downloads, matching source archives and checksums from a fresh page after deployment.
