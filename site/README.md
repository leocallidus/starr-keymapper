<p align="center">
  <strong>English</strong> · <a href="README.ru.md">Русский</a>
</p>

<p align="center">
  <a href="https://leocallidus.github.io/starr-keymapper/en/"><img src="public/icons/starr.svg" width="92" height="92" alt="Starr Keymapper"></a>
</p>

<h1 align="center">Starr Keymapper website</h1>

<p align="center">The bilingual website, release catalog and illustrated handbook for Starr Keymapper.</p>

<p align="center">
  <a href="https://github.com/leocallidus/starr-keymapper/actions/workflows/site-publish.yml"><img src="https://img.shields.io/github/actions/workflow/status/leocallidus/starr-keymapper/site-publish.yml?branch=main&amp;label=pages&amp;logo=githubactions&amp;logoColor=white" alt="Pages deployment status"></a>
  <a href="package.json"><img src="https://img.shields.io/badge/Astro-7.5.1-5534d9?logo=astro&amp;logoColor=white" alt="Astro 7.5.1"></a>
  <a href="package.json"><img src="https://img.shields.io/badge/Motion-15.0.2-242633" alt="Motion 15.0.2"></a>
  <a href="https://leocallidus.github.io/starr-keymapper/en/book/"><img src="https://img.shields.io/badge/docs-mdBook-5534d9?logo=mdbook&amp;logoColor=white" alt="mdBook"></a>
  <a href="../LICENSE"><img src="https://img.shields.io/badge/license-GPL--3.0--or--later-315c54" alt="GPL-3.0-or-later"></a>
</p>

<p align="center">
  <a href="#quick-start">Quick start</a> ·
  <a href="https://leocallidus.github.io/starr-keymapper/en/">Live site</a> ·
  <a href="https://leocallidus.github.io/starr-keymapper/en/book/">Handbook</a> ·
  <a href="https://leocallidus.github.io/starr-keymapper/en/changelog/">Changelog</a> ·
  <a href="../README.md">App README</a>
</p>

<p align="center">
  <a href="https://leocallidus.github.io/starr-keymapper/en/"><img src="screenshots/home-en.png" width="840" alt="Starr homepage with an interactive keyboard example and Linux downloads"></a>
</p>

Looking to **install the app**? Follow the [Linux quick start](https://leocallidus.github.io/starr-keymapper/en/#quick-start). The instructions below are for working on the website.

GitHub Pages serves the Astro pages, interactive Motion example and two mdBook editions together. The root URL follows browser language preferences. The [English](https://leocallidus.github.io/starr-keymapper/en/) and [Russian](https://leocallidus.github.io/starr-keymapper/ru/) links open their editions directly. Switching languages inside the handbook keeps you on the same chapter.

## Quick start

Tested on Linux x86_64 with Node.js 26.15.0, npm 12.2.3 and mdBook 0.5.4. Use an authenticated [GitHub CLI](https://cli.github.com/) for the clone and one-time mdBook download. If you already have the repository, open its `site` directory and start with `npm ci`.

```sh
gh repo clone leocallidus/starr-keymapper
cd starr-keymapper/site
npm ci
bash scripts/mdbook.sh
npm run dev
```

The helper verifies the mdBook archive’s SHA-256 and installs the binary in `.build/bin`. Skip that command if the exact version is already on `PATH` or `MDBOOK` points to the executable.

1. Open the [local homepage](http://localhost:4321/starr-keymapper/). If Astro picked another port, use the address from the terminal with `/starr-keymapper/` appended. Look for a preview label. The release catalog comes from local files.
2. Choose **Show tap**. The player’s Play button should turn into Pause. Follow **Quick start** and open the chapter on binding Space.
3. Change the handbook language. Check that the same chapter opens and find the Android Settings example.

With dependencies installed, you can build offline without a DroidLoom session. Restart `npm run dev` after changing the book. Use `node_modules/.bin/astro dev stop` to stop the background server.

## Where to make a change

| Task | Start here | Check |
| --- | --- | --- |
| Edit the hero or quick start | [Homepage](src/pages/%5Blang%5D/index.astro) | Both languages, 320 px viewport and keyboard navigation |
| Adjust the tap demonstration | [Example.astro](src/components/Example.astro) | Replay, reset, reduced motion and the JavaScript fallback |
| Fix language or Linux detection | [platform.ts](src/lib/platform.ts) | Explicit language selection, Android and blocked storage |
| Edit a chapter | [English](book/en/src/) and [Russian](book/ru/src/) | Contents, search and switching languages |
| Verify a download | [Release inputs](content/releases/) and [catalog checks](scripts/catalog.mjs) | Status, architecture, filename and SHA-256 |
| Change deployment | [Checks](../.github/workflows/site-check.yml) and [Pages](../.github/workflows/site-publish.yml) | Both base paths and the contents of `dist/version.json` |

### Build modes

| Command from `site` | What it does |
| --- | --- |
| `npm run dev` | Serves a development preview with the local release catalog |
| `npm run check` | Checks Astro, both tables of contents and screenshot records |
| `npm run build:fixture` | Writes a static site to `dist` using test data and checks links and assets |
| `npm test` | Tests the catalog, language rules and search. Build `dist` first |
| `npm run build` | Builds for publication and checks real release files through `gh` |
| `npm run preview` | Serves the most recent `dist` build locally |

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

To reproduce the native panel captures install Rust, Arch build dependencies, Noto, ImageMagick and Playwright Chromium. From `site` run `bash scripts/frames.sh /path/to/droidloom` with a clean extracted DroidLoom 0.1.0-66 source tree. The script patches a disposable copy and invokes the native renderer. The player is an illustrated example. Run `node scripts/media.mjs` to refresh just the example, and `bash scripts/thumbnails.sh` for smaller variants.

Check both languages and the alignment of the Space callout. Run `node scripts/check.mjs --update`, then `npm run check` and `npm run build:fixture`. Verify the caption and original image in the reader.

To refresh the README images, stop the development server and run `npm run build` followed by `npm run preview`. From another terminal in `site`, use the preview server’s origin, adjusting the port if necessary.

```sh
PREVIEW=http://localhost:4321 node scripts/preview.mjs
```

Review `.build/home-en.png` and `.build/home-ru.png` before copying them into `screenshots`. Stop the background preview with `node_modules/.bin/astro preview stop`.

## Releasing the app

Code, Releases and Pages share [one public repository](https://github.com/leocallidus/starr-keymapper). [Release v0.5.5-4](https://github.com/leocallidus/starr-keymapper/releases/tag/v0.5.5-4) includes Arch, Debian, Fedora and AppImage builds. The site lists the [release history](https://leocallidus.github.io/starr-keymapper/en/changelog/) and [checksums](https://leocallidus.github.io/starr-keymapper/en/#download).

1. Match the Cargo version with `pkgver` and `pkgrel` in PKGBUILD. From the project root run `gh workflow run packages.yml --ref main`. Fetch the artifact with `gh run download ID -n linux-x86_64` and run `sha256sum -c SHA256SUMS` in its directory. Record the source commit.
2. Test each desktop target. Record OS, GTK, Wayland session, DroidLoom pair and file hash. Check installation, a saved tap, F8, focus loss, upgrades, unsupported pairs, rollback and removal. For test builds, prepare a `vX.Y.Z-N-rc.K` tag, the corresponding `packaging/candidates` files and a four-package draft. Dispatch `prerelease.yml` with that tag.
3. Tag the tested source commit `vX.Y.Z-N`. Add `notes.ru.md`, `notes.en.md` and `release-input.json` in `content/releases/<tag>` using the initial release as a reference. Omit `pilot` and list `arch`, `deb`, `rpm` and `appimage` with exact filenames, hashes, architectures and tested pairs. Push metadata to main.
4. Use `gh release create "$TAG" --verify-tag --draft` and attach the four tested files with `gh release upload`. Dispatch `gh workflow run release.yml --ref main -f tag="$TAG"`. The workflow checks the tag, prepares source, SHA256SUMS and release.json, publishes and invokes Pages. Run `gh release download "$TAG"` in a clean directory, verify hashes and check direct links.

After testing a newer DroidLoom version with a published Starr build, add an `additionalChecks` entry in [release-input.json](content/releases/v0.5.5-4/release-input.json). Record the matching runtime and image version in `version`, the distribution, the session and the tested asset keys. Keep the original `packages` and GitHub assets unchanged. Update both handbook compatibility tables.

## Building and deploying the site

`npm run build` uses authenticated `gh` to retrieve public releases and compare manifests against the repository and downloaded files. Defaults in `scripts/config.mjs` are `SITE_ORIGIN=https://leocallidus.github.io`, `SITE_BASE=/starr-keymapper/` and `RELEASE_REPO=leocallidus/starr-keymapper`. Keep both slashes on the base path. `EXPECTED_TAG` blocks deployment if the selected version differs.

Set the Pages source to GitHub Actions. `site-check.yml` runs with read access on pull requests. On site changes in main or a manual dispatch, `site-publish.yml` reads the Pages configuration, checks the build and deploys an artifact to the `github-pages` environment. Only deployment needs `pages: write` and `id-token: write`. Release reads use the ephemeral GitHub token. `site-monitor.yml` checks reachability and hashes daily.

## Testing and recovery

Run this sequence from the repository root. Start the preview only after the browser tests finish.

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

Starr code uses GPL-3.0-or-later. See [credits](public/licenses/credits.txt) for Golos Text, Noto Sans Mono, Lucide, Shields.io and distribution marks. Submit corrections for both languages with test results. Include the page URL and browser in [issue reports](https://github.com/leocallidus/starr-keymapper/issues) after removing private data.
