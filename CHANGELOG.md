# Changelog

Notable changes to Karkhana Simulator. Versions follow [Semantic Versioning](https://semver.org).

## Unreleased

### Added

- Security policy, code of conduct, and issue and pull request templates
- Clippy checks on every build, and a weekly build with a dependency audit

### Changed

- GitHub Actions moved to their current major versions

## 0.1.0 - 2027-01-01

First public release.

### Added

- Six virtual machines: effluent treatment, dye vessel, steam boiler, air compressor, water softener and power house
- 30 synthetic readings with repeatable seeds, machine faults and plant-wide power outages
- Dashboard in English and বাংলা with history charts
- REST API and WebSocket stream
- Read-only Modbus TCP, Modbus RTU over TCP, S7 and SLMP endpoints on localhost
- Builds for Windows x64, Linux x64 and macOS Apple Silicon, plus a Dockerfile
