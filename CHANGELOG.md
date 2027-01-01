# Changelog

Notable changes to Karkhana Simulator. Versions follow [Semantic Versioning](https://semver.org).

## Unreleased

### Added

- Three guided labs in English and বাংলা, with questions, answers and example programs ([#3](https://github.com/Manjurul-Islam/karkhana-simulator/issues/3))

## 0.2.0 - 2027-01-02

### Added

- Scenarios: save what you did in the dashboard as a small file and replay it with identical readings, in the app or the browser demo ([#2](https://github.com/Manjurul-Islam/karkhana-simulator/issues/2))
- `karkhana-simulator run FILE...` plays scenarios without opening a port and exits with pass or fail
- `GET` and `POST /api/scenario`, and three example scenarios
- `--help` and `--version`
- Security policy, code of conduct, and issue and pull request templates
- Clippy checks on every build, and a weekly build with a dependency audit
- The demo is tested and published automatically from `main`

### Changed

- The browser demo runs the same Rust engine as the app, compiled to WebAssembly. It previously used a separate model with different readings. ([#1](https://github.com/Manjurul-Islam/karkhana-simulator/issues/1))
- A seed gives identical readings on every operating system. Some readings may differ from 0.1.0 in the last digit.
- GitHub Actions moved to their current major versions

### Fixed

- Most reading names and alarms stayed in English when the dashboard was set to বাংলা
- The "Open Demo" link shown when the server is offline led back to the offline server

## 0.1.0 - 2027-01-01

First public release.

### Added

- Six virtual machines: effluent treatment, dye vessel, steam boiler, air compressor, water softener and power house
- 30 synthetic readings with repeatable seeds, machine faults and plant-wide power outages
- Dashboard in English and বাংলা with history charts
- REST API and WebSocket stream
- Read-only Modbus TCP, Modbus RTU over TCP, S7 and SLMP endpoints on localhost
- Builds for Windows x64, Linux x64 and macOS Apple Silicon, plus a Dockerfile