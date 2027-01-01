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
const plant: [
  string,
  string,
  string,
  [string, string, number, number, number][],
][] = [
  [
    "etp",
    "Effluent Treatment",
    "Low dissolved oxygen",
    [
      ["Dissolved Oxygen", "mg/L", 2.7, 2, 5],
      ["Outlet pH", "pH", 7.3, 6, 9],
      ["Flow", "m³/h", 42, 20, 65],
    ],
  ],
  [
    "dye",
    "Dyeing Machine",
    "High bath temperature",
    [
      ["Bath Temperature", "°C", 86, 40, 98],
      ["Pressure", "bar", 2.2, 1, 4],
      ["Drum Speed", "rpm", 34, 20, 45],
    ],
  ],
  [
    "boiler",
    "Steam Boiler",
    "High steam pressure",
    [
      ["Steam Pressure", "bar", 8.2, 6, 10],
      ["Temperature", "°C", 175, 140, 200],
      ["Water Level", "%", 66, 30, 85],
    ],
  ],
  [
    "compressor",
    "Air Compressor",
    "Low air pressure",
    [
      ["Air Pressure", "bar", 6.6, 5, 8],
      ["Oil Temperature", "°C", 72, 40, 95],
      ["Load", "%", 74, 10, 100],
    ],
  ],
  [
    "softener",
    "Water Softener",
    "Hardness breakthrough",
    [
      ["Hardness", "mg/L", 4, 0, 10],
      ["Flow", "m³/h", 22, 8, 35],
      ["Brine Level", "%", 53, 15, 100],
    ],
  ],
  [
    "power",
    "Power Meter",
    "Low voltage",
    [
      ["Voltage", "V", 405, 380, 440],
      ["Active Power", "kW", 316, 0, 480],
      ["Frequency", "Hz", 50, 49.5, 50.5],
    ],
  ],
];
export function simulate(prev?: Snapshot, cmd?: Command): Snapshot {
  if (prev?.paused && !cmd) return prev;
  if (cmd && "reset" in cmd) return simulate();
  const time_s = prev ? prev.time_s + (cmd ? 0 : prev.speed) : 0;
  const outage = cmd && "outage" in cmd ? cmd.outage : (prev?.outage ?? false);
  const machines = plant.map(([id, name, message, signals], i) => {
    const old = prev?.machines[i],
      change = cmd && "machine" in cmd && cmd.machine === id ? cmd : null;
    const running =
      change && "running" in change ? change.running : (old?.running ?? true);
    const fault =
      change && "fault" in change ? change.fault : (old?.fault ?? false);
    const metrics = signals.map(([label, unit, base, min, max], j) => {
      const t = time_s + i * 74 + j * 39,
        span = max - min;
      const variation =
        Math.sin(t / (9 + i + j)) +
        0.55 * Math.cos(t / 3.2) +
        0.22 * Math.sin(t * 1.9) +
        0.8 * Math.sin(t / 27);
      const low = i === 0 || i === 3 || i === 5;
      const value =
        outage || !running
          ? 0
          : fault && !j
            ? low
              ? min - span * 0.12
              : max + span * 0.12
            : base + variation * span * 0.046;
      return { key: label, label, unit, value, min, max };
    });
    return { id, name, running, fault, alarm: fault ? message : "", metrics };
  });
  return {
    machines,
    time_s,
    outage,
    speed: cmd && "speed" in cmd ? cmd.speed : (prev?.speed ?? 1),
    paused: cmd && "paused" in cmd ? cmd.paused : (prev?.paused ?? false),
  };
}
