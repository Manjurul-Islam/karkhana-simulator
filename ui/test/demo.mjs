import test from "node:test";
import assert from "node:assert/strict";
import { simulate } from "../src/demo.ts";
test("simulation clock, fault, outage and reset", () => {
  const initial = simulate();
  assert.equal(initial.machines.length, 6);
  const fast = simulate(initial, { speed: 20 });
  assert.equal(simulate(fast).time_s, initial.time_s + 20);
  const frozen = simulate(fast, { paused: true });
  assert.deepEqual(simulate(frozen), frozen);
  const stopped = simulate(initial, { machine: "etp", running: false });
  const restored = simulate(simulate(stopped, { outage: true }), {
    outage: false,
  });
  assert.equal(restored.machines[0].running, false);
  assert.ok(
    simulate(restored, { machine: "boiler", fault: true }).machines[2].alarm,
  );
  assert.deepEqual(simulate(frozen, { reset: true }), initial);
});
