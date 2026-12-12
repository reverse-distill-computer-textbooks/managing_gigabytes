//! Four-byte big-endian count followed by canonical positive ULEB128 gaps.
type R<T> = Result<T, &'static str>;

fn encode(ids: &[u32]) -> R<Vec<u8>> {
    let count = u32::try_from(ids.len()).map_err(|_| "count overflow")?;
    let mut out = count.to_be_bytes().to_vec();
    let mut prev = 0;
    for &doc in ids {
        if doc <= prev {
            return Err("expected increasing positive u32 IDs");
        }
        let mut gap = doc - prev;
        while gap >= 128 {
            out.push(((gap & 127) as u8) | 128);
            gap >>= 7;
        }
        out.push(gap as u8);
        prev = doc;
    }
    Ok(out)
}

struct Decoder<'a> {
    remaining: u32,
    bytes: &'a [u8],
    prev: u32,
}

impl<'a> Decoder<'a> {
    fn new(frame: &'a [u8]) -> R<Self> {
        let header = frame.get(..4).ok_or("short header")?;
        let remaining = u32::from_be_bytes(header.try_into().unwrap());
        Ok(Self { remaining, bytes: &frame[4..], prev: 0 })
    }

    fn next(&mut self) -> R<Option<u32>> {
        if self.remaining == 0 {
            return if self.bytes.is_empty() { Ok(None) } else { Err("trailing data") };
        }
        let mut gap = 0u64;
        for shift in (0..35).step_by(7) {
            let (&b, rest) = self.bytes.split_first().ok_or("truncated gap")?;
            self.bytes = rest;
            gap |= u64::from(b & 127) << shift;
            if b < 128 {
                if b == 0 || gap > u64::from(u32::MAX - self.prev) {
                    return Err("zero, noncanonical or overflowing gap");
                }
                self.prev += gap as u32;
                self.remaining -= 1;
                return Ok(Some(self.prev));
            }
        }
        Err("oversized gap")
    }
}

fn intersect(left: &[u8], right: &[u8]) -> R<Vec<u32>> {
    use std::cmp::Ordering::*;
    let (mut a, mut b) = (Decoder::new(left)?, Decoder::new(right)?);
    let (mut x, mut y) = (a.next()?, b.next()?);
    let mut common = Vec::new();
    while let (Some(i), Some(j)) = (x, y) {
        match i.cmp(&j) {
            Less => x = a.next()?,
            Greater => y = b.next()?,
            Equal => {
                common.push(i);
                x = a.next()?;
                y = b.next()?;
            }
        }
    }
    while a.next()?.is_some() {}
    while b.next()?.is_some() {}
    Ok(common)
}

fn main() -> R<()> {
    let a = encode(&[2, 3, 130, 400])?;
    let b = encode(&[1, 3, 130, 410])?;
    println!("Left frame: {}", a.iter().map(|v| format!("{v:02x}")).collect::<String>());
    println!("Matching IDs: {}", intersect(&a, &b)?.iter().map(u32::to_string)
        .collect::<Vec<_>>().join(", "));
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_pairs() {
        let universe = [1, 2, 128, 129, 16384, 2097152, u32::MAX];
        let frame = |mask| encode(&universe.iter().enumerate()
            .filter(|(i, _)| (mask & (1u32 << i)) != 0)
            .map(|(_, &x)| x).collect::<Vec<_>>()).unwrap();
        for a in 0u32..128 {
            for b in 0u32..128 {
                let want: Vec<_> = universe.iter().enumerate()
                    .filter(|(i, _)| (a & b & (1u32 << i)) != 0)
                    .map(|(_, &x)| x).collect();
                assert_eq!(intersect(&frame(a), &frame(b)).unwrap(), want);
            }
        }
    }

    #[test]
    fn malformed_and_wire_format() {
        let valid = encode(&[1, 129]).unwrap();
        assert_eq!(valid, [0, 0, 0, 2, 1, 128, 1]);
        let empty = encode(&[]).unwrap();
        for end in 0..valid.len() {
            assert!(intersect(&empty, &valid[..end]).is_err());
        }
        let malformed: &[&[u8]] = &[
            &[0, 0, 0, 0, 0], &[0, 0, 0, 1, 0], &[0, 0, 0, 1, 129, 0],
            &[0, 0, 0, 1, 128, 128, 128, 128, 128, 1],
            &[0, 0, 0, 2, 255, 255, 255, 255, 15, 1],
        ];
        for f in malformed {
            assert!(intersect(&empty, f).is_err());
            assert!(intersect(f, &empty).is_err());
        }
        for ids in [&[0][..], &[3, 3], &[5, 2]] {
            assert!(encode(ids).is_err());
        }
    }
}
