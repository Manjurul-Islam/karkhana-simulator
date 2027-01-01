"""Launch a disposable server. Does not connect to any other application."""
import json
import os
import subprocess
import sys
import tempfile
import time
import urllib.error
import urllib.request
from pathlib import Path

port = int(os.getenv('TEST_PORT', '18986'))
url = f'http://127.0.0.1:{port}'


def call(path='state', command=None, origin=url):
    request = urllib.request.Request(url + '/api/' + path,
        data=None if command is None else json.dumps(command).encode(),
        headers={'Origin': origin, 'Content-Type': 'application/json'})
    with urllib.request.urlopen(request, timeout=3) as response:
        return json.load(response)


def post(**command):
    return call('control', command)


def refused(path, body, origin, expected):
    try:
        call(path, body, origin)
    except urllib.error.HTTPError as err:
        assert err.code == expected, err.code
    else:
        raise AssertionError('invalid input accepted')


def check_scenarios(binary):
    def fast_from_zero(restart):
        # At 20x only every 20th second is published, so both runs must start from second 0.
        while True:
            restart()
            if post(paused=True)['time_s'] == 0:
                break
        post(speed=20)

    fast_from_zero(lambda: post(reset=True))
    post(machine='boiler', fault=True)
    post(paused=False)
    time.sleep(2.2)
    post(paused=True)
    live, recorded = call(), call('scenario')
    refused('scenario', recorded, 'https://invalid.example', 403)
    refused('scenario', {'steps': []}, url, 400)
    fast_from_zero(lambda: call('scenario', recorded))
    post(paused=False)
    for _ in range(60):
        time.sleep(.2)
        if call()['scenario']['finished']:
            break
    assert call()['scenario']['passed'] == 7 and not call()['scenario']['failed'], call()['scenario']
    at_end = [s for s in call('history') if s['time_s'] == live['time_s']]
    assert at_end and at_end[0]['machines'] == live['machines']
    assert 'scenario' not in post(reset=True)
    with tempfile.TemporaryDirectory() as folder:
        def run(steps):
            path = os.path.join(folder, 'test.json')
            with open(path, 'w', encoding='utf-8') as f:
                json.dump({**recorded, 'steps': steps}, f)
            return subprocess.run([binary, 'run', path], capture_output=True, timeout=20).returncode
        assert run(recorded['steps']) == 0
        assert run(recorded['steps'][1:]) == 1
        assert run([]) == 2
    examples = Path(__file__).parent.parent / 'examples' / 'scenarios'
    subprocess.run([binary, 'run', *map(str, sorted(examples.glob('*.json')))], check=True, timeout=20)


def check():
    assert len(call()['machines']) == 6
    assert b'<html' in urllib.request.urlopen(url).read().lower()
    a = post(paused=True)
    time.sleep(1.1)
    assert call() == a
    assert post(speed=20)['speed'] == 20
    assert post(outage=True)['outage']
    post(outage=False)
    assert next(m for m in post(machine='boiler', fault=True)['machines'] if m['id']=='boiler')['fault']
    for body, origin, expected in [({'speed':0},url,400),({'machine':'invalid','fault':True},url,400),
                                    ({'outage':True},'https://invalid.example',403),({'reset':True,'speed':5},url,400)]:
        refused('control', body, origin, expected)
    assert post(reset=True)['time_s'] == 0
    time.sleep(1.2)
    assert call('history')[-1]['time_s'] > 0
    print('Passed: dashboard, telemetry, controls, input validation, origin, reset and history')


if __name__ == '__main__':
    with subprocess.Popen([sys.argv[1]], env={**os.environ, 'PORT': str(port), 'PLC_BASE':'0', 'BIND':'127.0.0.1'}) as p:
        try:
            for _ in range(80):
                assert p.poll() is None
                try:
                    call()
                    break
                except urllib.error.URLError:
                    time.sleep(.1)
            check()
            check_scenarios(sys.argv[1])
            print('Passed: scenario recording, playback and exit codes')
        finally:
            p.terminate()
