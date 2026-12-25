# Design

Screens designed in [Paraframe](https://paraframe.app), mirrored here so that issues and workers can refer to a fixed state.

```sh
just design-pull              # all boards
just design-pull admin-panel  # one board
```

The command reads Paraframe's local API, so it needs `curl` and the open, signed-in app on the same computer. It does not run in CI.

After the pull it builds a gallery of the pulled boards in `.xtask/design/` and opens it in the browser. The gallery shows every screen with its ID and status, and a click opens the screen as a page. It is local and never committed. If the pull fails, the gallery shows the last state in the repository.

## Layout

```text
design/
├── README.md
├── boards.toml          # folder name = Paraframe board ID
└── <board>/
    ├── README.md        # handwritten: status of every screen
    ├── board.json       # generated: IDs, titles, sizes, links
    ├── design-guide.md  # generated, only for a style of our own
    └── frames/          # generated: <title>--<id>.html
```

## Rules

- **Paraframe is the source.** Change a screen there and pull again. Never edit generated files. The next pull overwrites them.
- **Refer to a screen by its ID,** for example `kzwh15m4q3`. It survives renaming and moving. The file name follows the title.
- **Commit a usable state,** not every step of the polishing. The repository is public, so check new screens for private content first.
- **Deleting a screen in Paraframe deletes its file.** Git keeps the earlier version.

A board without a style of its own follows the stock guide of Paraframe. That text is not ours, so the pull leaves it out. Example addresses use `example.com`.

The HTML is a reference for layout, spacing and content, not code to copy. Paraframe adds its base styles and the images behind `avatar:` addresses, so a file opened directly in a browser looks incomplete. The gallery adds a stand-in for these styles and shows initials instead of portraits. Icons that only Paraframe can resolve appear as dashed boxes. Paraframe stays the reference for exact looks.

## Status

A board holds variants and drafts next to finished screens. The table in the board README gives each screen a status. Its first column is the ID in backticks. The pull reports screens without a row and rows without a screen.

| Status | Meaning | Set by |
| --- | --- | --- |
| `draft` | In progress, not a basis for implementation | Anyone |
| `variant` | An alternative that is not built | A human |
| `binding` | Build it like this | A human |
| `implemented` | Built. The code is authoritative from now on | The assignee of the issue |

Designs show how something should look. [Issues](../work/README.md#issues) say what is built and why.
