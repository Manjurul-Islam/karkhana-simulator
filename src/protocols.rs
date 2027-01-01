//! Read-only loopback projections of the simulator. See docs/protocols.md.
use serde_json::Value;
use std::{
    io,
    net::Ipv4Addr,
    sync::{Arc, RwLock},
    time::Duration,
};
use tokio::{
    io::{AsyncReadExt, AsyncWriteExt},
    net::{TcpListener, TcpStream},
    sync::Semaphore,
    time::timeout,
};
type Snapshot = Arc<RwLock<Value>>;
type Words = [u16; 400];
const IDS: [&str; 6] = ["etp", "dye", "boiler", "compressor", "softener", "power"];
fn words(v: &Value) -> Words {
    let mut w = [0; 400];
    let t = v["time_s"].as_f64().unwrap_or_default() as u32;
    w[0] = (t >> 16) as u16;
    w[1] = t as u16;
    w[2] = (v["outage"] == true) as u16;
    for m in v["machines"].as_array().into_iter().flatten().take(64) {
        let Some(i) = IDS.iter().position(|id| m["id"] == *id) else {
            continue;
        };
        let a = 16 + 64 * i;
        let block = &mut w[a..a + 64];
        block.fill(0);
        block[0] = (m["running"] == true) as u16;
        block[1] = (m["fault"] == true) as u16;
        block[2] = m["alarm"].as_str().is_some_and(|s| !s.is_empty()) as u16;
        for (j, metric) in m["metrics"]
            .as_array()
            .into_iter()
            .flatten()
            .take(30)
            .enumerate()
        {
            let bits = (metric["value"].as_f64().unwrap_or_default() as f32).to_bits();
            block[3] += 1;
            block[4 + j * 2] = (bits >> 16) as u16;
            block[5 + j * 2] = bits as u16;
        }
    }
    w
}
fn crc(data: &[u8]) -> u16 {
    let mut c = 0xffff;
    for &b in data {
        c ^= b as u16;
        for _ in 0..8 {
            c = (c >> 1) ^ if c & 1 == 1 { 0xa001 } else { 0 };
        }
    }
    c
}
fn be(h: u8, l: u8) -> usize {
    u16::from_be_bytes([h, l]) as usize
}
fn mb(p: &[u8], w: &Words) -> Vec<u8> {
    let fc = p.first().copied().unwrap_or_default();
    if !matches!(fc, 3 | 4) {
        return vec![fc | 128, 1];
    }
    let [_, a, b, c, d] = *p else {
        return vec![fc | 128, 3];
    };
    let (addr, n) = (be(a, b), be(c, d));
    if !(1..=125).contains(&n) {
        return vec![fc | 128, 3];
    }
    let Some(slice) = w.get(addr..addr + n) else {
        return vec![fc | 128, 2];
    };
    let mut out = vec![fc, (n * 2) as u8];
    out.extend(slice.iter().flat_map(|x| x.to_be_bytes()));
    out
}
fn slmp(p: &[u8], w: &Words) -> Vec<u8> {
    let [_, _, 1, 4, 0, 0, l, h, upper, 0xa8, nl, nh] = *p else {
        return vec![0x59, 0xc0];
    };
    let a = be(h, l) + ((upper as usize) << 16);
    let n = be(nh, nl);
    if !(1..=125).contains(&n) {
        return vec![0x51, 0xc0];
    }
    let Some(slice) = w.get(a..a + n) else {
        return vec![0x56, 0xc0];
    };
    let mut out = vec![0, 0];
    out.extend(slice.iter().flat_map(|x| x.to_le_bytes()));
    out
}
// Single S7ANY item, byte-addressable DB1. The request offset is in bits.
fn read_var(p: &[u8], w: &Words, limit: usize) -> Option<Vec<u8>> {
    let [4, 1, 18, 10, 16, kind, h, l, dh, dl, area, x, y, z] = *p else {
        return None;
    };
    let width = match kind {
        2 => 1,
        4 => 2,
        6 => 4,
        _ => return Some(vec![6, 0, 0, 0]),
    };
    let bit = (x as usize) * 65536 + be(y, z);
    let a = bit / 8;
    let n = be(h, l) * width;
    if area != 132
        || be(dh, dl) != 1
        || !bit.is_multiple_of(8)
        || n == 0
        || n + 18 > limit
        || a + n > w.len() * 2
    {
        return Some(vec![5, 0, 0, 0]);
    }
    let [bh, bl] = ((n * 8) as u16).to_be_bytes();
    let mut out = vec![255, 4, bh, bl];
    out.extend((a..a + n).map(|i| w[i / 2].to_be_bytes()[i % 2]));
    Some(out)
}

#[derive(Clone, Copy)]
enum Wire {
    Tcp,
    Rtu,
    S7,
    Slmp,
}
/// Bind all four endpoints before starting any accept loop. Use 15020 by default.
pub async fn start(snapshot: Snapshot, base: u16) -> io::Result<()> {
    if base == 0 || base.checked_add(3).is_none() {
        return Err(io::ErrorKind::InvalidInput.into());
    }
    let mut listeners = Vec::new();
    for (offset, wire) in [Wire::Tcp, Wire::Rtu, Wire::S7, Wire::Slmp]
        .into_iter()
        .enumerate()
    {
        listeners.push((
            TcpListener::bind((Ipv4Addr::LOCALHOST, base + offset as u16)).await?,
            wire,
        ));
    }
    for (listener, wire) in listeners {
        let snapshot = snapshot.clone();
        tokio::spawn(async move {
            let slots = Arc::new(Semaphore::new(16));
            loop {
                let Ok((mut stream, _)) = listener.accept().await else {
                    tokio::time::sleep(Duration::from_millis(100)).await;
                    continue;
                };
                let Ok(slot) = slots.clone().try_acquire_owned() else {
                    continue;
                };
                let snapshot = snapshot.clone();
                tokio::spawn(async move {
                    let _slot = slot;
                    let mut state = Session::New;
                    while let Ok(Ok(())) = timeout(
                        Duration::from_secs(30),
                        exchange(&mut stream, wire, &mut state, &snapshot),
                    )
                    .await
                    {}
                });
            }
        });
    }
    Ok(())
}
fn invalid() -> io::Error {
    io::ErrorKind::InvalidData.into()
}
// Do not block a runtime thread behind a snapshot writer.
async fn current(s: &Snapshot) -> io::Result<Words> {
    loop {
        match s.try_read() {
            Ok(v) => return Ok(words(&v)),
            Err(std::sync::TryLockError::Poisoned(_)) => return Err(invalid()),
            Err(_) => {}
        }
        tokio::time::sleep(Duration::from_millis(2)).await;
    }
}
async fn exchange(
    stream: &mut TcpStream,
    wire: Wire,
    state: &mut Session,
    s: &Snapshot,
) -> io::Result<()> {
    let mut buf = [0; 512];
    let out = match wire {
        Wire::Tcp => {
            stream.read_exact(&mut buf[..7]).await?;
            let n = be(buf[4], buf[5]);
            if buf[2..4] != [0, 0] || !(2..=254).contains(&n) {
                return Err(invalid());
            }
            let p = &mut buf[7..6 + n];
            stream.read_exact(p).await?;
            let reply = mb(p, &current(s).await?);
            buf[5] = (1 + reply.len()) as u8;
            let mut out = buf[..7].to_vec();
            out.extend(reply);
            out
        }
        Wire::Rtu => {
            stream.read_exact(&mut buf[..8]).await?;
            if !(1..=247).contains(&buf[0]) || crc(&buf[..6]).to_le_bytes() != buf[6..8] {
                return Err(invalid());
            }
            let mut out = vec![buf[0]];
            out.extend(mb(&buf[1..6], &current(s).await?));
            out.extend(crc(&out).to_le_bytes());
            out
        }
        Wire::Slmp => {
            stream.read_exact(&mut buf[..9]).await?;
            let n = be(buf[8], buf[7]);
            if buf[..2] != [80, 0] || !(6..=256).contains(&n) {
                return Err(invalid());
            }
            let p = &mut buf[9..9 + n];
            stream.read_exact(p).await?;
            let reply = slmp(p, &current(s).await?);
            let mut out = buf[..7].to_vec();
            out[0] = 0xd0;
            out.extend((reply.len() as u16).to_le_bytes());
            out.extend(reply);
            out
        }
        Wire::S7 => {
            stream.read_exact(&mut buf[..4]).await?;
            let n = be(buf[2], buf[3]);
            if buf[..2] != [3, 0] || !(7..=buf.len()).contains(&n) {
                return Err(invalid());
            }
            let p = &mut buf[4..n];
            stream.read_exact(p).await?;
            let reply = state.answer(p, &current(s).await?).ok_or_else(invalid)?;
            let mut out = vec![3, 0];
            out.extend(((reply.len() + 4) as u16).to_be_bytes());
            out.extend(reply);
            out
        }
    };
    stream.write_all(&out).await
}

enum Session {
    New,
    Connected,
    Ready(usize),
}
impl Session {
    fn answer(&mut self, frame: &[u8], w: &Words) -> Option<Vec<u8>> {
        if matches!(self, Self::New) {
            let [li, 0xe0, 0, 0, h, l, 0, options @ ..] = frame else {
                return None;
            };
            if *li as usize + 1 != frame.len() {
                return None;
            }
            let mut out = vec![*li, 0xd0, *h, *l, 0, 1, 0];
            let mut rest = options;
            while !rest.is_empty() {
                match rest {
                    [0xc0, 1, size @ 9..=16, tail @ ..] => {
                        out.extend([0xc0, 1, *size]);
                        rest = tail
                    }
                    [key @ (0xc1 | 0xc2), 2, a, b, tail @ ..] => {
                        out.extend([*key, *a, *b]);
                        rest = tail
                    }
                    _ => return None,
                }
            }
            *self = Self::Connected;
            return Some(out);
        }
        // COTP Data, S7 Job, no request data section.
        let [2, 0xf0, 0x80, 0x32, 1, 0, 0, rh, rl, ph, pl, 0, 0, p @ ..] = frame else {
            return None;
        };
        if be(*ph, *pl) != p.len() {
            return None;
        }
        let (params, data) = match self {
            Self::Connected => {
                let [0xf0, 0, _, _, _, _, h, l] = *p else {
                    return None;
                };
                let limit = be(h, l).min(480);
                if limit < 240 {
                    return None;
                }
                *self = Self::Ready(limit);
                let [hi, lo] = (limit as u16).to_be_bytes();
                (vec![0xf0, 0, 0, 1, 0, 1, hi, lo], Vec::new())
            }
            Self::Ready(limit) => (vec![4, 1], read_var(p, w, *limit)?),
            Self::New => return None,
        };
        let mut out = vec![
            2,
            0xf0,
            0x80,
            0x32,
            3,
            0,
            0,
            *rh,
            *rl,
            0,
            params.len() as u8,
        ];
        out.extend((data.len() as u16).to_be_bytes());
        out.extend([0, 0]);
        out.extend(params);
        out.extend(data);
        Some(out)
    }
}

#[cfg(test)]
mod protocols_tests {
    use super::*;
    use serde_json::json;
    fn sample() -> Value {
        json!({"time_s":65539.5,"outage":true,"machines":[{"id":"dye","running":true,"fault":false,"alarm":"hot","metrics":[{"value":-2.5}]}]})
    }
    #[test]
    fn mapping() {
        let w = words(&sample());
        assert_eq!(&w[..3], &[1, 3, 1]);
        assert_eq!(&w[80..86], &[1, 0, 1, 1, 0xc020, 0]);
        assert_eq!(w[16], 0);
    }
    #[test]
    fn modbus() {
        let w = words(&sample());
        assert_eq!(crc(&[1, 3, 0, 0, 0, 10]), 0xcdc5);
        assert_eq!(mb(&[4, 0, 0, 0, 3], &w), [4, 6, 0, 1, 0, 3, 0, 1]);
        assert_eq!(mb(&[6, 0, 0, 0, 3], &w), [134, 1]);
        assert_eq!(mb(&[3, 255, 255, 0, 1], &w), [131, 2]);
        assert_eq!(mb(&[3, 0, 0, 0, 126], &w), [131, 3]);
    }
    #[test]
    fn batch_read() {
        let mut p = [16, 0, 1, 4, 0, 0, 84, 0, 0, 0xa8, 2, 0];
        let w = words(&sample());
        assert_eq!(slmp(&p, &w), [0, 0, 32, 192, 0, 0]);
        p[3] = 20;
        assert_ne!(slmp(&p, &w), [0, 0]);
        p[3] = 4;
        p[8] = 1;
        assert_eq!(slmp(&p, &w), [0x56, 0xc0]);
    }
    #[test]
    fn db_read() {
        let w = words(&sample());
        let mut p = [4, 1, 18, 10, 16, 2, 0, 4, 0, 1, 132, 0, 5, 64];
        assert_eq!(
            read_var(&p, &w, 240),
            Some(vec![255, 4, 0, 32, 192, 32, 0, 0])
        );
        p[13] = 65;
        assert_eq!(read_var(&p, &w, 240), Some(vec![5, 0, 0, 0]));
        p[0] = 5;
        assert_eq!(read_var(&p, &w, 240), None);
    }
    #[tokio::test]
    async fn localhost() {
        let s = Arc::new(RwLock::new(sample()));
        assert!(start(s.clone(), 65533).await.is_err());
        let mut port = None;
        for _ in 0..32 {
            let l = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).await.unwrap();
            let b = l.local_addr().unwrap().port();
            drop(l);
            if start(s.clone(), b).await.is_ok() {
                port = Some(b);
                break;
            }
        }
        let base = port.expect("bind adjacent ports");
        let mut c = TcpStream::connect((Ipv4Addr::LOCALHOST, base))
            .await
            .unwrap();
        for t in [1, 9] {
            s.write().unwrap()["time_s"] = json!(t);
            c.write_all(&[0, 7, 0, 0, 0, 6, 1, 3, 0, 1, 0, 1])
                .await
                .unwrap();
            let mut buf = [0; 11];
            timeout(Duration::from_secs(2), c.read_exact(&mut buf))
                .await
                .unwrap()
                .unwrap();
            assert_eq!(buf, [0, 7, 0, 0, 0, 5, 1, 3, 2, 0, t]);
        }
        let mut bad = TcpStream::connect((Ipv4Addr::LOCALHOST, base + 1))
            .await
            .unwrap();
        bad.write_all(&[1, 3, 0, 0, 0, 10, 0, 0]).await.unwrap();
        assert_eq!(
            timeout(Duration::from_secs(2), bad.read(&mut [0]))
                .await
                .unwrap()
                .unwrap(),
            0
        );
    }
    #[test]
    fn handshake() {
        let w = words(&sample());
        let mut s = Session::New;
        let setup = [
            2, 240, 128, 50, 1, 0, 0, 0, 1, 0, 8, 0, 0, 240, 0, 0, 1, 0, 1, 3, 192,
        ];
        assert!(s.answer(&setup, &w).is_none());
        assert_eq!(
            s.answer(&[6, 224, 0, 0, 0, 8, 0], &w),
            Some(vec![6, 208, 0, 8, 0, 1, 0])
        );
        assert_eq!(&s.answer(&setup, &w).unwrap()[21..], &[1, 224]);
        let job = [
            2, 240, 128, 50, 1, 0, 0, 0, 2, 0, 14, 0, 0, 4, 1, 18, 10, 16, 2, 0, 4, 0, 1, 132, 0,
            5, 64,
        ];
        for n in 0..job.len() {
            assert!(s.answer(&job[..n], &w).is_none())
        }
        assert_eq!(
            &s.answer(&job, &w).unwrap()[17..],
            &[255, 4, 0, 32, 192, 32, 0, 0]
        );
    }
}
