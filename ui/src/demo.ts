export type Metric = {
  key: string;
  label: string;
  value: number;
  unit: string;
  min: number;
  max: number;
};
export type Machine = {
  id: string;
  name: string;
  running: boolean;
  fault: boolean;
  alarm: string;
  metrics: Metric[];
};
export type Snapshot = {
  time_s: number;
  paused: boolean;
  speed: number;
  outage: boolean;
  machines: Machine[];
  /** Present while a scenario file is open. */
  scenario?: {
    name: string;
    checks: number;
    passed: number;
    failed: number;
    failures: string[];
    finished: boolean;
  };
};
export type Command =
  | { machine: string; running: boolean }
  | { machine: string; fault: boolean }
  | { outage: boolean }
  | { paused: boolean }
  | { speed: number }
  | { reset: true };

type Exports = {
  memory: WebAssembly.Memory;
  input(length: number): number;
  output_len(): number;
  tick(): number;
  control(): number;
  save_scenario(): number;
  open_scenario(): number;
};
/** Run the Rust engine (src/browser.rs) from its WebAssembly build. */
export async function loadEngine(bytes: BufferSource) {
  const { instance } = await WebAssembly.instantiate(bytes);
  const engine = instance.exports as Exports;
  // Calls can grow the memory, so take a new view of the buffer after each one.
  const text = (at: number) =>
    new TextDecoder().decode(
      new Uint8Array(engine.memory.buffer, at, engine.output_len()),
    );
  function write(value: string) {
    const bytes = new TextEncoder().encode(value);
    const at = engine.input(bytes.length);
    new Uint8Array(engine.memory.buffer, at, bytes.length).set(bytes);
  }
  function parse(reply: string) {
    const value = JSON.parse(reply);
    if (value.error) throw new Error(value.error);
    return value;
  }
  return {
    tick: (): Snapshot => parse(text(engine.tick())),
    control(command: Command): Snapshot {
      write(JSON.stringify(command));
      return parse(text(engine.control()));
    },
    openScenario(file: string): Snapshot {
      write(file);
      return parse(text(engine.open_scenario()));
    },
    /** The file text as written by the engine. */
    saveScenario(): string {
      const file = text(engine.save_scenario());
      parse(file);
      return file;
    },
  };
}
