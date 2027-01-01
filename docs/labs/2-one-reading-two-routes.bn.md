# ল্যাব ২: এক রিডিং, দুই পথ

[English](2-one-reading-two-routes.md) · [সব ল্যাব](README.bn.md)

ওয়েব পেজ নাম ধরে তথ্য চায়, যেমন "বয়লার, বাষ্পের চাপ"। কারখানার বেশির ভাগ কন্ট্রোলার নাম চেনে না। সেখানে সংখ্যাগুলো নম্বর দেওয়া সারি সারি ঘরে থাকে, আর Modbus নামের একটি প্রোটোকল সেই ঘরগুলো পড়ে। এই ল্যাবে একই বাষ্পের চাপ দুই পথে পড়ে দেখবেন, মান দুটি মেলে কি না।

**যা লাগবে:** নিজের কম্পিউটারে চালু করা অ্যাপ আর Python। ব্রাউজার ডেমো দিয়ে এই ল্যাব হবে না, কারণ তাতে এপিআই বা Modbus নেই।

## ১. ওয়েব থেকে পড়ুন

1. অ্যাপ চালু করে ব্রাউজারে http://127.0.0.1:8986/api/state খুলুন। এটিই ওয়েব এপিআই।
2. প্রথমে `"id":"boiler"` খুঁজুন, তারপর তার কাছে `"key":"pressure_bar"` খুঁজুন।

**প্রশ্ন ১।** এই সংখ্যাটি যে bar এককে চাপ, তা কী দেখে বুঝলেন?

<details>
<summary>উত্তর</summary>

তথ্যের মধ্যেই লেখা আছে। প্রতিটি রিডিংয়ের সঙ্গে `key`, `label`, `value` আর `unit` থাকে। তাই ম্যানুয়াল ছাড়াই মানুষ বা প্রোগ্রাম তা বুঝতে পারে।

</details>

## ২. Modbus-এর ঠিকানা বের করুন

Modbus শুধু সংখ্যা দেয়, তাই একটি মানচিত্র লাগে। প্রতিটি ঘরকে বলে **রেজিস্টার**, একটিতে 16 বিট থাকে। [ওয়ার্ড ম্যাপ](../protocols.md#shared-word-map) (ইংরেজিতে) থেকে জানা যায়:

- বয়লারের ব্লক শুরু 144 নম্বর রেজিস্টার থেকে।
- প্রতিটি ব্লকের প্রথম 4টি রেজিস্টারে থাকে মেশিন চলছে কি না, ত্রুটি আছে কি না, অ্যালার্ম আছে কি না আর মোট কয়টি রিডিং।
- এরপর প্রতিটি রিডিং 2টি রেজিস্টার নেয়। বয়লারের প্রথম রিডিং হলো `pressure_bar`।

**প্রশ্ন ২।** বাষ্পের চাপ কোন দুটি রেজিস্টারে আছে?

<details>
<summary>উত্তর</summary>

148 ও 149। ব্লক শুরু 144 থেকে, আর 144 + 4 = 148।

</details>

## ৩. দুই পথেই পড়ুন

নিচের কোডটি `lab2_read_both.py` নামে সেভ করুন। সোর্স কোডের `examples/labs` ফোল্ডারেও এটি আছে।

```python
"""Lab 2: read one value over the web API and over Modbus TCP, then compare."""
import json
import os
import socket
import struct
import urllib.request

URL = os.getenv('KARKHANA_URL', 'http://127.0.0.1:8986')
PLC_PORT = int(os.getenv('PLC_BASE', '15020'))

MACHINE, METRIC, ADDRESS = 'boiler', 'pressure_bar', 148


def api(path, command=None):
    body = None if command is None else json.dumps(command).encode()
    request = urllib.request.Request(URL + '/api/' + path, body,
                                     {'Content-Type': 'application/json'})
    with urllib.request.urlopen(request, timeout=3) as response:
        return json.load(response)


def read_web(state):
    machine = next(m for m in state['machines'] if m['id'] == MACHINE)
    return next(x['value'] for x in machine['metrics'] if x['key'] == METRIC)


def read_modbus(address):
    # Message 1, protocol 0, 6 bytes follow: unit 1, function 3, address, 2 words.
    request = struct.pack('>HHHBBHH', 1, 0, 6, 1, 3, address, 2)
    with socket.create_connection(('127.0.0.1', PLC_PORT), timeout=3) as plc:
        plc.sendall(request)
        reply = plc.makefile('rb').read(13)
    print('Sent     ', request.hex(' '))
    print('Received ', reply.hex(' '))
    # The last 4 bytes are one 32-bit number.
    return struct.unpack('>f', reply[9:])[0]


# Pause first, so both reads see the same moment.
state = api('control', {'paused': True})
try:
    web = read_web(state)
    modbus = read_modbus(ADDRESS)
    print('Web API  ', web)
    print('Modbus   ', modbus)
    print('Same     ', round(modbus, 2) == web)
finally:
    api('control', {'paused': False})
```

ড্যাশবোর্ডে **রিসেট** চেপে নিশ্চিত করুন। তারপর সঙ্গে সঙ্গে প্রোগ্রামটি চালান:

```sh
python3 lab2_read_both.py
```

<details>
<summary>যে ফল আসার কথা</summary>

```text
Sent      00 01 00 00 00 06 01 03 00 94 00 02
Received  00 01 00 00 00 07 01 03 04 41 00 00 00
Web API   8.0
Modbus    8.0
Same      True
```

এটি একেবারে শুরুর ফল, তখন চাপ ঠিক 8 bar। পরে চালালে `Received` লাইনের শেষ 4টি বাইট আর দুটি চাপের মান আলাদা হবে, কিন্তু শেষ লাইনে `True` থাকতেই হবে।

`Connection refused` দেখালে বুঝবেন অ্যাপটি চালু নেই, অথবা অন্য পোর্টে চালু হয়েছে।

</details>

## ৪. বাইটগুলো পড়ুন

`Sent` দিয়ে শুরু লাইনটি দেখুন।

| বাইট | অর্থ |
| --- | --- |
| `00 01` | ১ নম্বর বার্তা। উত্তরেও একই নম্বর থাকে। |
| `00 00` | প্রোটোকল 0, মানে Modbus |
| `00 06` | এরপর 6 বাইট আছে |
| `01` | ১ নম্বর ডিভাইস |
| `03` | ফাংশন 3: রেজিস্টার পড়ো |
| `00 94` | 148 নম্বর রেজিস্টার থেকে শুরু। হেক্সাডেসিমাল 94 মানে 9 × 16 + 4 = 148। |
| `00 02` | 2টি রেজিস্টার পড়ো |

**প্রশ্ন ৩।** উত্তরের `04` আর তার পরের 4টি বাইট কী?

<details>
<summary>উত্তর</summary>

`04` মানে এরপর 4 বাইট তথ্য আছে। ওই 4 বাইটই হলো দুটি রেজিস্টার। দুটি মিলে একটি 32 বিটের দশমিক সংখ্যা হয়: `41 00 00 00` মানে 8.0।

</details>

## ৫. আরেকটি রিডিং পড়ুন

একটি লাইন বদলে শোধনাগার থেকে বের হওয়া পানির pH পড়ুন। আগে ঠিকানাটি হিসাব করুন। `etp` ব্লক শুরু 16 নম্বর রেজিস্টার থেকে, আর `ph` তার প্রথম রিডিং।

<details>
<summary>উত্তর</summary>

```python
MACHINE, METRIC, ADDRESS = 'etp', 'ph', 20
```

</details>

**প্রশ্ন ৪।** রিসেটের ঠিক পরে ওয়েব এপিআই দেখায় `7.26`, কিন্তু Modbus দেখায় `7.260000228881836`। কোনোটি কি ভুল?

<details>
<summary>উত্তর</summary>

না। 32 বিটের সংখ্যায় 7.26 হুবহু রাখা যায় না, তাই সবচেয়ে কাছের মানটি থাকে। পার্থক্যটি এত ছোট যে কোনো pH সেন্সর তা মাপতে পারে না। এ জন্যই প্রোগ্রামটি মেলানোর আগে মান রাউন্ড করে। এমন দুটি সংখ্যা কখনো সরাসরি `==` দিয়ে মেলাবেন না।

</details>

## চ্যালেঞ্জ

লাইনের ভোল্টেজ পড়ুন: মেশিন `power`, মেট্রিক `voltage_v`। ওয়ার্ড ম্যাপ দেখে ঠিকানা বের করুন। তারপর ড্যাশবোর্ডে **বিদ্যুৎ বন্ধ করুন** চেপে প্রোগ্রামটি আবার চালান।

<details>
<summary>উত্তর</summary>

```python
MACHINE, METRIC, ADDRESS = 'power', 'voltage_v', 342
```

ব্লক শুরু 336 থেকে। প্রথমে 4টি রেজিস্টার বাদ দিন, তারপর প্রথম রিডিং `power_kw`-এর জন্য আরও 2টি: 336 + 4 + 2 = 342। মান আসবে প্রায় 400 V, আর বিদ্যুৎ না থাকলে 0।

ভুল ঠিকানা দিলেও Modbus একটি সংখ্যা দেবে, তবে সেটি অন্য কিছুর মান। এ জন্যই আরেকটি উৎসের সঙ্গে মিলিয়ে দেখা জরুরি।

</details>

এরপর: [ল্যাব ৩](3-warn-before-the-alarm.bn.md)।
