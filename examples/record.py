"""Record ten live snapshots as CSV: python3 examples/record.py > readings.csv"""
import csv
import json
import sys
import time
import urllib.request

writer = csv.writer(sys.stdout)
writer.writerow(['time_s', 'machine', 'running', 'fault', 'metric', 'value', 'unit'])
for _ in range(10):
    with urllib.request.urlopen('http://127.0.0.1:8986/api/state', timeout=3) as response:
        state = json.load(response)
    for machine in state['machines']:
        for m in machine['metrics']:
            writer.writerow([state['time_s'], machine['id'], machine['running'],
                             machine['fault'], m['key'], m['value'], m['unit']])
    time.sleep(1)
