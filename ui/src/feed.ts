import { useState, useEffect, useRef } from "react";
import { loadEngine, type Snapshot, type Command } from "./demo";
// Set by `npm run build:demo`. The normal build always talks to the local server.
export const demo = import.meta.env.MODE === "demo";
async function request(path: string, body?: string) {
  const response = await fetch("/api/" + path, {
    cache: "no-store",
    signal: AbortSignal.timeout(5000),
    ...(body === undefined
      ? {}
      : {
          method: "POST",
          headers: { "Content-Type": "application/json" },
          body,
        }),
  });
  const text = await response.text();
  let data;
  try {
    data = JSON.parse(text);
  } catch {
    throw new Error("HTTP " + response.status);
  }
  if (data?.error) throw new Error(data.error);
  if (!response.ok) throw new Error("HTTP " + response.status);
  return { data, text };
}
function append(data: Snapshot[], s: Snapshot) {
  const last = data.at(-1);
  if (last === s) return data;
  if (last && s.time_s < last.time_s) return [s];
  return [...data.slice(-1799, last?.time_s === s.time_s ? -1 : undefined), s];
}
export function useFeed() {
  const [data, set] = useState<Snapshot[]>([]),
    [online, status] = useState<boolean | null>(null),
    [busy, lock] = useState(false),
    [error, warn] = useState("");
  const revision = useRef(0),
    engine = useRef<Awaited<ReturnType<typeof loadEngine>>>(undefined);
  useEffect(() => {
    if (demo) {
      let timer: ReturnType<typeof setInterval> | undefined,
        gone = false;
      void (async () => {
        try {
          const file = await fetch(
            "./engine.wasm?v=" + import.meta.env.VITE_ENGINE,
          );
          if (!file.ok) throw new Error("HTTP " + file.status);
          const sim = await loadEngine(await file.arrayBuffer());
          if (gone) return;
          engine.current = sim;
          // Start with three minutes of history so the charts are not empty.
          set(Array.from({ length: 180 }, () => sim.tick()));
          status(true);
          timer = setInterval(() => {
            const s = sim.tick();
            set((d) => append(d, s));
          }, 1000);
        } catch {
          if (!gone) status(false);
        }
      })();
      return () => {
        gone = true;
        clearInterval(timer);
      };
    }
    let closed = false,
      ws: WebSocket | undefined,
      last = 0,
      loading = false,
      historyReady = false;
    function receive(s: Snapshot) {
      if (closed || !Array.isArray(s?.machines) || !Number.isFinite(s.time_s))
        return;
      revision.current++;
      last = Date.now();
      status(true);
      set((d) => append(d, s));
    }
    function connect() {
      if (closed) return;
      ws = new WebSocket(
        (location.protocol === "https:" ? "wss://" : "ws://") +
          location.host +
          "/ws",
      );
      ws.onmessage = (e) => {
        try {
          receive(JSON.parse(e.data));
        } catch {
          ws?.close();
        }
      };
      ws.onclose = () => {
        if (!closed) setTimeout(connect, 3000);
      };
    }
    async function refresh() {
      if (closed || loading) return;
      loading = true;
      const version = revision.current;
      if (!historyReady)
        void request("history")
          .then(({ data: rows }: { data: Snapshot[] }) => {
            if (closed || !Array.isArray(rows)) return;
            historyReady = true;
            set((d) =>
              [
                ...rows.filter(
                  (r) =>
                    Array.isArray(r.machines) &&
                    r.time_s < (d[0]?.time_s ?? Infinity),
                ),
                ...d,
              ].slice(-1800),
            );
          })
          .catch(() => {});
      try {
        const { data: s } = await request("state");
        if (revision.current === version) {
          if (!Array.isArray(s?.machines)) throw Error();
          receive(s);
        }
      } catch {
        if (!closed && revision.current === version) status(false);
      } finally {
        loading = false;
      }
    }
    void refresh();
    connect();
    const timer = setInterval(() => {
      if (Date.now() - last > 2300) void refresh();
    }, 1500);
    return () => {
      closed = true;
      clearInterval(timer);
      ws?.close();
    };
  }, []);
  async function post(
    path: string,
    body: string,
    restarts: boolean,
    local: () => Snapshot,
  ) {
    if (!online || busy) return;
    warn("");
    if (demo) {
      try {
        const s = local();
        set((d) => (restarts ? [s] : append(d, s)));
      } catch (e) {
        warn(e instanceof Error ? e.message : "Control failed");
      }
      return;
    }
    lock(true);
    const version = ++revision.current;
    try {
      const { data: s } = await request(path, body);
      if (!Array.isArray(s?.machines)) throw Error();
      const superseded = revision.current !== version;
      revision.current++;
      set((d) =>
        superseded && d.at(-1)!.time_s > s.time_s && !restarts
          ? d
          : append(d, s),
      );
    } catch (e) {
      warn(e instanceof Error && e.message ? e.message : "Control failed");
    } finally {
      lock(false);
    }
  }
  const send = (cmd: Command) =>
    post("control", JSON.stringify(cmd), "reset" in cmd, () =>
      engine.current!.control(cmd),
    );
  const openScenario = (file: string) =>
    post("scenario", file, true, () => engine.current!.openScenario(file));
  /** Everything done since the last reset, as file text. */
  async function saveScenario() {
    warn("");
    try {
      return demo
        ? engine.current!.saveScenario()
        : (await request("scenario")).text;
    } catch (e) {
      warn(e instanceof Error && e.message ? e.message : "Control failed");
    }
  }
  return {
    data,
    online,
    disabled: !online || busy,
    error,
    send,
    openScenario,
    saveScenario,
  };
}
