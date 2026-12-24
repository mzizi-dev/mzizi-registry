# mzizi-beta

Builds **beta.mzizi.dev**, the live test bed for new Mzizi work (#804). Not published.

Every page is written in Rust with the Mzizi Roots element tree and components, inside the Roots docs shell. There is no framework and no client script. The stylesheets are the registry's own, loaded in order: `tokens`, `floor`, `mzizi-theme`, `docs-shell`. `assets/beta.css` lays out the beta's own pages and reads only tokens.

## Pages

- **Overview**: what is on this build and the check totals.
- **Components**: each Roots component in its states, and whether it has the Mzizi look in the Rust path yet.
- **Identity**: the mark, the wordmark, the mineral strip and the icon set from `site-icons.ts`.
- **Tokens**: the colours and the spacing, type, radius and floor scales in `tokens.css`.
- **Checks**: every check, failing ones first.
- **Previews**: open pull requests built the same way, when CI passes a list.

## Checks

- The Bundu floor from `tokens.css`, touch and desktop.
- Contrast: 7 for body text, 4.5 for other text, 3 for UI parts, light and dark.
- Buttons are pills.
- Every page: one mineral strip with the seven minerals in order, the skip link, one `h1`, a language, the wordmark, every button a Mzizi button. A failing page check fails the build.
- The Mzizi look in the Rust path: components no registry stylesheet targets yet are listed as gaps.
- Test suites passed in with `--results`: `build.sh` runs `cargo test -p mzizi-roots`, this crate's tests and `mz floor`, and publishes each full log at `/logs/`.

## Build and deploy

```sh
./build.sh            # tests, then the site into ./dist
npx wrangler dev      # look at it locally
```

`build.sh` installs Rust with the official `rustup-init`, checked against its published SHA-256, when `cargo` is missing, as on the Workers Builds image. Workers Builds runs it from this directory: `main` deploys with `npx wrangler deploy` to beta.mzizi.dev, other branches run `npx wrangler versions upload` and get a preview URL each.

```sh
cargo run -p mzizi-beta -- --repo ../../.. --out dist [--base /pr/N/] [--label TEXT] \
  [--sha SHA] [--results results.tsv] [--previews previews.tsv] [--source-url URL]
```
