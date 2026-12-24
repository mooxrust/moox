---
id: karc4
title: Deliver the shared admin UI
type: feature
status: open
priority: 2
scope: [moox/moox-admin]
affects: [moox/moox-jobs, moox/moox-test, moox/moox-webshell, datio/datio-core, datio/datio-worker, datio/datio-webshell, repo/npm, repo/docs]
parent:
blocked_by: []
assignee:
github:
---

# Deliver the shared admin UI

## Description

Jobs and Datio need a common shell and page layout. Resolve the open design decisions below before implementation.

## Done when

- Render a representative Jobs page and a Datio page using the same navigation, shared controls and page templates.
- Verify direct navigation, keyboard access, narrow layouts and loading, empty and error states in both integrations.

## Design proposal

Original proposal owner: `adrolli`.

Consistency comes from packages not being able to define placement themselves. A package only describes what a page contains. The shared UI decides where title, actions, filters and pagination go.

Everything shared lives in one package, `moox-admin`: admin shell, components, page templates and theme. Every package with an admin UI brings it as a dependency and therefore also runs alone.

Four rules carry the proposal:

1. **One source.** All components come from `moox-admin`. No package has its own buttons, tables or dialogs.
2. **Fixed page templates.** Every page uses one of five templates. They have named slots and no option for a different arrangement.
3. **One version per app.** The browser loads the same UI for all packages, served by the crate. Two different versions in one app cannot be built.
4. **Deviations are visible.** Checks report every bypass. It is only allowed with a reason, an owner and an expiry date.

Shared components alone are not enough. When they are built into every package, packages drift apart again with every update.

This design is a draft. Implementation is not approved. What is decided and what is only proposed is listed under [Decisions](#decisions).

## Where it diverges today

Five frontend packages with 16 pages already differ visibly. As of `main` at commit `513854f`:

| Element | In the repository |
| --- | --- |
| Page title | Three sizes: 16, 20 and 24 px; the Datio queues page has no title |
| Content width | Three values: 1024, 1152 and 1216 px |
| Pagination | Built three times, twice of that in `moox-test` |
| Metric tile | Built three times |
| Loading state | Twelve different texts, some with the API path |
| Navigation | Router in the shells, own hash navigation in Jobs |
| Shared components | Button and Card, usable only inside the Moox shell |

The cause is structural. `moox-test` and `datio-worker` cannot import Button and Card, because both live in the shell. So every package writes its own HTML elements.

## Same components

`moox-admin` is the crate from the [theme proposal](admin_themes_ftxjg.md), plus a frontend package of the same name. Together they supply the theme and these layers:

| Layer | Content | For packages |
| --- | --- | --- |
| Admin shell (frame) | Header, menu, area switch, login form, user menu, light/dark | Mandatory |
| Page templates | List, detail, form, overview, settings | Mandatory |
| Patterns | Table, filter, confirmation, toast, empty, loading and error state | Free to use |
| Primitives | Button, badge, input, icon | Free to use |
| Internals | Base UI, Tailwind classes, color variables | Not accessible |

- **shadcn/ui in one place only.** shadcn copies source code into the project. That is right in `moox-admin`. In any other package it would be a new deviation.
- **No `className` on templates and patterns.** Named variants such as `variant="destructive"` replace free classes.
- **Behavior is shared too.** This includes confirmation before deleting, keyboard focus, date formats and the error display for failed requests.

## Same placement

A package passes title, actions, filters and columns as data. The template arranges them. Proposal for the list template:

```text
┌────────────────────────────────────────────────────────────────┐
│ Frame: area, menu, light/dark                                  │
├────────────────────────────────────────────────────────────────┤
│ [Title                 ]  [Secondary actions] [One main action]│
│ [Description, one line ]                                       │
│ [Search]  [Filters                          ]  [Views]         │
│ [Columns                                                      ]│
│ [Rows, first column opens the detail            Row actions   ]│
│ [Loading, empty and error appear here                         ]│
│  Count                                              Pagination │
└────────────────────────────────────────────────────────────────┘
```

Slots in brackets are filled by the package. Frame, count and pagination come from `moox-admin`.

In the experiment, TypeScript rejects an own `className`, a position, a missing title and a self-made button in the slot of the main action.

### The five templates

| Template | Structure from top to bottom | Current pages |
| --- | --- | --- |
| List | Title and actions, filters, table, pagination | 7: Posts, Tags; in Jobs Queues, Jobs, Failures, Workers, Classes |
| Detail | Back, title and actions, properties, sections | 4: Post, Tag, Datio source, About |
| Overview | Title and period, metrics, sections | 5: Status, Datio Sources, Datio Queues; in Jobs Overview, Health |
| Form | Back, title, field groups, save and cancel | None yet |
| Settings | Title, groups of explanation and fields | No page, a dialog in Jobs |

All 16 current pages can be assigned on paper. The tightest fits are Datio Sources with expandable rows and the Jobs overview.

### Fixed rules for actions

- A page has at most one main action. It is at the far right of the header.
- Row actions are in the last column, in a menu from three actions on.
- Bulk actions appear above the table as soon as rows are selected.
- Deleting and other final steps always require the shared confirmation.
- In dialogs the confirming action is on the right, cancel to its left.
- Search, filters and page are part of the address, so links to a filtered list work everywhere.

## List, detail and overview

All three share the same header: title, one line of description, secondary actions and at most one main action. Below it they differ.

| Template | Required | Optional |
| --- | --- | --- |
| List | Title, at least one column, text for the empty state | Views, search, filters, row actions, bulk actions, pagination, link to the detail |
| Detail | Title, way back, at least one section | Status, main and secondary actions |
| Overview | Title, metrics, sections | Period, notice below the header |

### Sections in detail and overview

- There are four kinds: properties, table, text and free area.
- A section takes the full width, or shares the row as main and side part. There are no other widths.
- The package defines the order, because it is part of the content.
- A table as a section shows at most ten rows and a link to the full list.

### Cells and columns

- A cell contains text, number, time or badge. Own HTML is not possible.
- Numbers are right-aligned. A missing value is always a dash.
- Columns have an importance from 1 to 3. When space gets tight, the unimportant ones disappear first.

### States

- **First load:** placeholders in the shape of the content, the header is there immediately.
- **Error on first load:** a message with "Try again" in place of the content.
- **Error on refresh:** the last state stays visible with a notice above it. Open dialogs stay open.
- **Paging:** the old rows stay dimmed until the new ones arrive.
- **Empty:** one sentence from the package; with an active filter also "Reset filters".

## Check against Jobs

All seven Jobs pages can be described with the three templates, without a custom page. Only the throughput chart and the incident timeline need a free area.

The templates were written as TypeScript types, and every page was rebuilt with the real data types of Jobs. The type checker accepts all pages. It rejects deleting without confirmation, two main actions, a list without empty text, a detail without a way back and HTML in cells. Nothing was rendered.

| Page in Jobs | Template | What changes |
| --- | --- | --- |
| Overview | Overview | The period moves to its fixed slot in the header |
| Queues | List | 12 columns plus pause as a row action; importance per column needed |
| Jobs | List | "Recent" and "Slow" become two views instead of two stacked tables |
| Failures | List | "Grouped" and "Individual" become views; a group opens its single failures |
| Single failure | Detail | New page; today it expands below the table |
| Workers | List | "Restart" becomes a secondary action |
| Classes | List | Nothing essential |
| Health | Overview | Readings become metrics |

### What Jobs changed in the proposal

- **Views** are a separate slot of the list. Without them, Jobs and Failures would each need two tables on one page.
- **Area status in the frame.** "Live", "Polling" and "Stale" apply to the whole package. The frame gets exactly one slot for it.
- **Counters in the menu,** for example for open failures.
- **Locked confirmation with a reason.** If the number of failures changes while the dialog is open, "Retry" must no longer fire.
- **Pagination without a total.** Jobs only knows "there is more", `moox-test` knows the total. The list must support both.

### What Jobs would have to give up

- The search for a job ID is only on the Jobs page, no longer at the top of every page.
- "Pause all" is only on Overview and Queues, no longer on every page.
- The settings become a page instead of a dialog.
- What Jobs calls "Density" selects sections. The density of the platform controls row heights. Jobs needs another name for it, such as "View profile".

### Effect on the four known bugs

The templates solve two of them: a failed request no longer replaces the whole UI, and single failures can be reached. The API can already filter by group today. For delayed paging, the page number in the address helps, provided the shared router evaluates it. Jobs itself must fix that "Recent runs" does not update.

## Different versions of the UI

In the monorepo, every app builds its packages from the same source state. The problem starts when crates are published separately and installed with their own finished JavaScript.

| | Built in | Loaded together in the browser (decided) |
| --- | --- | --- |
| Two packages with different versions | Look different | Both use the version of the app |
| Introducing a new UI | Rebuild and publish every package | Update `moox-admin`, build the app |
| Runs alone | Yes | Yes, the crate comes as a dependency |
| JavaScript per package in the experiment (gzip) | 77 kB | 0.4 kB, plus 77 kB shared once |
| Incompatible change | Affects only rebuilt packages | Can affect all packages |

In the experiment, the main action was once on the right and once on the left with a built-in UI. With a shared UI, both packages changed together without being rebuilt.

The approach is proven. [Grafana](https://grafana.com/developers/plugin-tools/key-concepts/npm-dependencies) gives plugins its own UI library at runtime. [Shopify](https://shopify.dev/changelog/posts/the-polaris-cdn-is-adopting-semantic-versioning) ships compatible updates automatically and larger steps only on request.

### How it works in Moox

Sharing happens in the browser, not in Rust. When a page opens, the browser loads the shared UI as a separate file. Packages contain no copy of it, and the Rust crate only serves the file.

1. `moox-admin` serves React, the components and their CSS under its own address.
2. Packages build without these parts. An [import map](https://developer.mozilla.org/docs/Web/HTML/Element/script/type/importmap) in the page points to the version of the app.
3. Cargo merges compatible versions into one. A `links` entry in the crate prevents two incompatible ones; the build then fails. This entry is meant for native libraries, so the error message needs an explanation in the documentation.

### Rules for changes to the UI

- **Within a major version, things are only added.** Removing or renaming is forbidden. In the experiment, a renamed template led to an empty page.
- **Deprecated parts stay** at least until the next major version and are reported.
- **A new major version is expensive.** All packages of an app must support it before the app can switch.
- **Visible changes** to templates are listed in the changelog with a before and after image, because they take effect everywhere.

## Justified deviations

A chart or a block editor fits into no table. There are three levels, each demanding more than the one before.

| Level | What the package may do | What it needs |
| --- | --- | --- |
| 1. Variant | Use the provided options and slots | Nothing |
| 2. Free area | Draw its own content in a section, such as throughput in Jobs | Only color variables; frame, title and actions stay shared |
| 3. Custom page | Leave the template, for example for the block editor | An entry in the exception list; the frame stays shared |

An entry names the rule, the place, the reason, the owner and an expiry date. After that date the check fails. The list lives in the package and is visible in review.

**Twice means shared:** when a second package needs the same deviation, it becomes a variant in `moox-admin`. The UI grows from real demand.

## Automated checks

Templates prevent mistakes while writing, checks catch bypasses.

| Check | Finds | When |
| --- | --- | --- |
| TypeScript | Wrong slots, missing titles, own classes | While writing |
| Lint | Own buttons, tables, dialogs, own CSS, fixed colors | `just lint` |
| Page check in the browser | Pages without a template, a second main action, deviating position | `just test` |
| Image comparison | Unintended changes to components, light and dark | Only in `moox-admin` |
| Interface comparison | Removed or renamed parts | Before every release of the UI |

A lint experiment with a few rules found 58 places in 15 of 29 files in the code at that commit: 31 own controls, 13 own frame parts, 8 titles, 3 tables, 2 fixed colors and 1 dialog. Some of them move into the shared UI as templates.

[`@shadcn/lint`](https://github.com/shadcn-ui/lint) is already named in the README. It covers classes and colors, but according to its description no custom HTML elements. That needs a few rules of our own.

Humans and Moox AI use the same commands, so the checks apply to both. A generator for new packages should start with a template right away.

## Admin shell, navigation and login

The admin shell is part of `moox-admin` and not a separate application. Every package brings it along. This removes `moox-webshell` and `datio-webshell`.

- **One package:** the shell shows only its own menu.
- **Several packages:** every crate registers its area with name, icon, address and group at `moox-admin`. The shell shows the same menu everywhere, plus a shared start page.
- **Order in the menu:** the groups are fixed, for example content, operations and system. A package chooses a group and cannot put itself first.
- **Without navigation:** the app can hide the menu. Pages and templates stay the same.

### Login

Whether a login is required depends neither on the shell nor on visible navigation.

- **The server protects.** It checks every page and every API request. A hidden menu protects nothing. This protection is still missing: the APIs are [open](user_api-protection_nvp9s.md).
- **The shell only displays.** If the app has a login, the shell supplies the login form and user menu in the shared look.

### What does not belong in the package

- **Other packages:** `moox-admin` knows none of them. Jobs depends on `moox-admin`, never the other way round.
- **Users, permissions and tenancy:** they stay separate crates. Through an interface, `moox-admin` only asks who is signed in, which tenant applies and what the person may see.

### Interaction with the theme

The theme defines colors, font, radii and spacing. The templates define the arrangement. Variants such as density or menu on top or at the side therefore apply to the whole platform and never to a single package.

- **New components** still need a build, but only that of the app. Individual packages need no rebuild.
- **Loading order:** the CSS of the shared UI first, then that of the package, the theme last.
- **Own prefix for the CSS classes of the UI.** Without it, package CSS overrode the header spacing in the experiment, 8 instead of 16 px. With the prefix it stayed correct.
- **Connect spacing explicitly.** With a prefix, Tailwind renames the spacing variable. Without an extra line, spacing from the theme would no longer take effect.

## Evidence

The experiments ran outside the repository with two simplified packages, Vite 8, React 19, Tailwind 4 and Chromium. No Laravel Rust application was involved.

| Statement | State | Basis |
| --- | --- | --- |
| Packages differ today in title, width, pagination and loading state | Verified | Source at `513854f` |
| A built-in UI leads to different placement | Tested | Two packages with UI 1.0 and 1.1 |
| A shared UI changes in both packages without rebuilding them | Tested | Switch from 1.0 to 1.1 |
| A package runs alone with a shared UI | Tested | Second package unreachable |
| Cargo prevents two incompatible versions | Tested | `links` entry; without it Cargo builds both |
| Cargo merges compatible versions | Verified | [Cargo documentation](https://doc.rust-lang.org/cargo/reference/resolver.html) |
| A renamed template results in an empty page | Tested | Chromium |
| The prefix prevents CSS collisions | Tested | Chromium |
| Crates can serve files and bring dependencies | Verified | Documentation of laravel-rust 0.5.0 |
| Import maps work in current browsers | Verified | [From Chrome 89, Firefox 108, Safari 16.4](https://web.dev/blog/import-maps-in-all-modern-browsers) |
| Five templates are enough for the current pages | Assumed | Jobs checked with types, the others on paper |
| The templates also fit the proposalned packages | Assumed | Can only be checked with the first resources |
| Registering areas in the shared menu | Assumed | Not built yet |
| Base UI and TanStack can be shared the same way | Assumed | Only React in the experiment |
| Shell, login integration, templates and theme fit into one package | Assumed | Only frame and list template in the experiment |

## Risks

| Risk | Precaution |
| --- | --- |
| A bug in the UI hits all packages at once | Image and interface comparison before every release; way back through the previous version |
| Templates become too rigid and are bypassed all the time | Count exceptions; if they pile up in one place, the template is wrong |
| Templates collect more and more options | A new variant only on the second demand |
| Strict security rules (CSP) block the import map | Allow it with a nonce or hash when setting up CSP |
| A published crate contains no built frontend | Today it still builds and shows an empty page; check before publishing |
| The shared package becomes a dumping ground | It knows no other package; users, permissions and tenancy stay separate crates |

## Order after approval

1. Confirm the list, detail and overview templates, then work out form and settings in the same way.
2. Prove shared delivery in a real Laravel Rust app. If that fails, the built-in UI is the way back and the templates stay unchanged.
3. Convert `moox-test`, then Jobs, then Datio.
4. Let checks report at first, then make them mandatory for every converted package.
5. Remove `moox-webshell` and `datio-webshell` once their packages are converted.

## Decisions

### Decided

- Every package runs on its own, without an additional shell application.
- The shared UI comes from a crate that all packages with an admin UI include. The browser loads it from there; it is not built into every package.
- One package is in principle enough for admin shell, components and given layouts.
- Login and visible navigation are independent of it.
- The admin UI uses shadcn/ui, the block editor is Gutenberg.

### Proposed

- **Strictness:** the five templates and the rules for actions are mandatory, with three levels of deviation.
- **Exceptions and new variants:** one fixed person per platform approves them until more people contribute.
- **Third-party packages:** the check is shipped and recommended, but not enforced.
- **Boundaries:** users, permissions and tenancy stay separate crates, both webshells are removed.
- **Checks and order of conversion:** as described above.

### Open

- Are the changes to Jobs acceptable? They are listed under [What Jobs would have to give up](#what-jobs-would-have-to-give-up).

### Discussed only, not part of this proposal

`moox-admin` covers the admin only. The structure of the website is not final. Shared components for website and block editor, and editing directly in the website, are not decided either.

## Sources

- This repository at commit `513854f`
- [laravel-rust 0.5.0](https://crates.io/crates/laravel-rust): bundled documentation on packages and addresses
- [Cargo: Dependency Resolution](https://doc.rust-lang.org/cargo/reference/resolver.html)
- [Grafana: npm dependencies in plugins](https://grafana.com/developers/plugin-tools/key-concepts/npm-dependencies) and [the compatibility tool Levitate](https://grafana.com/blog/2022/09/14/is-your-plugin-compatible-with-grafana-theres-a-tool-for-that)
- [Shopify: versioning of Polaris](https://shopify.dev/changelog/posts/the-polaris-cdn-is-adopting-semantic-versioning)
- [@shadcn/lint](https://github.com/shadcn-ui/lint)
- [MDN: import maps](https://developer.mozilla.org/docs/Web/HTML/Element/script/type/importmap) and [web.dev: browser support](https://web.dev/blog/import-maps-in-all-modern-browsers)
