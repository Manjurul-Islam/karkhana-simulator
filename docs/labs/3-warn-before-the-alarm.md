# Lab 3: Warn before the alarm

[বাংলা](3-warn-before-the-alarm.bn.md) · [All labs](README.md)

When steam pressure drops below 4 bar, the dye vessel raises an alarm and the batch stops heating. By then it is too late. You will write a program that warns earlier, warns only once, and says what the cause is.

**You need:** the app running on your computer, and Python. Lab 1 helps, because this program uses the rule you found there.

## 1. Watch the pressure

Save this as `watch.py` and run it with `python3 watch.py`. Stop it with Ctrl+C.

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

You should see one line per second, with a pressure close to 8 bar.

## 2. Add a simple warning

Add these lines just before `time.sleep(1)`, run the program, and press **Inject Fault** on the Steam Boiler card. Wait about 15 seconds.

```text
    if pressure < 6.0:
        print('WARNING')
```

**Question 1.** What is wrong with this warning?

<details>
<summary>Answer</summary>

It repeats every second for as long as the pressure is low. People soon stop reading an alarm like that. A useful warning appears once when the problem starts, and says once when it is over.

</details>

## 3. Plan a better one

Your program needs to remember whether it has already warned. It also needs two limits: warn below 6 bar, and clear above 7 bar.

**Question 2.** Why not warn and clear at the same limit, 6 bar?

<details>
<summary>Answer</summary>

Readings always move a little. If the pressure sits near 6 bar, it would cross the limit again and again, and you would get a warning and a clear each time. A gap between the two limits stops this. Engineers call it hysteresis.

</details>

**Question 3.** Look at the boiler and at `outage` in http://127.0.0.1:8986/api/state. How can the program tell a power cut from a boiler fault?

<details>
<summary>Answer</summary>

Check `outage` first. If it is `true`, the cause is the power cut. If it is `false` and the boiler's `fault` is `true`, the cause is the boiler, and its `alarm` has the details. The order matters, because a broken boiler can also lose power.

</details>

Try to write it yourself before you open the solution.

<details>
<summary>One solution</summary>

This is also in the `examples/labs` folder of the source code as `lab3_early_warning.py`.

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

## 4. Test it

Clicking by hand is different every time. A scenario file is not, so use one to test.

1. Start your program.
2. In the dashboard press **Open File** and choose `examples/scenarios/boiler-fault.json` from the app's folder.
3. Press **5×**. The run takes about 50 seconds.
4. Do the same with `power-cut.json`. This one takes about a minute.

<details>
<summary>Expected result</summary>

Boiler fault:

```text
Watching. Press Ctrl+C to stop.
41 s  WARNING  steam 5.91 bar, cause: boiler fault, Burner lockout
152 s  CLEAR    steam 7.01 bar
```

Power cut:

```text
Watching. Press Ctrl+C to stop.
41 s  WARNING  steam 5.91 bar, cause: power cut
192 s  CLEAR    steam 7.01 bar
```

These are the times at 1×. At 5× the program sees only every fifth second, so each line can be up to 5 seconds later and the pressure a little different. The cause must be the same.

</details>

**Question 4.** In the boiler scenario, the plant's own Low steam pressure alarm comes at second 55. How much time did you gain?

<details>
<summary>Answer</summary>

14 seconds: 55 − 41. In a real plant, steam would fall more slowly and the gain could be minutes.

</details>

**Question 5.** What happens if you warn below 7.95 bar to gain more time?

<details>
<summary>Answer</summary>

You would get warnings when nothing is wrong, because normal pressure already moves between about 7.9 and 8.1 bar. Choosing a limit is always a trade between warning early and crying wolf.

</details>

## Challenge

Add a second warning, for the air compressor. The dye vessel needs at least 4.5 bar of air. Choose your own two limits, then write a scenario that proves your warning comes first. The [scenario guide](../scenarios.md) shows how.

There is no single right answer. Compare yours with someone else's.

You have finished the labs. If something was unclear, [tell us](https://github.com/Manjurul-Islam/karkhana-simulator/issues/new/choose). That helps the next person.
