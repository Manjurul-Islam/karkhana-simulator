"""Common helpers for synthetic Karkhana simulator reads only."""
import os
import socket
import struct


def connect(offset):
    base = int(os.getenv("PLC_BASE", "15020"))
    if not 1024 <= base <= 65532:
        raise ValueError("Set PLC_BASE to the running simulator's base port")
    return socket.create_connection(("127.0.0.1", base + offset), timeout=3)


def receive(sock, size):
    if not 0 < size <= 512:
        raise ValueError("Unexpected frame length")
    data = bytearray()
    while len(data) < size:
        chunk = sock.recv(size - len(data))
        if not chunk:
            raise EOFError("Simulator closed the connection")
        data.extend(chunk)
    return bytes(data)


def show(name, data, endian=">"):
    words = struct.unpack(endian + "6H", data)
    value, = struct.unpack(">f", struct.pack(">HH", *words[4:]))
    print(name, "etp: running=%d fault=%d alarm=%d metrics=%d" % words[:4],
          "first=", value if words[3] else None)
