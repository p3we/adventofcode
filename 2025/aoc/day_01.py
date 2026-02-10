"""AOC 2025 Day 1"""

from operator import add, sub

ops = {"L": sub, "R": add}


def parse(stream) -> list[tuple[str, int]]:
    return [(line[:1], int(line[1:-1])) for line in stream]


def solve1(actions: list[tuple[str, int]]):
    value = 50
    zeros = 0
    for direction, rotations in actions:
        value = ops[direction](value, rotations) % 100
        if value == 0:
            zeros += 1

    return zeros


def solve2(actions: list[tuple[str, int]]):
    value = 50
    zeros = 0
    for direction, rotations in actions:
        op = ops[direction]
        zeros += (op(0, value) % 100 + rotations) // 100
        value = op(value, rotations) % 100

    return zeros


def main(stream):
    actions = parse(stream)
    print("[1]:", solve1(actions))
    print("[2]:", solve2(actions))


if __name__ == "__main__":
    import sys

    main(sys.stdin)
