import tempfile
import unittest
from pathlib import Path

from ci import EVERYTHING, select


def rust(apps, frontend=False):
    return {"frontend": frontend, "rust": True, "apps": apps}


NOTHING = {"frontend": False, "rust": False, "apps": ""}
FRONTEND = {"frontend": True, "rust": False, "apps": ""}


class Selection(unittest.TestCase):
    def setUp(self):
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        self.root = Path(tmp.name).resolve()
        (self.root / "Cargo.toml").write_text('[workspace.dependencies]\nserde = { version = "1" }')
        for name, dependency in [
            ("crates/core", None), ("crates/unused", None),
            ("crates/service", "../core"), ("blueprints/api", "../../crates/service"),
            ("blueprints/worker", "../../crates/core"), ("blueprints/web", None),
        ]:
            folder = self.root / name
            folder.mkdir(parents=True)
            content = f'[dependencies.alias]\npath = "{dependency}"' if dependency else ""
            (folder / "Cargo.toml").write_text(content)
            (folder / "README.md").write_text("")

    def test_routes(self):
        for files, expected in [
            (["STATUS.md", "work/issues/a.md", "crates/core/README.md"], NOTHING),
            (["blueprints/web/README.md"], NOTHING),
            (["design/board/frames/list--a1.html", "design/boards.toml"], NOTHING),
            (["packages/a/view.tsx", "vite.config.ts", "README.md"], FRONTEND),
            (["packages/a/style.css", "packages/a/package.json", "pnpm-lock.yaml"], FRONTEND),
            (["blueprints/web/app.rs"], rust("web")),
            (["crates/core/src/lib.rs"], rust("api worker")),
            (["crates/core/openapi.json"], rust("api worker", True)),
            (["crates/service/src/lib.rs", "blueprints/web/app.rs"], rust("api web")),
            (["crates/service/src/lib.rs", "packages/a/view.tsx"], rust("api", True)),
            (["crates/unused/src/lib.rs"], rust("")),
            (["crates/service/Cargo.toml"], EVERYTHING),
            (["crates/deleted/src/lib.rs", "README.md"], EVERYTHING),
            (["blueprints/deleted/README.md"], EVERYTHING),
            (["packages/a/file.ts", "Cargo.toml"], EVERYTHING),
            (["package.json"], EVERYTHING),
            (["xtask/src/generate.rs"], EVERYTHING),
            ([".github/workflows/ci.yml"], EVERYTHING),
            ([], EVERYTHING),
        ]:
            with self.subTest(files=files):
                self.assertEqual(select(self.root, files), expected)

    def test_unresolved_dependency_graph_selects_everything(self):
        (self.root / "crates/unused/Cargo.toml").write_text("[broken")
        self.assertEqual(select(self.root, ["crates/core/src/lib.rs"]), EVERYTHING)
        (self.root / "crates/unused/Cargo.toml").write_text('[dependencies]\na = { path = "../gone" }')
        self.assertEqual(select(self.root, ["crates/core/src/lib.rs"]), EVERYTHING)
        (self.root / "crates/unused/Cargo.toml").write_text("")
        self.assertEqual(select(self.root, ["crates/core/src/lib.rs"]), rust("api worker"))
        (self.root / "Cargo.toml").write_text('[workspace.dependencies]\na = { path = "crates/core" }')
        self.assertEqual(select(self.root, ["crates/core/src/lib.rs"]), EVERYTHING)


if __name__ == "__main__":
    unittest.main()
