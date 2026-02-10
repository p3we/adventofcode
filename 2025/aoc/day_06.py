"""AOC 2025 Day 6"""

import re
import operator
import functools

pattern1 = re.compile(r"(?>(?P<number>\d+)\s*?)+")
pattern2 = re.compile(r"(?>(?P<op>[\*\+])\s*?)+")
operations = {"+": operator.add, "*": operator.mul}


def parse(stream) -> list[str]:
    return [line.rstrip("\n") for line in stream]


def solve1(data: list[str]) -> int:
    matrix: list[list[int]] = []
    operators: list[str] = []

    for line in data:
        if data := pattern2.findall(line):
            operators = data
            break
        data = pattern1.findall(line)
        matrix.append(list(map(lambda e: int(e), data)))

    result = matrix[0]
    for i in range(1, len(matrix)):
        for j in range(len(matrix[i])):
            op = operations[operators[j]]
            result[j] = op(result[j], matrix[i][j])

    return sum(result)


def solve2(data: list[str]) -> int:
    size = max(len(line) for line in data)
    total = 0
    results = []
    j = size

    while j > 0:
        value = ""
        for i in range(len(data) - 1):
            char = data[i][j - 1]
            if char.isdigit():
                value += char
        if value:
            results.append(int(value))
            char = data[-1][j - 1]
            if char in ("*", "+"):
                op = operations[char]
                total += functools.reduce(op, results[1:], results[0])
        else:
            results = []
        j -= 1

    return total


def main(stream):
    data = parse(stream)
    print("[1]:", solve1(data))
    print("[2]:", solve2(data))


if __name__ == "__main__":
    import sys

    main(sys.stdin)
