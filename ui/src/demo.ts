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
};
/** Run the Rust engine (src/browser.rs) from its WebAssembly build. */
export async function loadEngine(bytes: BufferSource) {
  const { instance } = await WebAssembly.instantiate(bytes);
  const engine = instance.exports as Exports;
  // Calls can grow the memory, so take a new view of the buffer after each one.
  const read = (at: number) =>
    JSON.parse(
      new TextDecoder().decode(
        new Uint8Array(engine.memory.buffer, at, engine.output_len()),
      ),
    );
  return {
    tick: (): Snapshot => read(engine.tick()),
    control(command: Command): Snapshot {
      const text = new TextEncoder().encode(JSON.stringify(command));
      const at = engine.input(text.length);
      new Uint8Array(engine.memory.buffer, at, text.length).set(text);
      const reply = read(engine.control());
      if (reply.error) throw new Error(reply.error);
      return reply;
    },
  };
}
