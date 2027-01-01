import { useId, useState } from "react";
import type { Snapshot, Metric } from "./demo";
import { clock, fmt, locale } from "./locale";
export function Trend({
  data,
  id,
  metric,
  detail = false,
  bn,
}: {
  data: Snapshot[];
  id: string;
  metric: Metric;
  detail?: boolean;
  bn: boolean;
}) {
  const uid = useId(),
    t = locale(bn),
    [cursor, point] = useState<number>();
  const samples = (detail ? data : data.slice(-90))
    .map((s) => ({
      time: s.time_s,
      value: s.machines
        .find((m) => m.id === id)
        ?.metrics.find((x) => x.key === metric.key)?.value,
    }))
    .filter((p): p is { time: number; value: number } =>
      Number.isFinite(p.value),
    );
  if (samples.length < 2)
    return (
      <span className="waiting">
        {detail ? t("Waiting for samples", "রিডিংয়ের অপেক্ষায়") : "···"}
      </span>
    );
  const values = samples.map((p) => p.value),
    lo = Math.min(...values),
    hi = Math.max(...values),
    start = samples[0].time,
    end = samples.at(-1)!.time;
  const x = (time: number) => (100 * (time - start)) / (end - start || 1),
    y = (v: number) => (hi === lo ? 50 : 90 - (80 * (v - lo)) / (hi - lo));
  const line = samples
    .map((p) => `${x(p.time).toFixed(2)},${y(p.value).toFixed(2)}`)
    .join(" ");
  const current =
    cursor === undefined
      ? samples.at(-1)!
      : samples.reduce((a, b) =>
          Math.abs(x(a.time) - cursor) < Math.abs(x(b.time) - cursor) ? a : b,
        );
  const chart = (
    <div
      className="plot"
      onPointerMove={
        detail
          ? (e) => {
              const r = e.currentTarget.getBoundingClientRect();
              point((100 * (e.clientX - r.left)) / r.width);
            }
          : undefined
      }
      onPointerLeave={() => point(undefined)}
    >
      <svg aria-hidden="true" viewBox="0 0 100 100" preserveAspectRatio="none">
        <defs>
          <linearGradient id={uid} x2="0" y2="1">
            <stop stopColor="currentColor" stopOpacity=".18" />
            <stop offset="1" stopColor="currentColor" stopOpacity="0" />
          </linearGradient>
        </defs>
        <polygon points={`0,100 ${line} 100,100`} fill={`url(#${uid})`} />
        <polyline
          points={line}
          stroke="currentColor"
          strokeLinejoin="round"
          strokeWidth={detail ? 2 : 1.6}
          fill="none"
          vectorEffect="non-scaling-stroke"
        />
      </svg>
      <i style={{ left: x(current.time) + "%", top: y(current.value) + "%" }} />
    </div>
  );
  if (!detail) return chart;
  return (
    <section className="trend">
      <div className="row">
        <strong>
          {fmt(current.value)} <small>{metric.unit}</small>
        </strong>
        <code>{clock(current.time)}</code>
      </div>
      <div className="axes">
        <div>
          <code>{fmt(hi)}</code>
          {hi !== lo && <code>{fmt(lo)}</code>}
        </div>
        {chart}
      </div>
      <div className="row">
        <code>{clock(start)}</code>
        <code>{clock(end)}</code>
      </div>
      <dl>
        {[
          [t("Minimum", "সর্বনিম্ন"), lo],
          [t("Average", "গড়"), values.reduce((a, b) => a + b) / values.length],
          [t("Maximum", "সর্বোচ্চ"), hi],
          [t("Samples", "রিডিং"), samples.length],
        ].map(([key, val]) => (
          <div key={key}>
            <dt>{key}</dt>
            <dd>{fmt(Number(val))}</dd>
          </div>
        ))}
      </dl>
    </section>
  );
}
