import { useEffect, useRef, useState } from "react";
import { createRoot } from "react-dom/client";
import { HugeiconsIcon } from "@hugeicons/react";
import {
  Factory01Icon,
  WaterEnergyIcon,
  PaintBucketIcon,
  FireIcon,
  WindIcon,
  DropletIcon,
  FlashIcon,
  PauseIcon,
  PlayIcon,
  RefreshIcon,
  StopIcon,
  LanguageSquareIcon,
  Clock01Icon,
  Alert02Icon,
  Activity01Icon,
  ChartLineIcon,
  Cancel01Icon,
  Download01Icon,
  FolderOpenIcon,
} from "@hugeicons/core-free-icons";
import type { Machine } from "./demo";
import { demo, useFeed } from "./feed";
import { locale, clock, fmt } from "./locale";
import { Trend } from "./chart";
import "./style.css";
const symbols: Record<string, typeof FireIcon> = {
  etp: WaterEnergyIcon,
  dye: PaintBucketIcon,
  boiler: FireIcon,
  compressor: WindIcon,
  softener: DropletIcon,
  power: FlashIcon,
};
const icon = (value: typeof FireIcon, size = 16) => (
  <HugeiconsIcon
    icon={value}
    size={size}
    strokeWidth={1.8}
    aria-hidden="true"
  />
);
const alarm = (m: Machine) => !!m.alarm || m.fault;
function App() {
  const [bn, switchLang] = useState(
      () => localStorage.getItem("ks.lang") === "bn",
    ),
    t = locale(bn);
  const { data, online, disabled, error, send, openScenario, saveScenario } =
      useFeed(),
    s = data.at(-1),
    machines = s?.machines ?? [];
  const [selection, select] = useState<string[]>([]),
    [filter, setFilter] = useState("all"),
    [range, setRange] = useState(0);
  const dialog = useRef<HTMLDialogElement>(null),
    picker = useRef<HTMLInputElement>(null);
  const chosen = machines.find((m) => m.id === selection[0]),
    metric =
      chosen?.metrics.find((x) => x.key === selection[1]) ?? chosen?.metrics[0];
  useEffect(() => {
    document.documentElement.lang = bn ? "bn" : "en";
    localStorage.setItem("ks.lang", bn ? "bn" : "en");
  }, [bn]);
  function open(m: Machine, key = m.metrics[0]?.key) {
    select([m.id, key]);
    setRange(0);
    dialog.current?.showModal();
  }
  async function save() {
    const file = await saveScenario();
    if (!file) return;
    const link = document.createElement("a");
    link.href = URL.createObjectURL(
      new Blob([file], { type: "application/json" }),
    );
    link.download = "karkhana-scenario.json";
    link.click();
    setTimeout(() => URL.revokeObjectURL(link.href), 1000);
  }
  const play = s?.scenario;
  const count = (n: number) => n.toLocaleString(bn ? "bn-BD" : "en");
  const name = (m: Machine) => (bn ? t(m.id) : m.name);
  const running = (m: Machine) => m.running && !s?.outage;
  const visible = machines.filter(
    (m) =>
      filter === "all" ||
      (filter === "alarm"
        ? alarm(m)
        : filter === "run"
          ? running(m)
          : !running(m)),
  );
  const controls = (m: Machine) => (
    <div className="controls">
      <button
        disabled={disabled || s?.outage}
        onClick={() => send({ machine: m.id, running: !m.running })}
      >
        {icon(m.running ? StopIcon : PlayIcon)}
        {m.running ? t("Stop", "বন্ধ করুন") : t("Start", "চালু করুন")}
      </button>
      <button
        disabled={disabled}
        onClick={() => send({ machine: m.id, fault: !m.fault })}
      >
        {icon(Alert02Icon)}
        {m.fault
          ? t("Clear Fault", "ত্রুটি সরান")
          : t("Inject Fault", "ত্রুটি দিন")}
      </button>
    </div>
  );
  const badge = (m: Machine) => (
    <span className={"pill " + (alarm(m) ? "red" : running(m) ? "green" : "")}>
      {alarm(m)
        ? m.fault
          ? t("Fault", "ত্রুটি")
          : t("Alarm", "অ্যালার্ম")
        : running(m)
          ? t("Running", "চলছে")
          : t("Stopped", "বন্ধ")}
    </span>
  );
  const message = error && <p role="alert">{t(error)}</p>;
  return (
    <>
      <header>
        <div className="wrap row">
          <div className="brand">
            <b>{icon(Factory01Icon, 22)}</b>
            <span>
              Karkhana <em>Simulator</em>
            </span>
          </div>
          <div className="connection">
            <span
              className={
                "pill " +
                (demo
                  ? "blue"
                  : online
                    ? "green"
                    : online === false
                      ? "red"
                      : "")
              }
            >
              {demo
                ? t("Demo", "ডেমো")
                : online
                  ? t("Connected", "সংযুক্ত")
                  : online === false
                    ? t("Offline", "অফলাইন")
                    : t("Connecting", "সংযোগ হচ্ছে")}
            </span>
            <button onClick={() => switchLang(!bn)}>
              {icon(LanguageSquareIcon)}
              {bn ? "English" : "বাংলা"}
            </button>
          </div>
        </div>
      </header>
      <main className="wrap">
        <div className="row title">
          <h1>{t("Plant Overview", "কারখানার অবস্থা")}</h1>
          {s && (
            <div className="toolbar">
              <button
                className={s.paused ? "primary" : "ink"}
                disabled={disabled}
                onClick={() => send({ paused: !s.paused })}
              >
                {icon(s.paused ? PlayIcon : PauseIcon)}
                {s.paused ? t("Resume", "চালান") : t("Pause", "বিরতি")}
              </button>
              <div
                className="speeds"
                role="group"
                aria-label={t("Simulation Speed", "সিমুলেশনের গতি")}
              >
                {[1, 5, 20].map((speed) => (
                  <button
                    key={speed}
                    disabled={disabled}
                    aria-pressed={speed === s.speed}
                    onClick={() => send({ speed })}
                  >
                    {speed}×
                  </button>
                ))}
              </div>
              <button
                disabled={disabled}
                onClick={() =>
                  confirm(
                    t(
                      "Reset the simulation and clear its history?",
                      "সিমুলেশন রিসেট করে ইতিহাস মুছবেন?",
                    ),
                  ) && send({ reset: true })
                }
              >
                {icon(RefreshIcon)}
                {t("Reset", "রিসেট")}
              </button>
            </div>
          )}
        </div>
        {online === false && (
          <p role="alert">
            {demo
              ? t(
                  "The demo could not load. Refresh the page to try again.",
                  "ডেমো লোড হয়নি। পেজটি রিফ্রেশ করে আবার চেষ্টা করুন।",
                )
              : t(
                  "Server unavailable. Retrying automatically.",
                  "সার্ভারে সংযোগ নেই। আবার চেষ্টা করা হচ্ছে।",
                )}{" "}
            {demo ? null : s ? (
              t("Showing the last readings.", "শেষ রিডিং দেখানো হচ্ছে।")
            ) : (
              <a href="https://manjurul-islam.github.io/karkhana-simulator/">
                {t("Open Demo", "ডেমো খুলুন")}
              </a>
            )}
          </p>
        )}
        {message}
        {!s && online !== false && (
          <div role="status">{t("Loading plant data…", "তথ্য লোড হচ্ছে…")}</div>
        )}
        {s && (
          <>
            <section className="summary">
              <div>
                <small>
                  {icon(Clock01Icon)}
                  {t("Simulation Time", "সিমুলেশনের সময়")}
                </small>
                <strong>{clock(s.time_s)}</strong>
              </div>
              <div>
                <small>
                  {icon(Activity01Icon)}
                  {t("Machines Running", "চালু মেশিন")}
                </small>
                <strong>
                  {machines.filter(running).length}
                  <em> / {machines.length}</em>
                </strong>
              </div>
              <div>
                <small>
                  {icon(Alert02Icon)}
                  {t("Active Alarms", "সক্রিয় অ্যালার্ম")}
                </small>
                <strong className={machines.some(alarm) ? "danger" : ""}>
                  {machines.filter(alarm).length}
                </strong>
              </div>
              <div>
                <small>
                  {icon(FlashIcon)}
                  {t("Grid Power", "গ্রিড বিদ্যুৎ")}
                </small>
                <div className="power">
                  <span className={"pill " + (s.outage ? "red" : "green")}>
                    {s.outage ? t("Outage", "বিচ্ছিন্ন") : t("Online", "সচল")}
                  </span>
                  <button
                    disabled={disabled}
                    className={s.outage ? "primary" : ""}
                    onClick={() => send({ outage: !s.outage })}
                  >
                    {s.outage
                      ? t("Restore Power", "বিদ্যুৎ দিন")
                      : t("Simulate Outage", "বিদ্যুৎ বন্ধ করুন")}
                  </button>
                </div>
              </div>
            </section>
            <section className="scenario" aria-label={t("Scenario", "সিনারিও")}>
              <div className="row">
                <div className="playing">
                  <h2>{t("Scenario", "সিনারিও")}</h2>
                  {play ? (
                    <>
                      <span
                        className={
                          "pill " +
                          (play.failed
                            ? "red"
                            : play.finished
                              ? "green"
                              : "blue")
                        }
                      >
                        {play.failed
                          ? t("Failed", "ব্যর্থ")
                          : play.finished
                            ? t("Passed", "সফল")
                            : t("Playing", "চলছে")}
                      </span>
                      <span>
                        {play.name}
                        <em>
                          {" · "}
                          {bn
                            ? `${count(play.checks)}টির মধ্যে ${count(play.passed)}টি যাচাই সফল`
                            : `${play.passed} of ${play.checks} checks passed`}
                        </em>
                      </span>
                    </>
                  ) : (
                    <em>
                      {t(
                        "Save everything since the last reset, then replay it any time.",
                        "শেষ রিসেটের পর যা করেছেন সেভ করুন, পরে আবার চালান।",
                      )}
                    </em>
                  )}
                </div>
                <div className="controls">
                  <button
                    disabled={disabled}
                    onClick={() => picker.current?.click()}
                  >
                    {icon(FolderOpenIcon)}
                    {t("Open File", "ফাইল খুলুন")}
                  </button>
                  <button disabled={disabled} onClick={() => void save()}>
                    {icon(Download01Icon)}
                    {t("Save File", "ফাইল সেভ করুন")}
                  </button>
                  <input
                    ref={picker}
                    hidden
                    type="file"
                    accept=".json,application/json"
                    onChange={async (e) => {
                      const input = e.target,
                        text = await input.files?.[0]?.text();
                      // Lets the same file be opened again after an edit.
                      input.value = "";
                      if (text !== undefined) void openScenario(text);
                    }}
                  />
                </div>
              </div>
              {!!play?.failed && (
                <ul>
                  {play.failures.map((text, i) => (
                    <li key={i}>{text}</li>
                  ))}
                  {play.failed > play.failures.length && <li>…</li>}
                </ul>
              )}
            </section>
            <div className="row section">
              <h2>{t("Machines", "মেশিন")}</h2>
              <select
                value={filter}
                aria-label={t("Filter Machines", "মেশিন বাছাই")}
                onChange={(e) => setFilter(e.target.value)}
              >
                <option value="all">{t("All States", "সব অবস্থা")}</option>
                <option value="run">{t("Running", "চলছে")}</option>
                <option value="stop">{t("Stopped", "বন্ধ")}</option>
                <option value="alarm">{t("Alarms", "অ্যালার্ম")}</option>
              </select>
            </div>
            {!visible.length && (
              <p>{t("No matching machines.", "কোনো মেশিন পাওয়া যায়নি।")}</p>
            )}
            <div className="grid">
              {visible.map((m) => (
                <article key={m.id} aria-label={name(m)}>
                  <div className="row head">
                    <h3>
                      <b>{icon(symbols[m.id] ?? Factory01Icon, 21)}</b>
                      {name(m)}
                    </h3>
                    {badge(m)}
                  </div>
                  {m.alarm && <p role="alert">{t(m.alarm)}</p>}
                  <div className="metrics">
                    {m.metrics.map((x) => (
                      <button
                        key={x.key}
                        className={
                          "reading " +
                          (!running(m)
                            ? "idle"
                            : x.value < x.min || x.value > x.max
                              ? "danger"
                              : "")
                        }
                        onClick={() => open(m, x.key)}
                      >
                        <span>{t(x.label)}</span>
                        <Trend data={data} id={m.id} metric={x} bn={bn} />
                        <span>
                          {fmt(x.value)} <small>{x.unit}</small>
                        </span>
                      </button>
                    ))}
                  </div>
                  <footer>
                    {controls(m)}
                    <button className="history" onClick={() => open(m)}>
                      {icon(ChartLineIcon)}
                      {t("History", "ইতিহাস")}
                    </button>
                  </footer>
                </article>
              ))}
            </div>
          </>
        )}
        <dialog
          ref={dialog}
          aria-label={t("Machine History", "মেশিনের ইতিহাস")}
          onClose={() => select([])}
          onClick={(e) => {
            if (e.target === dialog.current) dialog.current.close();
          }}
        >
          {chosen && s && (
            <div className="detail">
              <div className="row">
                <h2>{name(chosen)}</h2>
                {badge(chosen)}
                <button
                  aria-label={t("Close", "বন্ধ")}
                  onClick={() => dialog.current?.close()}
                >
                  {icon(Cancel01Icon, 19)}
                </button>
              </div>
              {online === false && (
                <p role="alert">
                  {t(
                    "Offline. Showing the last readings.",
                    "অফলাইন। শেষ রিডিং দেখানো হচ্ছে।",
                  )}
                </p>
              )}
              {message}
              {chosen.alarm && <p role="alert">{t(chosen.alarm)}</p>}
              {metric && (
                <>
                  <div className="row selectors">
                    <select
                      aria-label={t("Metric", "পরিমাপ")}
                      value={metric.key}
                      onChange={(e) => select([chosen.id, e.target.value])}
                    >
                      {chosen.metrics.map((x) => (
                        <option key={x.key} value={x.key}>
                          {t(x.label)}
                        </option>
                      ))}
                    </select>
                    <select
                      aria-label={t("Time Range", "সময়সীমা")}
                      value={range}
                      onChange={(e) => setRange(+e.target.value)}
                    >
                      <option value="0">{t("All History", "সব ইতিহাস")}</option>
                      {[1, 5, 15].map((n) => (
                        <option key={n} value={n * 60}>
                          {n} {t("min", "মিনিট")}
                        </option>
                      ))}
                    </select>
                  </div>
                  <small>
                    {t("Range", "সীমা")}: {metric.min} – {metric.max}{" "}
                    {metric.unit}
                  </small>
                  <Trend
                    key={metric.key}
                    data={
                      range
                        ? data.filter((r) => s.time_s - r.time_s <= range)
                        : data
                    }
                    id={chosen.id}
                    metric={metric}
                    bn={bn}
                    detail
                  />
                </>
              )}
              {controls(chosen)}
            </div>
          )}
        </dialog>
      </main>
    </>
  );
}
createRoot(document.getElementById("root")!).render(<App />);
