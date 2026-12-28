---
id: kj2jn
title: Fetch repositories of Laravel packages first
type: feature
status: active
priority: 4
scope:
- datio/datio-source-repositories
- datio/datio-source-packagist
affects: []
parent: tw2gi
blocked_by: []
assignee: alf_claude_datio-source-repositories_laravel-first
github: null
---

# Fetch repositories of Laravel packages first

## Description

The four registry sources report about 1,600 GitHub repositories per minute, while 30 are fetched. Orders are taken in the sequence they were reported, so Laravel packages come up by chance and a first pass takes months. The maintainer asked directly for Laravel packages to go first. A Packagist package counts as Laravel when any version depends on laravel/framework, laravel/lumen-framework or illuminate/*, when it has the keyword laravel, or when its name contains laravel. This settles membership for Packagist only. npm, crates.io and Go stay open in tw2gi.

## Done when

- Orders have a priority, and due orders with a higher priority are taken first.
- A separate pass over the Packagist catalog reports Laravel repositories with priority and repeats daily.
- A normal report never lowers a priority.
- Tests cover each Laravel signal, the sequence and the daily repeat.
