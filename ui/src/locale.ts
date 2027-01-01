const names: Record<string, string> = {
  etp: "বর্জ্য পানি শোধনাগার",
  dye: "ডাইং মেশিন",
  boiler: "স্টিম বয়লার",
  compressor: "এয়ার কম্প্রেসর",
  softener: "ওয়াটার সফটেনার",
  power: "বিদ্যুৎ বিতরণ",
};
const terms: Record<string, string> = {
  "outlet ph": "নির্গত পানির pH",
  "dissolved oxygen": "দ্রবীভূত অক্সিজেন",
  "inlet flow": "আগত পানির প্রবাহ",
  "outlet cod": "নির্গত পানির COD",
  turbidity: "ঘোলাভাব",
  "bath temperature": "বাথের তাপমাত্রা",
  "vessel pressure": "ভেসেলের চাপ",
  "pump speed": "পাম্পের গতি",
  circulation: "সঞ্চালন প্রবাহ",
  "batch progress": "ব্যাচের অগ্রগতি",
  "steam pressure": "বাষ্পের চাপ",
  "drum temperature": "ড্রামের তাপমাত্রা",
  "steam generation": "বাষ্প উৎপাদন",
  "gas consumption": "গ্যাস খরচ",
  "drum level": "ড্রামে পানির স্তর",
  "receiver pressure": "রিসিভারের চাপ",
  "oil temperature": "তেলের তাপমাত্রা",
  "air delivery": "বাতাস সরবরাহ",
  "motor power": "মোটরের ক্ষমতা",
  vibration: "কম্পন",
  "product flow": "শোধিত পানির প্রবাহ",
  "outlet hardness": "নির্গত পানির কঠোরতা",
  "inlet pressure": "প্রবেশমুখের চাপ",
  "outlet pressure": "নির্গমন চাপ",
  "brine level": "লবণ পানির স্তর",
  "active power": "সক্রিয় ক্ষমতা",
  "line voltage": "লাইনের ভোল্টেজ",
  "line current": "লাইনের কারেন্ট",
  frequency: "ফ্রিকোয়েন্সি",
  "power factor": "পাওয়ার ফ্যাক্টর",
  "site outage": "পুরো কারখানায় বিদ্যুৎ নেই",
  "aerator drive tripped": "এয়ারেটরের ড্রাইভ ট্রিপ করেছে",
  "circulation pump tripped": "সঞ্চালন পাম্প ট্রিপ করেছে",
  "burner lockout": "বার্নার লকআউট হয়েছে",
  "motor overload": "মোটর ওভারলোড হয়েছে",
  "inlet valve jammed": "প্রবেশমুখের ভালভ আটকে গেছে",
  "main breaker tripped": "মেইন ব্রেকার ট্রিপ করেছে",
  "no supply power": "বিদ্যুৎ সরবরাহ নেই",
  "low dissolved oxygen": "দ্রবীভূত অক্সিজেন কম",
  "low instrument air": "ইনস্ট্রুমেন্ট এয়ারের চাপ কম",
  "low steam pressure": "বাষ্পের চাপ কম",
  "makeup water unavailable": "বয়লারে পানি সরবরাহ নেই",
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
