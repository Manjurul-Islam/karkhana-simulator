# Scenarios

[বাংলা](scenarios.bn.md)

A scenario is a small JSON file with a seed, timed commands and checks. Use one to repeat a problem exactly, share it in an issue, or test your own software against the same plant every time.

## Record one

1. Press **Reset** in the dashboard.
2. Do what you want to repeat: inject a fault, cut the power, stop a machine.
3. Press **Save File** in the Scenario panel.

The file holds every command since the last reset and the simulated second it happened. It ends with checks for the state of each machine when you saved. Pauses and speed changes are left out because they do not affect readings.

The [browser demo](https://manjurul-islam.github.io/karkhana-simulator/) can record and play scenarios too.

## Replay it

**In the dashboard**, press **Open File**. The timeline restarts with the scenario's seed, and your connected clients see it happen live. Use 5× or 20× to go faster. Reset closes the scenario.

**From a terminal**, without a dashboard or any open port:

```sh
karkhana-simulator run examples/scenarios/*.json
```

```text
PASS  examples/scenarios/boiler-fault.json: Boiler fault stops the dye batch (7 of 7 checks passed)
```

Windows does not expand `*`, so name each file there. From source, use `cargo run --release -- run FILE`.

| Exit code | Meaning |
| --- | --- |
| 0 | Every check passed |
| 1 | At least one check failed |
| 2 | A file could not be read or is not a valid scenario |

With Docker, share the folder that holds your files:

```sh
docker run --rm -v "$PWD:/work:ro" ghcr.io/manjurul-islam/karkhana-simulator run /work/my-scenario.json
```

**Over HTTP**, to run a scenario against your own client:

```sh
curl -fsS http://127.0.0.1:8986/api/scenario > my-scenario.json
curl -fsS http://127.0.0.1:8986/api/scenario --data-binary @my-scenario.json
```

Then read `scenario` in `GET /api/state` until `finished` is true.

## Write one

```json
{
  "name": "Boiler trips during a batch",
  "seed": 42,
  "steps": [
    {"at": 30, "machine": "boiler", "fault": true},
    {"at": 31, "expect": {"machine": "boiler", "running": false, "alarm": "Burner lockout"}},
    {"at": 90, "expect": {"machine": "boiler", "metric": "pressure_bar", "below": 4}}
  ]
}
```

- `name` is optional. `seed` is optional and defaults to 42.
- `steps` holds 1 to 5000 steps in time order. `at` is a whole number of simulated seconds, up to 86400. Steps at the same second run from top to bottom.
- A **command** is `{"machine": ID, "fault": true or false}`, `{"machine": ID, "running": true or false}` or `{"outage": true or false}`.
- A **check** goes inside `expect`. Use `{"outage": true or false}`, or a `machine` with any of these:

| Field | Passes when |
| --- | --- |
| `running`, `fault` | The value is the same |
| `alarm` | The English alarm text is the same. `""` means no alarm. |
| `metric` with `above`, `below` or both | The reading is strictly above or below the number |

Machine IDs and metric keys are listed in `GET /api/state`. A misspelled field, machine or metric is an error, not a passing check.

The same file gives the same readings on every operating system and in the browser. A later version may change the model; the changelog will say so. Three examples are in [examples/scenarios](../examples/scenarios).
