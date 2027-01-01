# Lab 2: One reading, two routes

[বাংলা](2-one-reading-two-routes.bn.md) · [All labs](README.md)

A web page asks for data with names: "boiler, steam pressure". Most factory controllers do not know names. They keep numbers in a long row of numbered boxes, and a protocol called Modbus reads those boxes. You will read the same steam pressure both ways and check that they agree.

**You need:** the app running on your computer, and Python. The browser demo will not work here, because it has no API or Modbus.

## 1. Read it over the web

1. Start the app and open http://127.0.0.1:8986/api/state in your browser. This is the web API.
2. Find `"id":"boiler"`, then `"key":"pressure_bar"` near it.

**Question 1.** What tells you that this number is a pressure in bar?

<details>
<summary>Answer</summary>

The data says so. Each reading comes with a `key`, a `label`, a `value` and a `unit`. A person or a program can understand it without a manual.

</details>

## 2. Find the Modbus address

Modbus gives you only numbers, so you need a map. Each box is called a **register** and holds 16 bits. The [word map](../protocols.md#shared-word-map) says:

- The boiler block starts at register 144.
- The first 4 registers of a block are running, fault, alarm and the number of readings.
- Then each reading uses 2 registers. `pressure_bar` is the boiler's first reading.

**Question 2.** Which two registers hold the steam pressure?

<details>
<summary>Answer</summary>

148 and 149. The block starts at 144, and 144 + 4 = 148.

</details>

## 3. Read both

Save this as `lab2_read_both.py`. It is also in the `examples/labs` folder of the source code.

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

In the dashboard press **Reset** and confirm. Then run the program straight away:

```sh
python3 lab2_read_both.py
```

<details>
<summary>Expected result</summary>

```text
Sent      00 01 00 00 00 06 01 03 00 94 00 02
Received  00 01 00 00 00 07 01 03 04 41 00 00 00
Web API   8.0
Modbus    8.0
Same      True
```

This is the result at the very start, when the pressure is exactly 8 bar. If you run it later, the last 4 received bytes and both pressures will be different, but the last line must still say `True`.

`Connection refused` means that the app is not running, or that it was started with other ports.

</details>

## 4. Read the bytes

Look at the line that starts with `Sent`.

| Bytes | Meaning |
| --- | --- |
| `00 01` | Message number 1. The reply repeats it. |
| `00 00` | Protocol 0, which means Modbus |
| `00 06` | 6 bytes follow |
| `01` | Device number 1 |
| `03` | Function 3: read registers |
| `00 94` | Start at register 148. Hexadecimal 94 is 9 × 16 + 4 = 148. |
| `00 02` | Read 2 registers |

**Question 3.** In the reply, what are `04` and the 4 bytes after it?

<details>
<summary>Answer</summary>

`04` says that 4 bytes of data follow. The 4 bytes are the two registers. Together they make one 32-bit decimal number: `41 00 00 00` is 8.0.

</details>

## 5. Try another reading

Change one line to read the pH of the water leaving the treatment plant. Work out the address first. The block `etp` starts at register 16 and `ph` is its first reading.

<details>
<summary>Answer</summary>

```python
MACHINE, METRIC, ADDRESS = 'etp', 'ph', 20
```

</details>

**Question 4.** Right after a reset, the web API shows `7.26` but Modbus shows `7.260000228881836`. Is one of them wrong?

<details>
<summary>Answer</summary>

No. A 32-bit number cannot store 7.26 exactly, so it holds the nearest value it can. The difference is far smaller than any pH sensor can measure. This is why the program rounds before it compares. Never test two such numbers with a plain `==`.

</details>

## Challenge

Read the line voltage: machine `power`, metric `voltage_v`. Use the word map to find the address. Then press **Simulate Outage** in the dashboard and run the program again.

<details>
<summary>Answer</summary>

```python
MACHINE, METRIC, ADDRESS = 'power', 'voltage_v', 342
```

The block starts at 336. Skip 4 registers, then 2 more for the first reading, `power_kw`: 336 + 4 + 2 = 342. You should see about 400 V, and 0 during the outage.

If you use a wrong address, Modbus still returns a number. It just belongs to something else. That is why checking against a second source matters.

</details>

Next: [Lab 3](3-warn-before-the-alarm.md).
