"""Read ETP words 16–21 on both simulator Modbus transports."""
from protocol_local import connect, receive, show


def crc(data):
    value = 0xffff
    for byte in data:
        value ^= byte
        for _ in range(8):
            value = (value >> 1) ^ (0xa001 if value & 1 else 0)
    return value.to_bytes(2, "little")


if __name__ == "__main__":
    request = bytes.fromhex("01 03 0010 0006")
    with connect(0) as sock:
        sock.sendall(bytes.fromhex("0001 0000 0006") + request)
        if receive(sock, 9) != bytes.fromhex("0001 0000 000f 01 03 0c"):
            raise ValueError("Unexpected Modbus TCP header")
        show("TCP", receive(sock, 12))
    with connect(1) as sock:
        sock.sendall(request + crc(request))
        reply = receive(sock, 17)
        if reply[:3] != bytes.fromhex("01 03 0c") or crc(reply[:-2]) != reply[-2:]:
            raise ValueError("Invalid RTU frame")
        show("RTU", reply[3:-2])
