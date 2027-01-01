# Read-only simulator protocols

These listeners serve synthetic snapshots on **127.0.0.1 only**. No device connections, forwarding, writes, authentication or persistence. Use a trusted local machine. This is a small simulation subset, not a complete PLC stack.

With the simulator running, try the Python 3 standard-library clients from the project root:

```sh
python3 examples/protocol_modbus.py
python3 examples/protocol_plc.py
```

Both read ETP status and pH. Each request sees one snapshot; readings may change between requests. Set `PLC_BASE` in both environments to change the first port (default 15020; 1024–65532). `PLC_BASE=0` disables the listeners in the application. Startup binds all four ports before spawning tasks; a bind failure releases the others.

| Port | Adapter | Accepted reads |
|---|---|---|
| 15020 (+0) | Modbus TCP | MBAP protocol 0, length 2–254, transaction and unit echoed; FC03 and FC04 share the same words. |
| 15021 (+1) | Modbus RTU over TCP | Fixed eight-byte requests, unit 1–247, FC03 or FC04, CRC16 low byte first. No serial timing or MBAP. |
| 15022 (+2) | S7 over ISO-on-TCP | TPKT, COTP connection request, Setup Communication (240–480 byte negotiated PDU), then single-item Read Var, S7ANY DB1 BYTE, WORD or DWORD. Byte-aligned bit offset; maximum result bytes = PDU size minus 18. |
| 15023 (+3) | SLMP binary 3E | Batch read command `0401`, subcommand `0000`, D words (`A8`), request data length 6–256 bytes. Routing fields are echoed only. |

Modbus and SLMP read 1–125 words. Modbus exceptions 01/02/03 indicate unsupported function, address or quantity/format. SLMP returns C059/C056/C051 for unsupported request, address or quantity. S7 returns item error 05 for invalid ranges/areas and 06 for unsupported types. Bad framing, bad CRC or unsupported S7 jobs close the connection. Each listener allows 16 simultaneous sessions; each exchange has a 30-second deadline and a 512-byte input buffer. Reconnect after idle timeout.

## Shared word map

Addresses are decimal, zero-based, **0–399**. Word `N` means Modbus offset `N`, SLMP `D<N>` or S7 DB1 byte offset `2*N` (wire bit offset `16*N`). Modbus and S7 send big-endian words. SLMP sends little-endian bytes within each word. All two-word values put the high word first.

- 0–1: `time_s`, unsigned 32-bit whole seconds truncated and saturated to range.
- 2: `outage` (0 or 1). 3–15: reserved, zero.
- Each block occupies 64 words. At block offsets +0, +1, +2: running, fault and nonempty alarm flags (0 or 1). +3: metric count, capped at 30.
- Metric index `j` starts at +4 + 2×`j` and occupies two words, IEEE 754 binary32, no scaling. Read both words together. Missing machines and unused words are zero. Machine IDs determine blocks; metric order follows the snapshot. See [the local API](api.md) for units, labels, ranges and alarm text.

| ID | Block start | Metric keys in order (+4, +6, +8, +10, +12) |
|---|---:|---|
| `etp` | 16 | `ph`, `do_mg_l`, `flow_m3_h`, `cod_mg_l`, `turbidity_ntu` |
| `dye` | 80 | `temp_c`, `pressure_bar`, `pump_rpm`, `flow_l_min`, `progress_pct` |
| `boiler` | 144 | `pressure_bar`, `temp_c`, `steam_kg_h`, `gas_m3_h`, `level_pct` |
| `compressor` | 208 | `pressure_bar`, `oil_temp_c`, `flow_m3_min`, `power_kw`, `vibration_mm_s` |
| `softener` | 272 | `flow_m3_h`, `hardness_ppm`, `inlet_bar`, `outlet_bar`, `brine_pct` |
| `power` | 336 | `power_kw`, `voltage_v`, `current_a`, `frequency_hz`, `power_factor` |

Example: ETP pH is words 20–21, D20–D21 or DB1 bytes 40–43. Decode a pair as `struct.unpack(">f", struct.pack(">HH", high, low))[0]` after decoding the individual words.

Run `cargo test --lib protocols` for mapping, parser and loopback checks.
