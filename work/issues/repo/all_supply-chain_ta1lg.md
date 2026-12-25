---
id: ta1lg
title: Introduce supply chain security, dependency auditing and license checks
type: task
status: open
priority: 4
scope: [repo/*]
affects: []
parent:
blocked_by: []
assignee:
github:
---

# Introduce supply chain security, dependency auditing and license checks

## Description

The [repository license](../../../LICENSE) does not check third-party license terms. Cover Rust and frontend dependencies, including transitive dependencies, and detect accidentally committed secrets. Coordinate PR checks with the [pull request CI](../../../README.md#pull-request-ci).

## Done when

- Run dependency vulnerability and license checks on pull requests and schedule recurring vulnerability scans. Document the license policy, severity thresholds and review process for time-limited exceptions.
- Configure secret scanning and push protection where available, or document and test equivalent controls. Define who receives alerts and how to respond without exposing secrets in logs.
- Verify with safe fixtures that a vulnerable dependency, a disallowed license and a synthetic secret are detected. Report unavailable checks explicitly.
