# C# probes of .NET behaviour

A .NET console that probes specific .NET behaviour the Rust port must reproduce exactly (so far:
`TimeSpan` tick truncation in the hot loop). It references the C# engine
(`../../../../BallisticCalculator.Net/BallisticCalculator`) by project reference and dumps
results with full precision (doubles as the 16 hex digits of their bits) into
`tests/data/golden/`, which the Rust tests compare against. The dumps are committed; rerun a
probe only when it changes or the C# baseline does.

It is **not** a trajectory golden suite: trajectories are verified by the ported C# tests with
their original tolerances (`CLAUDE/PLAN0.md`, Decisions, 2026-12-13).

Targets `net8.0` (the runtime of the C# library; the dumps come from it) and `net10.0` (only to
see whether newer runtimes differ). `RollForward=LatestPatch`: the newest installed .NET 8 patch,
never a newer major version.

Run from `BallisticCalculator/` (Windows, PowerShell):

```powershell
dotnet run --project tools/golden -c Release -f net8.0 -- timespan tests\data\golden\timespan.tsv
```

| Mode | File | What |
|---|---|---|
| `timespan` | `timespan.tsv` | `TimeSpan.FromSeconds(x).TotalSeconds` for the hot loop's `dt` values; also prints which closed formula matches |

Building it writes `bin/`/`obj/` into the referenced C# project folders (git-ignored there).
