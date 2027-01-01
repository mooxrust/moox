---
id: ant19
title: Separate Laravel Go from Goravel in membership rules
type: bug
status: open
priority: 1
scope:
- datio/datio-source-go
affects:
- laraverse/laraverse
- datio/datio-source-packagist
parent: qhbs1
blocked_by: []
assignee: null
github: null
---

# Separate Laravel Go from Goravel in membership rules

## Description

The Go criteria, sample counts and naming options in qhbs1 use github.com/goravel/framework and github.com/goravel/* for Laravel Go. These belong to a separate framework. Applying that specification would miss official Laravel Go modules and report Goravel usage as Laravel adoption. The official module is go.laravel.com (https://pkg.go.dev/go.laravel.com). Correct the specification before classification ships and audit any derived data.

## Done when

- Correct the rules, examples, baseline and display labels in qhbs1. Match the exact go.laravel.com module path in parsed requirements and distinguish direct from indirect edges.
- Test direct, indirect, Goravel-only, mixed, similar-name and missing-manifest fixtures. Goravel alone never qualifies, and an unknown manifest stays unknown.
- Report distinct module counts separately from version counts. Recompute affected classifications and aggregates if present, or record that none have shipped.
