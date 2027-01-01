# ল্যাব ৩: অ্যালার্মের আগেই সতর্কতা

[English](3-warn-before-the-alarm.md) · [সব ল্যাব](README.bn.md)

বাষ্পের চাপ 4 bar-এর নিচে নামলে ডাইং মেশিনে অ্যালার্ম আসে, আর ব্যাচ গরম হওয়া বন্ধ হয়ে যায়। ততক্ষণে দেরি হয়ে গেছে। এই ল্যাবে এমন একটি প্রোগ্রাম লিখবেন, যা আগেই সতর্ক করে, একবারই সতর্ক করে, আর কারণটিও বলে।

**যা লাগবে:** নিজের কম্পিউটারে চালু করা অ্যাপ আর Python। আগে ল্যাব ১ করলে সুবিধা হবে, কারণ সেখানে পাওয়া নিয়মটিই এখানে কাজে লাগবে।

## ১. চাপ দেখতে থাকুন

নিচের কোডটি `watch.py` নামে সেভ করে `python3 watch.py` দিয়ে চালান। বন্ধ করতে Ctrl+C চাপুন।

```python
import json
import os
import time
import urllib.request

URL = os.getenv('KARKHANA_URL', 'http://127.0.0.1:8986')

while True:
    with urllib.request.urlopen(URL + '/api/state', timeout=3) as response:
        state = json.load(response)
    boiler = next(m for m in state['machines'] if m['id'] == 'boiler')
    pressure = next(x['value'] for x in boiler['metrics'] if x['key'] == 'pressure_bar')
    print(int(state['time_s']), 's', pressure, 'bar')
    time.sleep(1)
```

প্রতি সেকেন্ডে একটি করে লাইন আসবে, চাপ থাকবে 8 bar-এর কাছাকাছি।

## ২. সহজ একটি সতর্কতা যোগ করুন

`time.sleep(1)`-এর ঠিক আগে এই লাইনগুলো যোগ করে প্রোগ্রামটি চালান। তারপর স্টিম বয়লারের কার্ডে **ত্রুটি দিন** চাপুন। প্রায় ১৫ সেকেন্ড অপেক্ষা করুন।

```text
    if pressure < 6.0:
        print('WARNING')
```

**প্রশ্ন ১।** এই সতর্কতার সমস্যা কী?

<details>
<summary>উত্তর</summary>

চাপ যতক্ষণ কম থাকে, প্রতি সেকেন্ডে একই লেখা আসতে থাকে। এমন অ্যালার্ম মানুষ কিছুক্ষণ পর আর পড়ে না। ভালো সতর্কতা সমস্যা শুরু হলে একবার জানায়, আর সমস্যা শেষ হলে একবার জানায়।

</details>

## ৩. আরও ভালো করে ভাবুন

আগে সতর্ক করা হয়েছে কি না, প্রোগ্রামকে তা মনে রাখতে হবে। দুটি সীমাও লাগবে: চাপ 6 bar-এর নিচে নামলে সতর্ক করবে, 7 bar-এর ওপরে উঠলে জানাবে যে সমস্যা শেষ।

**প্রশ্ন ২।** সতর্ক করা আর শেষ জানানো, দুটোই 6 bar-এ করলে অসুবিধা কী?

<details>
<summary>উত্তর</summary>

রিডিং সব সময় একটু ওঠানামা করে। চাপ 6 bar-এর আশপাশে থাকলে বারবার সীমা পার হবে, আর প্রতিবার একটি করে সতর্কতা আসবে আর যাবে। দুই সীমার মাঝে ফাঁক থাকলে তা হয় না। প্রকৌশলীরা একে বলেন হিস্টেরেসিস।

</details>

**প্রশ্ন ৩।** http://127.0.0.1:8986/api/state খুলে বয়লারের তথ্য আর `outage` দেখুন। প্রোগ্রাম কীভাবে বুঝবে এটি বিদ্যুৎ বিভ্রাট, নাকি বয়লারের ত্রুটি?

<details>
<summary>উত্তর</summary>

আগে `outage` দেখুন। এটি `true` হলে কারণ বিদ্যুৎ বিভ্রাট। এটি `false` আর বয়লারের `fault` `true` হলে কারণ বয়লার, বিস্তারিত থাকে `alarm`-এ। কোনটি আগে দেখছেন তা গুরুত্বপূর্ণ, কারণ নষ্ট বয়লারেও বিদ্যুৎ চলে যেতে পারে।

</details>

সমাধান খোলার আগে নিজে লেখার চেষ্টা করুন।

<details>
<summary>একটি সমাধান</summary>

সোর্স কোডের `examples/labs` ফোল্ডারে এটি `lab3_early_warning.py` নামে আছে।

```python
"""Lab 3: warn about falling steam pressure before the plant's own alarm."""
import json
import os
import time
import urllib.request

URL = os.getenv('KARKHANA_URL', 'http://127.0.0.1:8986')
WARN_BELOW = 6.0
CLEAR_ABOVE = 7.0


def read_state():
    with urllib.request.urlopen(URL + '/api/state', timeout=3) as response:
        return json.load(response)


def find_cause(state, boiler):
    if state['outage']:
        return 'power cut'
    if boiler['fault']:
        return 'boiler fault, ' + boiler['alarm']
    if not boiler['running']:
        return 'boiler is stopped'
    return 'not clear yet'


def watch():
    warning = False
    last_time = -1
    while True:
        state = read_state()
        now = int(state['time_s'])
        if now < last_time:
            warning = False  # The simulation was restarted.
        last_time = now
        boiler = next(m for m in state['machines'] if m['id'] == 'boiler')
        pressure = next(x['value'] for x in boiler['metrics'] if x['key'] == 'pressure_bar')
        if not warning and pressure < WARN_BELOW:
            warning = True
            cause = find_cause(state, boiler)
            print(f'{now} s  WARNING  steam {pressure} bar, cause: {cause}', flush=True)
        elif warning and pressure > CLEAR_ABOVE:
            warning = False
            print(f'{now} s  CLEAR    steam {pressure} bar', flush=True)
        time.sleep(0.25)


try:
    print('Watching. Press Ctrl+C to stop.', flush=True)
    watch()
except KeyboardInterrupt:
    pass
```

</details>

## ৪. পরীক্ষা করুন

হাতে বোতাম চাপলে প্রতিবার সময় একটু আলাদা হয়। সিনারিও ফাইলে তা হয় না, তাই পরীক্ষার জন্য সেটিই ব্যবহার করুন।

1. আপনার প্রোগ্রামটি চালু করুন।
2. ড্যাশবোর্ডে **ফাইল খুলুন** চেপে অ্যাপের ফোল্ডার থেকে `examples/scenarios/boiler-fault.json` বেছে নিন।
3. **5×** চাপুন। প্রায় ৫০ সেকেন্ড লাগবে।
4. `power-cut.json` দিয়েও একই কাজ করুন। এটিতে প্রায় এক মিনিট লাগবে।

<details>
<summary>যে ফল আসার কথা</summary>

বয়লারে ত্রুটি:

```text
Watching. Press Ctrl+C to stop.
41 s  WARNING  steam 5.91 bar, cause: boiler fault, Burner lockout
152 s  CLEAR    steam 7.01 bar
```

বিদ্যুৎ বিভ্রাট:

```text
Watching. Press Ctrl+C to stop.
41 s  WARNING  steam 5.91 bar, cause: power cut
192 s  CLEAR    steam 7.01 bar
```

সময়গুলো 1× গতির। 5× গতিতে প্রোগ্রামটি প্রতি পঞ্চম সেকেন্ডের রিডিং পায়, তাই প্রতিটি লাইন সর্বোচ্চ ৫ সেকেন্ড পরে আসতে পারে, চাপও সামান্য আলাদা হতে পারে। তবে কারণ একই হতে হবে।

</details>

**প্রশ্ন ৪।** বয়লারের সিনারিওতে কারখানার নিজের অ্যালার্ম, বাষ্পের চাপ কম, আসে 55 সেকেন্ডে। আপনি কত সময় আগে জানতে পারলেন?

<details>
<summary>উত্তর</summary>

14 সেকেন্ড: 55 − 41। আসল কারখানায় বাষ্পের চাপ আরও ধীরে কমে, তাই কয়েক মিনিট আগেও জানা যেতে পারে।

</details>

**প্রশ্ন ৫।** আরও আগে জানার জন্য 7.95 bar-এর নিচে নামলেই সতর্ক করলে কী হবে?

<details>
<summary>উত্তর</summary>

কোনো সমস্যা না থাকলেও সতর্কতা আসবে, কারণ স্বাভাবিক অবস্থাতেই চাপ প্রায় 7.9 থেকে 8.1 bar-এর মধ্যে ওঠানামা করে। সীমা ঠিক করার সময় সব সময় দুই দিক ভাবতে হয়: আগে জানা, আর অকারণে সতর্ক না করা।

</details>

## চ্যালেঞ্জ

এয়ার কম্প্রেসরের জন্য আরেকটি সতর্কতা যোগ করুন। ডাইং মেশিনের অন্তত 4.5 bar বাতাসের চাপ লাগে। সীমা দুটি নিজে ঠিক করুন। তারপর এমন একটি সিনারিও লিখুন, যা প্রমাণ করে আপনার সতর্কতা আগে আসে। কীভাবে লিখতে হয় তা [সিনারিও গাইডে](../scenarios.bn.md) আছে।

এর একটিমাত্র সঠিক উত্তর নেই। অন্য কারও সমাধানের সঙ্গে মিলিয়ে দেখুন।

ল্যাব শেষ। কোথাও বুঝতে সমস্যা হলে [আমাদের জানান](https://github.com/Manjurul-Islam/karkhana-simulator/issues/new/choose)। এতে পরের জনের সুবিধা হবে।
