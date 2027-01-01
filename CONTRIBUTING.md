# Contributing

Start with a local build using the README. Try an outage or a machine fault before changing the model. Issues are welcome in English or বাংলা. Attach a [scenario file](docs/scenarios.md) if you can: press **Save File** right after the problem appears. Otherwise include the seed, simulated time and command sequence. Add the version, what you expected and what you observed. Use generated data only.

For a change, branch from main and add a regression test. Keep machine IDs, metric keys and protocol addresses stable. Document model assumptions, update both UI languages and include a screenshot for visual changes. Do not add vendor binaries, private data, physical device access or credentials.

```sh
rustup target add wasm32-unknown-unknown
npm ci --prefix ui
npm test --prefix ui
npm run build --prefix ui
cargo fmt --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
cargo build --locked
python3 tests/smoke.py target/debug/karkhana-simulator
python3 tests/labs.py target/debug/karkhana-simulator
```

`npm test` builds the browser demo into `ui/dist-demo` and checks it against `tests/reference.json`, the same run the Rust tests check. If you change the model on purpose, update that file with `UPDATE_REFERENCE=1 cargo test --test reference`. `npm run test:browser --prefix ui` checks the layout in both languages and needs Google Chrome.

`tests/labs.py` runs the programs in `docs/labs` and checks the answers given there. Keep the English and বাংলা pages in step.

If dependencies change, regenerate notices with `python3 scripts/notices.py` and review the diff. Open a pull request describing how to reproduce your test. Contributions are under Apache-2.0. Report security problems privately as described in [SECURITY.md](SECURITY.md). Everyone taking part follows the [code of conduct](CODE_OF_CONDUCT.md).
