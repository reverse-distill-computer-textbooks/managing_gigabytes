"""Frame: 4-byte big-endian count, then canonical positive ULEB128 gaps."""
MAX = (1 << 32) - 1


def encode(ids):
    out = bytearray(4)
    prev = count = 0
    for doc in ids:
        if type(doc) is not int or not prev < doc <= MAX:
            raise ValueError("expected increasing positive u32 IDs")
        gap = doc - prev
        while gap >= 128:
            out.append((gap & 127) | 128)
            gap >>= 7
        out.append(gap)
        prev = doc
        count += 1
    out[:4] = count.to_bytes(4, "big")
    return bytes(out)


def decode(frame):
    if len(frame) < 4:
        raise ValueError("short header")
    prev, offset = 0, 4
    for _ in range(int.from_bytes(frame[:4], "big")):
        gap = 0
        for shift in range(0, 35, 7):
            if offset == len(frame):
                raise ValueError("truncated gap")
            b = frame[offset]
            offset += 1
            gap |= (b & 127) << shift
            if b < 128:
                if b == 0 or gap > MAX - prev:
                    raise ValueError("zero, noncanonical or overflowing gap")
                prev += gap
                yield prev
                break
        else:
            raise ValueError("oversized gap")
    if offset != len(frame):
        raise ValueError("trailing data")


def intersect(left, right):
    """Merge directly over encoded streams, validating even unneeded tails."""
    a, b = decode(left), decode(right)
    x, y = next(a, None), next(b, None)
    common = []
    while x is not None and y is not None:
        if x == y:
            common.append(x)
            x, y = next(a, None), next(b, None)
        elif x < y:
            x = next(a, None)
        else:
            y = next(b, None)
    for _ in a:
        pass
    for _ in b:
        pass
    return common


if __name__ == "__main__":
    a, b = encode([2, 3, 130, 400]), encode([1, 3, 130, 410])
    print("Left frame:", a.hex())
    print("Matching IDs:", ", ".join(map(str, intersect(a, b))))
