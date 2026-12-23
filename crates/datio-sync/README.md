# datio-sync

Shared mode and phase types for Datio sources.

`Mode` is derived from [`Progress`](src/lib.rs): initializing, backfilling, normal, backlog and datadump. Sources measure completeness and lag; they do not read a `{SOURCE}_MODE` environment variable.

`Phase` gates the generic index, details and versions stages. A source may skip a stage when a dump or a details document already contains it.

## Current

`derive` is the only way a source chooses its mode. `Phase::allows` still limits which stage may run.

## Strategy

Keep the derivation in this crate so every source reports the same labels to [`datio-core`](../datio-core/README.md).

## Next

Nothing planned.
