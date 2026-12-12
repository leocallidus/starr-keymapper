# Starr Keymapper website

[Русский](README.md) · [English site](https://leocallidus.github.io/starr-keymapper/en/) · [Русская версия](https://leocallidus.github.io/starr-keymapper/ru/) · [Handbook](https://leocallidus.github.io/starr-keymapper/en/book/) · [Changelog](https://leocallidus.github.io/starr-keymapper/en/changelog/)

![The Space key points to the player button inside the Starr editor](screenshots/home-en.png)

## Quick start

Tested on Linux x86_64 with Node.js 26.15.0, npm 12.2.3 and mdBook 0.5.4. Run these commands from the checkout root. The one-time mdBook download uses GitHub CLI and verifies the archive SHA-256. Skip that line if the exact version is already on PATH, or set `MDBOOK` to the executable.

```sh
cd site
npm ci
bash scripts/mdbook.sh
npm run check
npm run build:fixture
npm test
npm run dev
```

Open the [local homepage](http://127.0.0.1:4321/starr-keymapper/). Look for the preview label, switch languages and open the handbook. With dependencies installed, fixture builds work offline using a saved release catalog. No running DroidLoom session or repository access is needed. Restart `npm run dev` after changing the book. Use `node_modules/.bin/astro dev stop` to stop the background server.

## Project structure

- `src/pages` and `src/components` contain Astro pages and paired translations. `src/lib/platform.ts` handles language and platform selection. The language-neutral URL uses a saved preference or the browser's ordered language list.
- `book/en/src` and `book/ru/src` contain mdBook chapters. `scripts/books.mjs` resolves release filenames, builds each edition, then adds a common theme, navigation and local search.
- `media` holds the originals. `public` contains local fonts, icons and thumbnails. `content/screenshots.json` describes the captures. The README previews live in `screenshots`.
- `content/releases` holds approved release metadata and bilingual notes. GitHub snapshots live in `tests/fixtures`. Temporary files go in `.build`. Only `dist` is deployed.

## Translation and new chapters

1. Choose a stable ID such as `editor/canvas`. Create a matching `.md` file in each edition starting with a level-one heading.
2. Add the ID and both titles to `content/pages.json`, check the section offsets in `from` and insert both `SUMMARY.md` links in the same position. Use relative chapter links, `SITE/#download` for the website and `MEDIA/tap.png` for pictures.
3. Switch languages within the chapter and verify the corresponding section opens. Add a query to `tests/search.test.mjs` and update the expected chapter count in `tests/e2e/pages.spec.mjs`. Check results in both languages after rebuilding.

## Updating a screenshot

Capture a clean window without personal data or notifications. To change a caption, edit the text inside `![…]` in both chapters. Replace PNGs in `media/en` and `media/ru`. Put shared captures in `media/shared` and identify their interface language in captions. Record source versions in `scripts/check.mjs`.

To reproduce the native panel captures install Rust, Arch build dependencies, Noto, ImageMagick and Playwright Chromium. From `site` run `bash scripts/frames.sh /path/to/droidloom` with a clean extracted DroidLoom 0.1.0-64 source tree. The script patches a disposable copy and invokes the native renderer. The player is an illustrated example. Run `node scripts/media.mjs` to refresh just the example, and `bash scripts/thumbnails.sh` for smaller variants.

Check both languages and the alignment of the Space callout. Run `node scripts/check.mjs --update`, then `npm run check` and `npm run build:fixture`. Verify the caption and original image in the reader. To refresh the README images, serve a production preview, run `node scripts/preview.mjs` and copy the reviewed `.build/home-*.png` into `screenshots`.

## Releasing the app

One [public repository](https://github.com/leocallidus/starr-keymapper) hosts code, Releases and Pages. The current stable release `v0.4.1-1` is verified on Arch. The [four test packages](https://github.com/leocallidus/starr-keymapper/releases/tag/v0.4.1-2-rc.1) are a separate prerelease. The stable catalog excludes them.

1. Match the Cargo version with `pkgver` and `pkgrel` in PKGBUILD. From the project root run `gh workflow run packages.yml --ref main`. Fetch the artifact with `gh run download ID -n linux-x86_64` and run `sha256sum -c SHA256SUMS` in its directory. Record the source commit.
2. Test each desktop target. Record OS, GTK, Wayland session, DroidLoom pair and file hash. Check installation, a saved tap, F8, focus loss, upgrades, unsupported pairs, rollback and removal. For test builds, prepare a `vX.Y.Z-N-rc.K` tag, the corresponding `packaging/candidates` files and a four-package draft. Dispatch `prerelease.yml` with that tag.
3. Tag the tested source commit `vX.Y.Z-N`. Add `notes.ru.md`, `notes.en.md` and `release-input.json` in `content/releases/<tag>` using the initial release as a reference. Omit `pilot` and list `arch`, `deb`, `rpm` and `appimage` with exact filenames, hashes, architectures and tested pairs. Push metadata to main.
4. Use `gh release create "$TAG" --verify-tag --draft` and attach the four tested files with `gh release upload`. Dispatch `gh workflow run release.yml --ref main -f tag="$TAG"`. The workflow checks the tag, prepares source, SHA256SUMS and release.json, publishes and invokes Pages. Run `gh release download "$TAG"` in a clean directory, verify hashes and check direct links.

## Building and deploying the site

`npm run build` uses authenticated `gh` to retrieve public releases and compare manifests against the repository and downloaded files. Defaults in `scripts/config.mjs` are `SITE_ORIGIN=https://leocallidus.github.io`, `SITE_BASE=/starr-keymapper/` and `RELEASE_REPO=leocallidus/starr-keymapper`. Keep both slashes on the base path. `EXPECTED_TAG` blocks deployment if the selected version differs.

Set the Pages source to GitHub Actions. `site-check.yml` runs with read access on pull requests. On site changes in main or a manual dispatch, `site-publish.yml` reads the Pages configuration, checks the build and deploys an artifact to the `github-pages` environment. Only deployment needs `pages: write` and `id-token: write`. Release reads use the ephemeral GitHub token. `site-monitor.yml` checks reachability and hashes daily.

## Testing and recovery

```sh
cd site
node_modules/.bin/playwright install chromium firefox webkit
SITE_BASE=/ npm run build:fixture
npm run build:fixture
npm test
npm run test:e2e
npm run preview
```

Open `/starr-keymapper/en/book/editor/canvas.html` directly, search for “canvas”, change language and check the download list. For missing styles, compare `SITE_BASE` between build and preview. Retry Pages with `gh workflow run site-publish.yml --ref main -f expected="$TAG"`. Compare the public `version.json` with the build commit. To roll back, revert the website change with `git revert` and deploy the reviewed revision.

For a withdrawal add an entry to `content/withdrawals.json` with `tag`, optional `assetKey` and `reason` in `ru` and `en`. Check that the direct link disappears from the archive and the previous complete release becomes active. Give replacement packages a new revision. Keep source and checksums accessible.

## Licences and contributions

Starr code uses GPL-3.0-or-later. See [credits](public/licenses/credits.txt) for Golos Text, Noto Sans Mono, Lucide and distribution marks. Submit corrections for both languages with test results. Include the page URL and browser in [issue reports](https://github.com/leocallidus/starr-keymapper/issues) after removing private data.
