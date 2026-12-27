"""Select pull request checks from the changed paths (Python 3.11+, no Rust build needed).

Usage: ci.py [base]. Without a base revision every check and every app is selected.
"""
import re
import subprocess
import sys
import tomllib
from pathlib import Path

EVERYTHING = {"frontend": True, "rust": True, "apps": "all"}


def load(directory):
    return tomllib.loads((directory / "Cargo.toml").read_text(encoding="utf-8"))


def dependencies(directory):
    manifest = load(directory)
    for table in [manifest, *manifest.get("target", {}).values()]:
        for group in ("dependencies", "dev-dependencies", "build-dependencies"):
            for spec in table.get(group, {}).values():
                if isinstance(spec, dict) and "path" in spec:
                    yield (directory / spec["path"]).resolve(strict=True)


def affected(root, changed):
    """Names of the apps that contain or depend on a changed directory."""
    crates = root / "crates"
    apps = {p.parent for p in (root / "blueprints").glob("*/Cargo.toml")}
    if not apps or any(not re.fullmatch("[a-z0-9][a-z0-9-]*", p.name) for p in apps):
        raise ValueError("missing or invalid blueprint")
    shared = load(root).get("workspace", {}).get("dependencies", {}).values()
    if any(isinstance(spec, dict) and "path" in spec for spec in shared):
        raise ValueError("path dependencies in [workspace.dependencies] are not resolved")
    reverse = {}
    for directory in apps | {p.parent for p in crates.glob("*/Cargo.toml")}:
        for dep in dependencies(directory):
            if dep.parent != crates or not (dep / "Cargo.toml").is_file():
                raise ValueError(f"{directory} depends on unexpected path {dep}")
            reverse.setdefault(dep, set()).add(directory)

    # Follow reverse path dependencies, including cycles through dev-dependencies.
    selected = set(changed)
    pending = list(changed)
    while pending:
        for consumer in reverse.get(pending.pop(), ()):
            if consumer not in selected:
                selected.add(consumer)
                pending.append(consumer)
    return " ".join(sorted(app.name for app in apps & selected))


def select(root, files):
    if not files:
        return EVERYTHING
    frontend = False
    changed = set()
    for file in files:
        parts = Path(file).parts
        # Generation requires the README of a blueprint, so removing one is not a docs change.
        if file.endswith(".md") and (parts[0] != "blueprints" or (root / file).is_file()):
            continue
        # Mirrored designs are reference material that no build reads.
        if parts[0] == "design":
            continue
        # Rust checks never read frontend sources; crates only receive the built dist/.
        if parts[0] == "packages" or file in ("pnpm-lock.yaml", "vite.config.ts"):
            frontend = True
            continue
        if file.endswith("openapi.json"):
            frontend = True
        # Manifests can change the dependency resolution of the whole workspace.
        # Everything unknown, including tooling and removed components, checks everything.
        if len(parts) < 3 or parts[0] not in ("crates", "blueprints") or parts[-1] == "Cargo.toml":
            return EVERYTHING
        directory = root / parts[0] / parts[1]
        if not (directory / "Cargo.toml").is_file():
            return EVERYTHING
        changed.add(directory)
    try:
        apps = affected(root, changed) if changed else ""
    except (OSError, ValueError) as error:
        print(f"Selecting everything: {error}", file=sys.stderr)
        return EVERYTHING
    return {"frontend": frontend, "rust": bool(changed), "apps": apps}


def main():
    result = EVERYTHING
    if len(sys.argv) > 1 and sys.argv[1]:
        # Include both sides of moves. A failed diff must fail the job, not look like a docs change.
        diff = subprocess.check_output(["git", "diff", "--no-renames", "--name-only", "-z",
                                        sys.argv[1], "HEAD", "--"])
        result = select(Path.cwd().resolve(), [p.decode() for p in diff.split(b"\0") if p])
    for name, value in result.items():
        print(f"{name}={str(value).lower()}")


if __name__ == "__main__":
    main()
