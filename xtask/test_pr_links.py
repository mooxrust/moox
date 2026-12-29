import unittest

from pr_links import problems

SHA = "9a2e3b5" + "0" * 33
PATH = "work/issues/repo/xtask_example_a1234.md"


def link(ref):
    return f"- Work item: [a1234](https://github.com/mooxrust/moox/blob/{ref}/{PATH})"


class IssueLink(unittest.TestCase):
    def check(self, body, exists=True):
        return problems(body, lambda commit, path: exists)

    def test_accepts_an_issue_at_a_commit(self):
        self.assertEqual(self.check(link(SHA)), [])

    def test_rejects_links_that_break(self):
        for ref in ["alf_claude_repo_example", "main", "9a2e3b5"]:
            self.assertEqual(len(self.check(link(ref))), 1, ref)
        self.assertEqual(len(self.check(link(SHA), exists=False)), 1)
        self.assertEqual(len(self.check(link(SHA) + "\n" + link("main"))), 1)

    def test_requires_a_link_or_a_reason(self):
        for body in ["", PATH, "- Work item:", "- Work item: no issue,", f"<!-- {link(SHA)} -->"]:
            self.assertEqual(len(self.check(body)), 1, body)
        self.assertEqual(self.check("- Work item: no issue, prunes finished issues\r\n"), [])


if __name__ == "__main__":
    unittest.main()
