# Security policy

Karkhana Simulator is a local lab tool with synthetic data and no authentication. Keep it on a trusted machine and never connect it to production control systems.

## Supported versions

Fixes go into the latest release only.

## Report a vulnerability

Use [Report a vulnerability](https://github.com/Manjurul-Islam/karkhana-simulator/security/advisories/new) to send a private report. Please do not open a public issue for it. English or বাংলা is fine.

Include the version, your operating system, the settings you changed (`PORT`, `BIND`, `PLC_BASE`) and the steps to reproduce it. One person maintains this project, so replies are best effort.

## What counts

- A web page or another machine controlling a simulator that uses the default settings
- Malformed API, WebSocket or protocol input that crashes the process or exhausts memory
- A release file that does not match its published checksum
- A vulnerable dependency that affects the running simulator

Exposing the simulator on purpose with `BIND=0.0.0.0` on a shared network is outside the supported setup.
