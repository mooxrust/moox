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

[`assets/variables.css`](assets/variables.css) holds colors, font, radii, spacing and shadows, including `--success` and `--warning`. `--muted` is a background. Light and dark values live in the same file. Both packages import these variables. Changing one variable changes both sides without rebuilding the component sources.

## Alignment contract

The contract records the shared names and variants. Using it is optional. A developer may use the components without the contract. Whether Moox itself uses the contract for website pages and blocks is not decided.

## Use

Add `moox-components` as a path dependency when a crate needs the catalog, the contract or the CSS text. Delivery of the rendered UI belongs to `moox-admin` and `moox-web`.

## Extension

Add a later component to the catalog first, then implement it in `moox-admin` or `moox-web`. Product crates and their packages do not add their own version of a central component.

## Compare

`/admin/components/compare` shows admin and web cells side by side, with an overlay. Isolated cells are `/admin/components/preview` and `/site/preview`. The website preview does not load React.

`just components-diff` captures those cells. The admin/web pixel diff reports visible differences and does not fail the check. The regression diff compares each side with `visual/baselines` and fails when more than one percent of the pixels change. Write new baselines with `just components-diff --update`.

## Check

`scan_packages` reports packages that still define a first-set component outside `moox-admin` and `moox-web`. `just components-check` prints those findings.
