---
id: karc4
title: Build the admin shell and layouts
type: feature
status: open
priority: 3
scope: [moox/moox-admin]
affects: [moox/moox-components, moox/moox-test, moox/moox-webshell, repo/npm, repo/docs]
parent:
blocked_by: [y9huf, ucdz9]
assignee:
github:
---

# Build the admin shell and layouts

## Description

Iteration 2 after the [shared UI foundation](components_ui-foundation_y9huf.md). `moox-admin` provides the frame around every admin page and the layouts inside it. Later packages look and work the same without defining placement themselves.

It also renders the definitions from [Moox API V1](api_v1_ucdz9.md). V1 defines the slots of lists, forms, details and relations. The layouts here arrange them and do not define their own.

Jobs and Datio move to this shell and to the central components in later issues, after this shell exists: [Jobs conversion](jobs_convert-the-jobs-ui-to-the-shared-admin-components-and-layouts_dc7k0.md), [Jobs area](jobs_admin-area_brac1.md), [Datio conversion](../datio/worker_convert-the-datio-dashboard-to-the-shared-admin-components-and-l_bbdyk.md) and [Datio shell](../datio/webshell_shared-shell_xxau2.md).

This issue replaces the earlier proposal for one package with components, shell and layouts. Its analysis of the existing pages, the experiments and the risks remain available in the [earlier version](https://github.com/mooxrust/moox/blob/1af0d0b/work/issues/moox/admin_shared-ui_karc4.md).

## Decided by the maintainer

- Components are defined by `moox-components` and implemented in the `moox-admin` package. `moox-admin` contains the shell, navigation, layouts and admin themes, and it delivers the admin UI.
- Every crate with an admin UI uses that delivery. Every package runs on its own, without an additional shell application.
- Login and visible navigation are independent of the shell. The server protects, the shell only displays.
- Components and layouts are implemented only centrally.

## Proposed

### Shell

- Header, menu, user menu, and light and dark mode. Areas follow the [routing target](../../../README.md#conventions) `/admin/<area>`.
- A crate registers its area with name, icon, address and group. The groups are fixed, and a package cannot put itself first.
- With one package, the shell shows only the menu of that package.
- `moox-webshell` and `datio-webshell` are removed once their packages are converted.

### Layouts

| Layout | Structure from top to bottom |
| --- | --- |
| List | Title, description and actions, search, filters, views, table with columns and row actions, pagination |
| Detail | Back, title and actions, properties, sections |
| Form | Back, title, field groups, save and cancel |
| Overview | Title and period, metrics, sections |
| Settings | Title, groups of explanation and fields |

- A package passes content as data. The layout arranges it.
- A page has at most one main action. Final steps always ask for confirmation.
- Search, filters and page are part of the address.
- Pagination works with and without a known total.
- Loading, empty and error states have a fixed place.

### Deviations

1. **Variant:** the package uses the options of a layout.
2. **Free area:** the package draws its own content in one section, such as a chart.
3. **Custom page:** the package leaves the layout but keeps the frame, for example for the block editor. It needs a recorded reason and an owner.

When a second package needs the same deviation, it becomes a variant.

## Open

- Are the changes to Jobs acceptable? They are listed in the [earlier version](https://github.com/mooxrust/moox/blob/1af0d0b/work/issues/moox/admin_shared-ui_karc4.md#what-jobs-would-have-to-give-up).
- Whether the mapping from a field type to a component uses the optional alignment contract of `moox-components`.

## Done when

- Posts and tags in `moox-test` are listed, shown and edited through layouts that are rendered from the UI specification.
- The shell and layouts use the admin components delivered by `moox-admin`.
- Verify direct navigation, keyboard access, narrow layouts, and loading, empty and error states.
- Checks report pages without a layout and deviations without a recorded reason.
