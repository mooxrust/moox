---
id: ta1lg
title: Introduce supply chain security, dependency auditing and license checks
type: task
status: open
priority: 3
scope: [repo/*]
affects: []
milestone:
plan:
parent:
blocked_by: []
assignee:
github:
---

# Introduce supply chain security, dependency auditing and license checks

## Description

Legacy priority 3. Proposed classification under the new scheme is P7 (pending triage) until an urgent defect is confirmed or another priority is agreed.

The [repository license](all_license_v9mas.md) does not check third-party license terms. Cover Rust and frontend dependencies, including transitive dependencies, and detect accidentally committed secrets. Coordinate PR checks with [CI](all_ci_y2q33.md).

## Done when

- Run dependency vulnerability and license checks on pull requests and schedule recurring vulnerability scans. Document the license policy, severity thresholds and review process for time-limited exceptions.
- Configure secret scanning and push protection where available, or document and test equivalent controls. Define who receives alerts and how to respond without exposing secrets in logs.
- Verify with safe fixtures that a vulnerable dependency, a disallowed license and a synthetic secret are detected. Report unavailable checks explicitly.
