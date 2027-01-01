# Karkhana Simulator

[![Build and test](https://github.com/Manjurul-Islam/karkhana-simulator/actions/workflows/check.yml/badge.svg?branch=main)](https://github.com/Manjurul-Islam/karkhana-simulator/actions/workflows/check.yml) [![Latest release](https://img.shields.io/github/v/release/Manjurul-Islam/karkhana-simulator)](https://github.com/Manjurul-Islam/karkhana-simulator/releases/latest) [![License: Apache-2.0](https://img.shields.io/github/license/Manjurul-Islam/karkhana-simulator)](LICENSE)

[বাংলা](README.bn.md) · [API reference](docs/api.md) · [Guided labs](docs/labs/README.md) · [Scenarios](docs/scenarios.md) · [Virtual PLCs](docs/protocols.md) · [Contributing](CONTRIBUTING.md) · [Changelog](CHANGELOG.md) · [Roadmap](https://github.com/Manjurul-Islam/karkhana-simulator/issues?q=is%3Aissue+label%3Aroadmap)

Test a monitoring dashboard without a factory. Run six virtual machines, interrupt power, and see whether your client can tell a single equipment fault from a plant outage. All readings are synthetic. Nothing connects to physical equipment.

[Try the interactive browser demo](https://manjurul-islam.github.io/karkhana-simulator/). It runs the same Rust engine, compiled to WebAssembly, so the readings match the app at the default seed. Run the app for the API and PLC endpoints.

![A boiler fault, then a plant-wide power cut, then the dashboard in Bangla](docs/demo.gif)

## Start locally

No account, cloud service or database is needed. The dashboard is inside the program.

### Download

| System | File |
| --- | --- |
| Windows | [karkhana-Windows-X64.tar.gz](https://github.com/Manjurul-Islam/karkhana-simulator/releases/latest/download/karkhana-Windows-X64.tar.gz) |
| Mac with Apple silicon (M1 or newer) | [karkhana-macOS-ARM64.tar.gz](https://github.com/Manjurul-Islam/karkhana-simulator/releases/latest/download/karkhana-macOS-ARM64.tar.gz) |
| Mac with Intel | [karkhana-macOS-X64.tar.gz](https://github.com/Manjurul-Islam/karkhana-simulator/releases/latest/download/karkhana-macOS-X64.tar.gz) |
| Linux on a PC | [karkhana-Linux-X64.tar.gz](https://github.com/Manjurul-Islam/karkhana-simulator/releases/latest/download/karkhana-Linux-X64.tar.gz) |
| Linux on 64-bit ARM, such as Raspberry Pi OS (64-bit) | [karkhana-Linux-ARM64.tar.gz](https://github.com/Manjurul-Islam/karkhana-simulator/releases/latest/download/karkhana-Linux-ARM64.tar.gz) |

Extract the file, open a terminal in that folder and run `./karkhana-simulator` (Windows: `.\karkhana-simulator.exe`). Then open **http://127.0.0.1:8986**. Stop with Ctrl+C.

The programs are not signed, so your system may block the first start. On a Mac, run `xattr -d com.apple.quarantine karkhana-simulator` in the folder once. On Windows, choose **More info**, then **Run anyway**. To check a download first, compare it with `SHA256SUMS` on the [release page](https://github.com/Manjurul-Islam/karkhana-simulator/releases/latest).

### Docker

```sh
docker run --rm -p 127.0.0.1:8986:8986 ghcr.io/manjurul-islam/karkhana-simulator
```

The image works on PCs and 64-bit ARM. It offers the dashboard, REST API and WebSocket. The virtual PLCs are not reachable from outside the container, so download the program if you need them.

### Build from source

You need Git, stable Rust and Node.js 24:

```sh
git clone https://github.com/Manjurul-Islam/karkhana-simulator.git
cd karkhana-simulator
npm ci --prefix ui
npm run build --prefix ui
cargo run --release --locked
```

## Try a two-minute lab

1. Start in normal operation. Inspect the boiler and the dye house. Record a baseline with `python3 examples/record.py > baseline.csv`.
2. Inject a boiler fault. Watch the machine status, readings and alarm. Clear the fault.
3. Trigger a power outage instead. Compare how many machines changed state. Restore power.
4. Set speed to 5×. Watch the trend lines, pause and inspect the history. Reset to replay from the same seed.

For step-by-step exercises with questions and answers, try the three [guided labs](docs/labs/README.md). The first one needs only a browser.

You can also inspect the effluent treatment plant, compressor, water softener and power house. These models illustrate software behavior, not validated process physics or industrial safety limits.

## Record and replay

Press **Save File** in the dashboard to turn everything since the last reset into a [scenario file](docs/scenarios.md). Open it again to replay the same readings, or run it as an automated test without the dashboard:

```sh
./karkhana-simulator run examples/scenarios/boiler-fault.json
```

It exits with 0 when every check passes and 1 when one fails, so it can go straight into a build.

## Build a client

```sh
curl http://127.0.0.1:8986/api/state
curl -H 'Content-Type: application/json' -d '{"machine":"boiler","fault":true}' http://127.0.0.1:8986/api/control
curl -H 'Content-Type: application/json' -d '{"reset":true}' http://127.0.0.1:8986/api/control
```

Use `node examples/live.mjs` for streaming alarms. [API commands](docs/api.md) and [protocol mapping](docs/protocols.md) describe the available interfaces. The PLC endpoints implement limited read simulations only, not full vendor stacks or physical serial interfaces.

## Settings

| Environment variable | Default | Effect |
| --- | --- | --- |
| `PORT` | `8986` | Local HTTP and WebSocket port |
| `PLC_BASE` | `15020` | First of four consecutive loopback ports; `0` disables all four |
| `SEED` | `42` | Repeatable starting conditions |
| `BIND` | `127.0.0.1` | HTTP bind address. Keep local; Docker uses a separate container network. |

Example: `SEED=17 PORT=8990 PLC_BASE=0 ./karkhana-simulator`. All clients on one process share state. The last 300 samples are kept in memory, not saved after exit. For a second independent session, pick different ports.

## Scope and license

This lab has no authentication. Keep it off shared networks and do not connect it to production control systems. Use simulated data in issues and examples. See [contribution instructions](CONTRIBUTING.md).

Apache-2.0. See [LICENSE](LICENSE), [NOTICE](NOTICE) and [third-party notices](THIRD_PARTY_NOTICES.txt).
