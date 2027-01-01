import test from "node:test";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { loadEngine } from "../src/demo.ts";
import { locale } from "../src/locale.ts";

const read = (path) => readFileSync(new URL(path, import.meta.url));
const start = () => loadEngine(read("../dist-demo/engine.wasm"));

test("demo readings match the native engine", async () => {
  // tests/reference.rs checks the native build against this same file.
  const { steps, snapshots } = JSON.parse(
    read("../../tests/reference.json").toString(),
  );
  const engine = await start();
  steps.forEach((step, i) => {
    let s;
    if (step.ticks) for (let n = 0; n < step.ticks; n++) s = engine.tick();
    else s = engine.control(step);
    assert.deepEqual(s, snapshots[i + 1], `snapshot ${i + 1}`);
  });
});

test("invalid commands are rejected without breaking the engine", async () => {
  const engine = await start();
  for (const bad of [{ speed: 3 }, { machine: "x", fault: true }, {}])
    assert.throws(() => engine.control(bad));
  assert.equal(engine.tick().time_s, 1);
});

test("scenarios replay and record in the browser build", async () => {
  const engine = await start();
  const file = read("../../examples/scenarios/boiler-fault.json").toString();
  let s = engine.openScenario(file);
  while (!s.scenario.finished) s = engine.tick();
  assert.deepEqual([s.scenario.passed, s.scenario.failed], [7, 0]);
  const saved = engine.saveScenario();
  let again = engine.openScenario(saved);
  while (!again.scenario.finished) again = engine.tick();
  assert.equal(again.scenario.failed, 0);
  assert.deepEqual(again.machines, s.machines);
  assert.throws(() => engine.openScenario("{"), /not valid JSON/);
  assert.equal(engine.control({ reset: true }).scenario, undefined);
});

test("every name, reading and alarm has a Bangla translation", async () => {
  const engine = await start(),
    bangla = locale(true),
    alarms = new Set();
  const collect = (s) =>
    s.machines.forEach((m) => m.alarm && alarms.add(m.alarm));
  const first = engine.tick();
  for (const m of first.machines) {
    assert.notEqual(bangla(m.id), m.id);
    for (const x of m.metrics) assert.notEqual(bangla(x.label), x.label);
  }
  engine.control({ speed: 20 });
  for (const { id } of first.machines)
    for (const cause of ["fault", "running"]) {
      collect(engine.control({ machine: id, [cause]: cause === "fault" }));
      for (let n = 0; n < 15; n++) collect(engine.tick());
      engine.control({ machine: id, [cause]: cause !== "fault" });
      for (let n = 0; n < 15; n++) collect(engine.tick());
    }
  collect(engine.control({ outage: true }));
  // Every alarm text in src/engine.rs.
  assert.equal(alarms.size, 12);
  for (const alarm of alarms) assert.notEqual(bangla(alarm), alarm);
});
