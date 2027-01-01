# Local API

All clients share one synthetic timeline. Start another process with a different `PORT` and `PLC_BASE=0` for an independent session. No authentication or persistence. Use only on a trusted local machine.

* `GET /api/state` returns `time_s`, `outage`, `paused`, `speed` and `machines`. Each machine has `id`, `name`, `running`, `fault`, `alarm` and `metrics`. Read each metric by `key`; use `value` and `unit` together. `min` and `max` are display ranges, not certified operating limits.
* `GET /api/history` returns up to 300 snapshots oldest first. Commands at the same simulated second replace the last point. History is in RAM; restart or reset clears it. Save CSV with `python3 examples/record.py > readings.csv`.
* `GET /ws` upgrades to WebSocket. Receive the latest JSON snapshot immediately, then one per tick or change. Slow readers may skip intermediate frames. Reconnect to fetch the newest state. Run `node examples/live.mjs` for ten messages.
* `POST /api/control` takes exactly one JSON command, max 4096 bytes, and returns a snapshot. Invalid commands return 400; malformed requests may return 4xx before validation. Browser controls and sockets require a matching local HTTP origin. No CORS.
* `GET /api/scenario` returns everything since the last reset as a [scenario file](scenarios.md).
* `POST /api/scenario` takes a scenario file up to 1 MB, restarts the timeline with its seed and plays it. Returns a snapshot, or 400 with the reason. While a scenario is open, snapshots also have `scenario` with `name`, `checks`, `passed`, `failed`, `failures` (the first five) and `finished`.

```sh
control() {
  curl -fsS http://127.0.0.1:8986/api/control -H 'Content-Type: application/json' -d "$1"
}
control '{"paused":true}'
control '{"machine":"boiler","fault":true}'
control '{"machine":"boiler","fault":false}'
control '{"machine":"compressor","running":false}'
control '{"machine":"compressor","running":true}'
control '{"speed":5}'
control '{"paused":false}'
control '{"outage":true}'
control '{"outage":false}'
control '{"reset":true}'
```

Machines: `etp`, `dye`, `boiler`, `compressor`, `softener`, `power`. Speed is 1, 5 or 20 simulated seconds per wall clock second. Reset starts at the original seed, running at 1×. Pause freezes the clock, not controls. No API accepts an industrial network target.
