"""AOC 2025 Day 5"""

import bisect


def parse(stream) -> tuple[list[tuple[int, int]], list[int]]:
    ranges: list[tuple[int, int]] = []
    for line in stream:
        data = line.strip()
        if not data:
            break
        params = data.split("-")
        low, high = int(params[0]), int(params[1])
        i = bisect.bisect(ranges, low, key=lambda e: e[0])
        ranges.insert(i, (low, high))
    ids = [int(line) for line in stream]

    return ranges, ids


def solve1(ranges: list[tuple[int, int]], ids: list[int]):
    counter = 0
    for value in ids:
        for low, high in ranges:
            if low <= value <= high:
                counter += 1
                break
            if value < low:
                break

    return counter


def solve2(ranges: list[tuple[int, int]], _ids: list[int]):
    counter = 0
    current = 0
    for low, high in ranges:
        current = max(current, low)
        counter += max(0, high - current + 1)
        current = max(current, high + 1)

    return counter


def main(stream):
    ranges, ids = parse(stream)
    print("[1]:", solve1(ranges, ids))
    print("[2]:", solve2(ranges, ids))


if __name__ == "__main__":
    import sys

    main(sys.stdin)
