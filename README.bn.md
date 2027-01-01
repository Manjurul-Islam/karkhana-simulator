# কারখানা সিমুলেটর

[English](README.md) · [এপিআই](docs/api.md) · [ল্যাব](docs/labs/README.bn.md) · [সিনারিও](docs/scenarios.bn.md) · [প্রোটোকল](docs/protocols.md)

বাস্তব যন্ত্রপাতি ছাড়াই একটি ভার্চুয়াল টেক্সটাইল কারখানার তথ্য নিয়ে কাজ করুন। এখানে বয়লার, ডাইং মেশিন, কম্প্রেসর, ওয়াটার সফটেনার, বিদ্যুৎ ব্যবস্থা ও বর্জ্য পানি শোধনাগার আছে। সব তথ্য কৃত্রিম। বাস্তব কারখানা চালানো বা নিরাপত্তার সিদ্ধান্ত নেওয়ার কাজে এটি ব্যবহার করবেন না।

[ব্রাউজারে ডেমো দেখুন](https://manjurul-islam.github.io/karkhana-simulator/)। কিছু ইনস্টল করতে হবে না।

![বয়লারের ত্রুটি, বিদ্যুৎ বিভ্রাট ও বাংলা ড্যাশবোর্ড](docs/demo.gif)

## চালু করুন

অ্যাকাউন্ট, ক্লাউড সার্ভিস বা ডেটাবেস কিছুই লাগবে না। ড্যাশবোর্ড প্রোগ্রামের ভেতরেই আছে।

### ডাউনলোড

| কম্পিউটার | ফাইল |
| --- | --- |
| Windows | [karkhana-Windows-X64.tar.gz](https://github.com/Manjurul-Islam/karkhana-simulator/releases/latest/download/karkhana-Windows-X64.tar.gz) |
| Apple silicon ম্যাক (M1 বা নতুন) | [karkhana-macOS-ARM64.tar.gz](https://github.com/Manjurul-Islam/karkhana-simulator/releases/latest/download/karkhana-macOS-ARM64.tar.gz) |
| Intel ম্যাক | [karkhana-macOS-X64.tar.gz](https://github.com/Manjurul-Islam/karkhana-simulator/releases/latest/download/karkhana-macOS-X64.tar.gz) |
| সাধারণ পিসিতে Linux | [karkhana-Linux-X64.tar.gz](https://github.com/Manjurul-Islam/karkhana-simulator/releases/latest/download/karkhana-Linux-X64.tar.gz) |
| 64-বিট ARM-এ Linux, যেমন Raspberry Pi OS (64-bit) | [karkhana-Linux-ARM64.tar.gz](https://github.com/Manjurul-Islam/karkhana-simulator/releases/latest/download/karkhana-Linux-ARM64.tar.gz) |

ফাইলটি এক্সট্র্যাক্ট করে সেই ফোল্ডারে টার্মিনাল খুলুন, তারপর `./karkhana-simulator` চালান (Windows-এ `.\karkhana-simulator.exe`)। এরপর ব্রাউজারে **http://127.0.0.1:8986** খুলে ভাষা বেছে নিন। বন্ধ করতে টার্মিনালে Ctrl+C চাপুন।

প্রোগ্রামগুলোতে ডিজিটাল স্বাক্ষর নেই, তাই প্রথমবার আপনার কম্পিউটার আটকে দিতে পারে। ম্যাকে ওই ফোল্ডারে একবার `xattr -d com.apple.quarantine karkhana-simulator` চালান। Windows-এ **More info** চেপে **Run anyway** চাপুন। ডাউনলোডটি আগে যাচাই করতে চাইলে [রিলিজ পেজের](https://github.com/Manjurul-Islam/karkhana-simulator/releases/latest) `SHA256SUMS`-এর সঙ্গে মিলিয়ে নিন।

### Docker

```sh
docker run --rm -p 127.0.0.1:8986:8986 ghcr.io/manjurul-islam/karkhana-simulator
```

এভাবে ড্যাশবোর্ড, REST API আর WebSocket পাওয়া যায়। কনটেইনারের বাইরে থেকে ভার্চুয়াল পিএলসিতে সংযোগ করা যায় না। সেটি লাগলে ওপরের প্রোগ্রামটি ডাউনলোড করুন।

### সোর্স কোড থেকে

Git, Rust ও Node.js 24 ইনস্টল করে টার্মিনালে লিখুন:

```sh
git clone https://github.com/Manjurul-Islam/karkhana-simulator.git
cd karkhana-simulator
npm ci --prefix ui
npm run build --prefix ui
cargo run --locked --release
```

## প্রথম অনুশীলন

১. বয়লারের স্বাভাবিক রিডিং লিখে রাখুন।

২. বয়লারে ত্রুটি চালু করে দেখুন কোন অ্যালার্ম আসে। ত্রুটি সরিয়ে রিডিং আবার দেখুন।

৩. এবার বিদ্যুৎ বন্ধ করে দেখুন কোন কোন যন্ত্রের অবস্থা বদলায়। আগের পরীক্ষার সঙ্গে পার্থক্য কী?

৪. বিদ্যুৎ ফিরিয়ে দিন। নতুন করে শুরু করতে রিসেট করুন। রিসেট করলে আগের ইতিহাস মুছে যাবে।

প্রশ্ন ও উত্তরসহ আরও অনুশীলন আছে তিনটি [ল্যাবে](docs/labs/README.bn.md)। প্রথমটির জন্য শুধু ব্রাউজার লাগে।

টানা দশটি নমুনা সংরক্ষণ করতে অন্য টার্মিনালে `python3 examples/record.py > readings.csv` চালান। কোনো সমস্যা হলে কোন ধাপে কী ঘটেছে তা বাংলাতেও GitHub Issues এ জানাতে পারেন।

## রেকর্ড করুন, আবার চালান

ড্যাশবোর্ডে **ফাইল সেভ করুন** চাপলে শেষ রিসেটের পর যা করেছেন তা একটি [সিনারিও ফাইলে](docs/scenarios.bn.md) সেভ হয়। ফাইলটি খুললে একই রিডিং আবার দেখা যায়। ড্যাশবোর্ড ছাড়াই পরীক্ষা হিসেবে চালাতে পারেন:

```sh
./karkhana-simulator run examples/scenarios/boiler-fault.json
```
