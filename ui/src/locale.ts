const names: Record<string, string> = {
  etp: "বর্জ্য পানি শোধনাগার",
  dye: "ডাইং মেশিন",
  boiler: "স্টিম বয়লার",
  compressor: "এয়ার কম্প্রেসর",
  softener: "ওয়াটার সফটনার",
  power: "পাওয়ার মিটার",
};
const terms: Record<string, string> = {
  "dissolved oxygen": "দ্রবীভূত অক্সিজেন",
  "outlet ph": "নির্গত পানির pH",
  flow: "প্রবাহ",
  "bath temperature": "বাথের তাপমাত্রা",
  pressure: "চাপ",
  "drum speed": "ড্রামের গতি",
  "steam pressure": "বাষ্পের চাপ",
  temperature: "তাপমাত্রা",
  "water level": "পানির স্তর",
  "air pressure": "বাতাসের চাপ",
  "oil temperature": "তেলের তাপমাত্রা",
  load: "লোড",
  hardness: "কঠোরতা",
  "brine level": "লবণ পানির স্তর",
  voltage: "ভোল্টেজ",
  "active power": "সক্রিয় ক্ষমতা",
  frequency: "ফ্রিকোয়েন্সি",
  "low dissolved oxygen": "দ্রবীভূত অক্সিজেন কম",
  "high bath temperature": "বাথের তাপমাত্রা বেশি",
  "high steam pressure": "বাষ্পের চাপ বেশি",
  "low air pressure": "বাতাসের চাপ কম",
  "hardness breakthrough": "পানির কঠোরতা বেশি",
  "low voltage": "ভোল্টেজ কম",
  "steam flow": "বাষ্পের প্রবাহ",
  power: "ক্ষমতা",
  energy: "বিদ্যুৎ খরচ",
  current: "কারেন্ট",
  "power factor": "পাওয়ার ফ্যাক্টর",
  cycle: "চক্র",
  level: "স্তর",
  "inlet pressure": "প্রবেশমুখের চাপ",
  "outlet pressure": "নির্গমন চাপ",
  "air flow": "বাতাসের প্রবাহ",
  conductivity: "পরিবাহিতা",
  turbidity: "ঘোলাভাব",
  "fuel rate": "জ্বালানির হার",
  "exhaust temperature": "নির্গমন তাপমাত্রা",
  "water flow": "পানির প্রবাহ",
  speed: "গতি",
  "grid outage": "বিদ্যুৎ নেই",
  "power outage": "বিদ্যুৎ নেই",
  "fault injected": "সিমুলেটেড ত্রুটি",
  "control failed": "নির্দেশ কার্যকর হয়নি",
};
export function locale(bn: boolean) {
  return (en: string, translation?: string) =>
    bn ? (translation ?? names[en] ?? terms[en?.toLowerCase()] ?? en) : en;
}
export const clock = (s: number) =>
  [Math.floor(s / 3600), Math.floor(s / 60) % 60, Math.floor(s) % 60]
    .map((v) => String(v).padStart(2, "0"))
    .join(":");
export const fmt = (x: number) =>
  Number.isFinite(x) ? String(+x.toFixed(2)) : "–";
