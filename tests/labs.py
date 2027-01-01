"""Check that the guided labs still work and that their stated answers are true.

python3 tests/labs.py target/debug/karkhana-simulator
"""
import json
import os
import re
import subprocess
import sys
import tempfile
import time
import urllib.error
import urllib.request
from pathlib import Path

ROOT = Path(__file__).parent.parent
LABS = ROOT / 'docs' / 'labs'
PORT = int(os.getenv('TEST_PORT', '18987'))
URL = f'http://127.0.0.1:{PORT}'
ENV = {**os.environ, 'PORT': str(PORT), 'PLC_BASE': str(PORT + 10), 'BIND': '127.0.0.1',
       'KARKHANA_URL': URL, 'PYTHONIOENCODING': 'utf-8'}


def read(path):
    return path.read_text(encoding='utf-8')


def blocks(text, language):
    return re.findall(r'^```' + language + r'\n(.*?)^```$', text, re.M | re.S)


def check_documents():
    ui = ''.join(read(ROOT / 'ui' / 'src' / f) for f in ('main.tsx', 'locale.ts'))
    sources = {2: read(ROOT / 'examples/labs/lab2_read_both.py'),
               3: read(ROOT / 'examples/labs/lab3_early_warning.py')}
    pages = sorted(p for p in LABS.glob('*.md') if not p.name.endswith('.bn.md'))
    assert len(pages) == 4
    for page in pages:
        english, bangla = read(page), read(page.with_name(page.stem + '.bn.md'))
        for language in ('python', 'sh', 'text'):
            assert blocks(english, language) == blocks(bangla, language), page
        for mark in ('<details>', '</details>', '\n## ', '\n| ', '\n1. ', '\n- '):
            assert english.count(mark) == bangla.count(mark), (page, mark)
        for text in (english, bangla):
            for link in re.findall(r'\]\(([^)#:]+)(?:#[^)]*)?\)', text):
                assert (LABS / link).exists() or link.startswith('https'), (page, link)
            # Words in bold after "press" are buttons, so they must exist in the dashboard.
            buttons = re.findall(r'(?:[Pp]ress|then) \*\*([^*]+)\*\*', text)
            buttons += re.findall(r'\*\*([^*]+)\*\* (?:চাপুন|চেপে|চাপলে)', text)
            for button in buttons:
                assert f'"{button}"' in ui or button in ('5×', '20×'), (page, button)
        if page.name[0] in '23':
            assert sources[int(page.name[0])] in blocks(english, 'python'), page


def check_lab_1(binary):
    def at(second, machine, **fields):
        return {'at': second, 'expect': {'machine': machine, **fields}}

    def near(second, machine, metric, value, margin):
        return at(second, machine, metric=metric, above=value - margin, below=value + margin)

    others = ['etp', 'dye', 'compressor', 'softener', 'power']
    fault = [near(0, 'boiler', 'pressure_bar', 8, .2), near(0, 'power', 'voltage_v', 400, 5),
             {'at': 0, 'machine': 'boiler', 'fault': True},
             at(1, 'boiler', alarm='Burner lockout'),
             at(23, 'dye', alarm=''), at(27, 'dye', alarm='Low steam pressure'),
             near(30, 'boiler', 'pressure_bar', 3.4, .15), near(30, 'power', 'voltage_v', 400, 5),
             at(30, 'boiler', running=False),
             *[at(30, m, running=True, alarm='Low steam pressure' if m == 'dye' else '') for m in others]]
    cut = [{'at': 0, 'outage': True},
           *[at(30, m, running=False, alarm='Site outage') for m in ['boiler', *others]],
           near(30, 'boiler', 'pressure_bar', 3.4, .15), near(30, 'power', 'voltage_v', 0, .01),
           {'at': 30, 'outage': False},
           *[at(31, m, running=True, alarm='Low instrument air' if m == 'dye' else '')
             for m in ['boiler', *others]],
           at(43, 'dye', alarm='Low instrument air'), at(47, 'dye', alarm=''),
           at(47, 'compressor', metric='pressure_bar', above=4.5)]
    with tempfile.TemporaryDirectory() as folder:
        files = []
        for name, steps in (('fault', fault), ('cut', cut)):
            files.append(os.path.join(folder, name + '.json'))
            with open(files[-1], 'w', encoding='utf-8') as f:
                json.dump({'name': 'Lab 1 ' + name, 'steps': steps}, f)
        # Lab 3, question 5: normal pressure stays near 8 bar but does drop below 7.95.
        normal = [near(t, 'boiler', 'pressure_bar', 8, .15) for t in range(600)]
        files.append(os.path.join(folder, 'normal.json'))
        with open(files[-1], 'w', encoding='utf-8') as f:
            json.dump({'name': 'Lab 3 normal range', 'steps': normal}, f)
        never_low = os.path.join(folder, 'never-low.json')
        with open(never_low, 'w', encoding='utf-8') as f:
            json.dump({'steps': [at(t, 'boiler', metric='pressure_bar', above=7.95) for t in range(600)]}, f)
        assert subprocess.run([binary, 'run', never_low], stdout=subprocess.DEVNULL, timeout=20).returncode == 1
        challenge = ROOT / 'examples/scenarios/fault-then-power-cut.json'
        subprocess.run([binary, 'run', *files, str(challenge)], check=True, timeout=20)


def api(path, body=None):
    data = body if body is None or isinstance(body, bytes) else json.dumps(body).encode()
    request = urllib.request.Request(URL + '/api/' + path, data, {'Content-Type': 'application/json'})
    with urllib.request.urlopen(request, timeout=3) as response:
        return json.load(response)


def from_zero(restart):
    while True:
        restart()
        if api('control', {'paused': True})['time_s'] == 0:
            return


def check_lab_2():
    page = read(LABS / '2-one-reading-two-routes.md')
    program, *changes = blocks(page, 'python')
    line = re.search(r'^MACHINE.*\n', program, re.M).group()

    def run(source):
        from_zero(lambda: api('control', {'reset': True}))
        return subprocess.run([sys.executable, '-c', source], env=ENV, check=True, timeout=20,
                              stdout=subprocess.PIPE).stdout.decode().replace('\r\n', '\n')

    assert run(program) == blocks(page, 'text')[0]
    ph, voltage = (run(program.replace(line, change)) for change in changes)
    assert '7.26\n' in ph and '7.260000228881836' in ph and ph.endswith('True\n'), ph
    assert re.search(r'Web API   (39|40)\d', voltage) and voltage.endswith('True\n'), voltage


def check_lab_3():
    page = read(LABS / '3-warn-before-the-alarm.md')
    starter, *_, program = blocks(page, 'python')

    def watch(source, scenario, done):
        from_zero(lambda: api('scenario', (ROOT / 'examples/scenarios' / scenario).read_bytes()))
        client = subprocess.Popen([sys.executable, '-u', '-c', source], env=ENV, stdout=subprocess.PIPE)
        try:
            time.sleep(1)
            api('control', {'speed': 20})
            api('control', {'paused': False})
            deadline = time.time() + 40
            while not done(api('state')) and time.time() < deadline:
                time.sleep(.2)
            time.sleep(1)
        finally:
            client.kill()
        return client.communicate()[0].decode().splitlines()

    for scenario, cause in (('boiler-fault.json', 'boiler fault, Burner lockout'),
                            ('power-cut.json', 'power cut')):
        lines = [x for x in watch(program, scenario, lambda s: s['scenario']['finished']) if ' s  ' in x]
        assert len(lines) == 2, lines
        # Published every 20 seconds at 20x, so up to 20 seconds after the documented time.
        assert 41 <= int(lines[0].split(' s ')[0]) <= 61 and lines[0].endswith('cause: ' + cause), lines
        assert 'CLEAR' in lines[1], lines
    lines = watch(starter, 'boiler-fault.json', lambda s: s['time_s'] >= 60)
    assert sum(' bar' in x for x in lines) >= 3, lines


if __name__ == '__main__':
    check_documents()
    check_lab_1(sys.argv[1])
    with subprocess.Popen([sys.argv[1]], env=ENV) as server:
        try:
            for _ in range(80):
                assert server.poll() is None
                try:
                    api('state')
                    break
                except urllib.error.URLError:
                    time.sleep(.1)
            check_lab_2()
            check_lab_3()
        finally:
            server.terminate()
    print('Passed: lab documents, answers and programs')
