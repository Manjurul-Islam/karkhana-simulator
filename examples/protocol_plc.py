"""Read the same six virtual ETP words from S7 DB1 and SLMP D16."""
from protocol_local import connect, receive, show


def tpkt(sock, hex_payload, expected):
    data = bytes.fromhex(hex_payload)
    sock.sendall(bytes([3, 0, 0, len(data) + 4]) + data)
    header = receive(sock, 4)
    reply = receive(sock, int.from_bytes(header[2:], "big") - 4)
    if header[:2] != bytes([3, 0]) or not reply.startswith(bytes.fromhex(expected)):
        raise ValueError("Unexpected ISO/S7 reply")
    return reply


if __name__ == "__main__":
    with connect(2) as sock:
        tpkt(sock, "11 e0 0000 0001 00 c102 0100 c202 0102 c001 0a", "11 d0 0001")
        tpkt(sock, "02 f080 3201 0000 0001 0008 0000 f000 0001 0001 01e0",
             "02 f080 3203 0000 0001 0008 0000 0000 f000")
        reply = tpkt(sock, "02 f080 3201 0000 0002 000e 0000 0401 "
                     "120a 1002 000c 0001 84 000100",
                     "02 f080 3203 0000 0002 0002 0010 0000 0401 ff04 0060")
        show("S7", reply[21:])
    with connect(3) as sock:
        sock.sendall(bytes.fromhex("5000 00 ff ff03 00 0c00 1000 0104 0000 100000 a8 0600"))
        if receive(sock, 11) != bytes.fromhex("d000 00 ff ff03 00 0e00 0000"):
            raise ValueError("Unexpected SLMP reply")
        show("SLMP", receive(sock, 12), "<")
