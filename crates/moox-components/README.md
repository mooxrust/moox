# moox-components

Defines the first admin and web components, the shared CSS variables and an optional alignment contract. The crate depends on no other Moox crate. It holds no data, API, users or tenants.

## Definition

The first set is:

| Component | Admin | Web | Variants |
| --- | --- | --- | --- |
| button | yes | yes | default, outline, secondary, ghost, destructive, link |
| input | yes | yes | default |
| select | yes | | default |
| checkbox | yes | | default |
| badge | yes | | default, secondary, outline, destructive |
| card | yes | yes | default, sm |
| table | yes | | default |
| dialog | yes | | default |
| menu | yes | | default |
| toast | yes | | default, success, warning, destructive |
| loading | yes | | default |
| empty | yes | | default |
| error | yes | | default |

`moox-admin` implements the admin components with React and shadcn/ui. `moox-web` implements the web components with Basecoat and MiniJinja. Shared names and variants are the same on both sides. A component needs no counterpart.

## Shared variables

[`assets/variables.css`](assets/variables.css) holds colors, font, radii, spacing and shadows, including `--success` and `--warning`. `--muted` is a background. Light and dark values live in the same file. Both packages import these variables as a fallback. The running app serves the same file at `/admin/components/variables.css` and `/site/variables.css`. In the local workspace that response reads the source file, so changing one variable changes both sides without a rebuild. The pages also load IBM Plex Sans from the same routes.

## Alignment contract

The contract records the shared names and variants. Using it is optional. A developer may use the components without the contract. Whether Moox itself uses the contract for website pages and blocks is not decided.

## Use

Add `moox-components` as a path dependency when a crate needs the catalog, the contract or the CSS text. Delivery of the rendered UI belongs to `moox-admin` and `moox-web`.

## Extension

Add a later component to the catalog first, then implement it in `moox-admin` or `moox-web`. Product crates and their packages do not add their own version of a central component.

## Compare

`/admin/components`, `/admin/components/compare`, `/admin/components/preview`, `/site` and `/site/preview` are available in the local and testing environments. `/admin/components/variables.css`, `/admin/components/theme.css`, `/site/variables.css` and `/site/theme.css` stay available so apps can load the shared tokens.

`/admin/components/compare` shows admin and web cells side by side, with an overlay. Isolated cells are `/admin/components/preview` and `/site/preview`. The website preview does not load React. Focus cells keep a visible focus style even when the compare page cannot focus every iframe.

`just components-diff` captures those cells against a running `moox-test` and Chrome. It is a local check; CI does not run it. The admin/web pixel diff reports visible differences and does not fail the check. The regression diff compares each side with `visual/baselines` and fails when more than one percent of the pixels change. Write new baselines with `just components-diff --update`. Preview cells use the bundled IBM Plex Sans files so the baselines do not depend on the host fonts.

## Check

`scan_packages` reports packages and crate views that still define a first-set component outside `moox-admin` and `moox-web`. `just components-check` prints those findings.
