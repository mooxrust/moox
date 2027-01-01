---
id: cutyp
title: Fit the Scalar API docs to Moox and serve them through login
type: feature
status: open
priority: 4
scope:
- moox/moox-api
affects:
- moox/moox-test
- moox/moox-admin
- moox/moox-webshell
- moox/moox-tenancy
- moox/moox-components
parent: ucdz9
blocked_by: []
assignee: null
github: null
---

# Fit the Scalar API docs to Moox and serve them through login

## Description

The maintainer asked on 2026-12-31 to fit the Scalar API docs to Moox. This issue records that request and the concept check. The text below separates current behavior from the proposal. Nothing here is approved for implementation until a human sets the issue ready.

## Current behavior

Observed on `a3818e8451a145b24346354549c3b4ac0d2a356f`:

- `GET /api/admin/v1/docs` serves Scalar. The HTML title is `Scalar`. The page embeds the OpenAPI document and passes no `data-configuration`.
- The page loads the pinned `@scalar/api-reference` standalone build `1.89.0` from `GET /api/admin/v1/docs/scalar.js` on the same origin. That pin is recorded in [Serve the Scalar docs script from the app](api_serve-the-scalar-docs-script-from-the-app_w3bhy.md).
- One OpenAPI document covers the whole admin API. Its title is `Moox API`. Website, block and custom APIs are not served yet.
- Guests are rejected before the HTML is rendered and receive JSON `401`.
- `GET /tenancy/login` returns the text `login`. A successful login redirects to `/tenancy/me`. There is no return URL.
- The [admin shell](admin_shared-ui_karc4.md) is not built. The current admin host is `moox-webshell`.
- This Scalar build treats hosts with the `.test` suffix as development hosts, so the default page shows developer tools on the local reference app.
- The pinned build has no `hideLogo` option. `showDeveloperTools: "never"` removes the top bar, including Generate SDK, Deploy and the logo. The sidebar footer `Powered by Scalar` has no hide flag. Remaining links to scalar.com can be hidden with `customCss`. The MIT license stays in the crate.
- The docs HTML test rejects `https://` in the page. Fonts, CSS and scripts must stay on the same origin.
- Datio does not register the API provider, so it has no Scalar docs route.

## Requested sequence

1. Capture a screenshot of the current Scalar page before changing it.
2. Add Scalar configuration, then capture a second screenshot and compare the two.
3. Build a Moox host around Scalar so a visitor can move among the APIs, and generate these entries:
   - all APIs, which the maintainer expects inside the admin shell
   - one entry per API
   - a public entry without login, when a public API exists

Protected entries use the Moox login. A guest who opens them in a browser must reach login and return to the requested docs page. A bare auth error is not an acceptable end state.

## Concept check

Configuration can hide the developer tools, Ask AI, Open in AI links and the Scalar client button, set the theme to `none`, and restyle the page with Moox CSS variables and IBM Plex from the same origin. It cannot turn Scalar into the React admin UI. Local code samples for client libraries are not the Generate SDK product and can stay.

Proposed configuration, not yet decided:

```json
{
  "showDeveloperTools": "never",
  "agent": { "disabled": true },
  "hideOpenInAiLinks": true,
  "hideClientButton": true,
  "theme": "none"
}
```

`customCss` then maps the tokens from `moox-components` and hides remaining links to scalar.com. The page title should name the Moox API, not Scalar.

All APIs cannot live inside the admin shell until that shell exists. Until then the docs host is its own page. Later the admin shell can link to it. Embedding Scalar as a custom page inside the shell needs a recorded reason, because Scalar is a full-page reference and the shell treats a custom page as a deviation. Login and visible navigation stay independent of the shell. The server protects the page.

One entry per API means one entry per API family that is actually served. Today that is only the admin API. Crate areas stay sections of that document. They are not separate APIs.

A public entry has no target until an API is explicitly opened. The [website API](api_website_eswoq.md) stays closed while headless mode is off. Do not treat still-open routes outside the contract as the public Scalar API.

The shared login and the return to the requested page belong to [the admin login](admin_login_hrug9.md). This issue uses that login and does not add a second form. Until that login can return the visitor, the protected docs entries cannot meet the login requirement. JSON `401` stays correct for API clients.

Steps 1 and 2 can proceed on the current admin docs page. Step 3 for protected pages waits for the login return. The all-APIs entry can exist as its own page before the admin shell. The public entry waits for an opened API.

Screenshots belong in the implementation pull request. They must not show credentials.

## Open

- Whether all APIs is a docs page that the admin shell links to, or a custom page inside that shell.
- Whether each API family gets its own generated shell, or one docs host renders every entry.
- The exact docs routes. `/admin` and `/api` are reserved namespaces.
- Whether the public docs page appears only when that API is explicitly open.

## Done when

- Before any docs change, the implementation pull request contains a screenshot of the current Scalar page.
- After configuration, a second screenshot shows the same page without Scalar branding, Ask AI or SDK and deploy links, and with Moox type and color.
- The docs page still loads Scalar only from the same origin.
- A guest who opens a protected docs URL in a browser reaches the Moox login and returns to that URL after sign-in. An API client still receives 401.
- One host lists the APIs that exist, and each of those APIs also has its own docs entry.
- A public docs entry exists only for an API that is explicitly open, and that entry does not require login.
- The Moox API README describes the configured docs and the entries.
