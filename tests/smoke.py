"""Launch a disposable server. Does not connect to any other application."""
import json
import os
import subprocess
import sys
import time
import urllib.error
import urllib.request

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
        try:
            call('control',body,origin)
            raise AssertionError('invalid input accepted')
        except urllib.error.HTTPError as err:
            assert err.code == expected, err.code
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
        finally:
            p.terminate()
