"""Decode the independent XGetImage scanlines. Run from any directory."""
import csv
import gzip
from pathlib import Path

root = Path(__file__).resolve().parent
print("setting,tool,press,source_tick_ms,first_final_code_ms,settled_pixels_ms,last_different_ms,max_gap_ms")
for press_file in sorted(root.glob("*/*/press.csv")):
    with press_file.open() as stream:
        presses = list(csv.reader(stream))
    for _, index, origin in presses:
        with gzip.open(press_file.with_name(f"strip-{index}.csv.gz"), "rt") as stream:
            samples = [(float(row[0]), float(row[1]), tuple(map(int, row[2:])))
                       for row in csv.reader(stream)]
        def decode(values):
            low, high, *bits = values
            if high - low <= 12:
                return None
            return sum((v > (high + low) / 2) << bit for bit, v in enumerate(bits))
        final = samples[-1][2]
        code = decode(final)
        assert code is not None, "final timestamp strip is unreadable"
        def suffix_start(matches):
            i = len(samples) - 1
            while i and matches(samples[i - 1][2]):
                i -= 1
            return i
        stable = suffix_start(lambda values: values == final)
        fixed = suffix_start(lambda values: decode(values) == code)
        t = float(origin)
        source = (code * 8 - t + 16384) % 32768 - 16384
        gap = max(b[1] - a[1] for a, b in zip(samples, samples[1:]))
        values = [press_file.parent.parent.name, press_file.parent.name, int(index) + 1,
                  source, samples[fixed][1] - t, samples[stable][1] - t,
                  samples[max(0, stable - 1)][0] - t, gap]
        print(",".join(f"{v:.1f}" if isinstance(v, float) else str(v) for v in values))
