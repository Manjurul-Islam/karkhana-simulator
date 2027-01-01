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
