// Build the browser demo into dist-demo: the normal dashboard plus the Rust engine as WebAssembly.
// Needs: rustup target add wasm32-unknown-unknown
import { execFileSync, execSync } from "node:child_process";
import { createHash } from "node:crypto";
import { copyFileSync, readFileSync, writeFileSync } from "node:fs";

const target = "wasm32-unknown-unknown";
execFileSync(
  "cargo",
  [
    ...["rustc", "--locked", "--release", "--lib", "--crate-type", "cdylib"],
    ...["--target", target, "--no-default-features"],
  ],
  {
    cwd: "..",
    stdio: "inherit",
    env: {
      ...process.env,
      CARGO_PROFILE_RELEASE_OPT_LEVEL: "s",
      CARGO_PROFILE_RELEASE_STRIP: "true",
    },
  },
);
const engine = `../target/${target}/release/karkhana_simulator.wasm`;
// The hash in the URL stops browsers from pairing a new page with a cached older engine.
const hash = createHash("sha256").update(readFileSync(engine)).digest("hex");
execSync(
  "npx tsc --noEmit && npx vite build --base ./ --mode demo --outDir dist-demo",
  {
    stdio: "inherit",
    env: { ...process.env, VITE_ENGINE: hash.slice(0, 12) },
  },
);
copyFileSync(engine, "dist-demo/engine.wasm");
writeFileSync("dist-demo/.nojekyll", "");
