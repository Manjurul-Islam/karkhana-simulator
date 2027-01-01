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
