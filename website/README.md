# BAASH website

[baashell.com](https://baashell.com/) is a static site. The homepage, download page and guides each have a permanent URL and work without JavaScript. Search, animations and interactive controls run in the browser.

## Build locally

Use Python 3.11 or later. Run these commands from this folder on Linux or macOS with an active virtual environment.

```sh
python3 -m pip install -r requirements.txt
python3 build.py
python3 test_site.py
python3 -m http.server 8000 --bind 127.0.0.1 --directory public
```

Visit [localhost](http://127.0.0.1:8000/). Deploy only the contents of a fresh, tested `public/` directory at the origin root. Serve directory indexes, redirect requests without a trailing slash to the corresponding directory URL, and redirect `/install` to `/download/`. Serve missing pages with HTTP 404. Preserve the root page for old bookmarks that use URL fragments. Allow same-origin scripts, fonts, styles, images and media, the inline appearance script and fallback styles, and byte ranges for video.

The separate `index.html` beside this README bundles the manual, artwork, fonts and search for offline use. Open it directly with `media/` beside it. Both build outputs are ignored by Git. The project GIF is for GitHub. See [recording instructions](recording/README.md) to regenerate the demos. Building the site leaves the shell and the server unchanged.

## Edit a page

Each page ID needs a unique title and description in `metadata.py`. Use `PATHS` to override the default `/docs/<id>/` address. The build generates the sitemap, robots file, search index and sharing metadata. Keep published URLs stable and preserve the homepage ownership tags when deploying updates.

The heading `%% group|id|title|short title` in `pages.md` starts a page. Keep existing IDs stable so saved links keep working. Use a level-two heading to add an entry to the section guide. The shortcuts table comes from `keys.md`. Use relative hash links such as `#history/save-across-sessions` between guides.

`shell.html` contains the common layout. `home.html` and `home.css` define the homepage. Run the build from a full checkout, since the theme gallery uses the palettes under `brand/` and the code excerpt comes from `examples/script/report.baax`. `app.js` handles search, navigation, light and dark mode and playback. The character data lives in `source.json` and `poise.js` draws it. The bundled fonts are licensed under the SIL Open Font License. Keep each matching OFL text file with its font.

Before publishing, check that the six theme previews agree on the homepage and in the theme guide. Try keyboard selection and copy the matching TOML. Check that the ram, recordings and code blocks stay dark in light mode. Test keyboard navigation, reduced motion, narrow screens, search, code copying and section links. Check the getting started commands against the current shell build.

## Preview downloads

Follow the [release procedure](../release/README.md). `preview.txt` pins a published GitHub prerelease for offline use and network failures. The live download pages request the public release list without credentials or a referrer. Allow `connect-src https://api.github.com/repos/1801-DevTeam/baash/releases` in the site policy. The site accepts complete BAASH preview sets, builds download links using the project’s fixed GitHub URL and keeps the selected release consistent once a download starts. GitHub’s latest-release alias excludes prereleases.

Before deployment, verify links with GitHub unavailable and with a newer complete preview. Confirm the Linux copy command, package links and SHA256SUMS all refer to the same tag. Verify the four downloads, matching source archives and checksums from a fresh page after deployment.
