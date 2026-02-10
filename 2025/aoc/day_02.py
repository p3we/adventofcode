"""AOC 2025 Day 2"""

import re
import math


def parse(stream) -> list[tuple[int, ...]]:
    return [tuple(map(int, line.split("-"))) for line in stream.readline().split(",")]


def solve1(ranges: list[tuple[int, int]]):
    result = 0
    for begin, end in ranges:
        for i in range(begin, end + 1):
            value = str(i)
            if any(re.fullmatch(f"(?:{value[:j+1]}){{2}}", value) for j in range(math.ceil(len(value) / 2))):
                result += i
    return result


def solve2(ranges: list[tuple[int, int]]):
    result = 0
    for begin, end in ranges:
        for i in range(begin, end + 1):
            value = str(i)
            if any(re.fullmatch(f"(?:{value[:j+1]}){{2,}}", value) for j in range(math.ceil(len(value) / 2))):
                result += i
    return result


def main(stream):
    ranges = parse(stream)
    print("[1]:", solve1(ranges))
    print("[2]:", solve2(ranges))


if __name__ == "__main__":
    import sys

    main(sys.stdin)
