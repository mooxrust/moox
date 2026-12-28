---
impact: minor
---

Pending `github.com` orders are fetched from the GitHub REST API and stored as repository metadata without computed scores. Rate limits and failed authentication pause dispatch. Permanent errors mark the order failed.
