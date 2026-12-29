"""Check that a pull request links its issue permanently (no Rust build needed).

Reads the description from PR_BODY. Run it in a checkout that contains the linked commits.
"""
import os
import re
import subprocess
import sys

LINK = re.compile(r"https://github\.com/mooxrust/moox/blob/([^/\s)]+)/(work/issues/[\w./-]+\.md)")
NO_ISSUE = re.compile(r"^- Work item[^:\n]*:\s*no issue, \S+", re.IGNORECASE | re.MULTILINE)
HELP = """Link the issue at a commit, so the link survives the branch and the issue file:
  https://github.com/mooxrust/moox/blob/<full commit SHA>/work/issues/<product>/<issue>.md
For work without an issue write "- Work item: no issue, <reason>"."""


def exists(commit, path):
    return subprocess.run(["git", "cat-file", "-e", f"{commit}:{path}"], capture_output=True).returncode == 0


def problems(body, exists=exists):
    body = re.sub(r"<!--.*?-->", "", body.replace("\r\n", "\n"), flags=re.DOTALL)
    links = LINK.findall(body)
    found = []
    for ref, path in links:
        if not re.fullmatch("[0-9a-f]{40}", ref):
            found.append(f"{path} is linked at {ref}, not at a full commit SHA.")
        elif not exists(ref, path):
            found.append(f"{path} does not exist at {ref} in the history of this pull request.")
    if not links and not NO_ISSUE.search(body):
        found.append("The description does not link an issue.")
    return found


if __name__ == "__main__":
    found = problems(os.environ["PR_BODY"])
    for problem in found:
        print(f"::error title=Issue link::{problem}")
    if found:
        sys.exit(HELP)
