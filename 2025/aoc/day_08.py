"""AOC 2025 Day 8"""

import math
import functools
import operator
from collections import Counter


def parse(stream) -> list[tuple[int, ...]]:
    return [tuple(int(e) for e in line.strip().split(",")) for line in stream]


def distance(a, b):
    return math.sqrt(sum(math.pow(i - j, 2) for i, j in zip(a, b)))


def visit(edges: list[set[int]], colors: list[int | None], i: int, color: int):
    if colors[i] == color:
        return
    colors[i] = color
    for j in edges[i]:
        visit(edges, colors, j, color)


def solve1(vertexes: list[tuple[int, ...]]) -> int:
    distances = []
    for i in range(len(vertexes)):
        for j in range(i + 1, len(vertexes)):
            a = vertexes[i]
            b = vertexes[j]
            distances.append((i, j, distance(a, b)))
    distances.sort(key=lambda e: e[-1])

    edges: list[set[int]] = [set() for _ in range(len(vertexes))]
    for i, j, _ in distances[:1_000]:
        edges[i].add(j)
        edges[j].add(i)

    colors: list[int | None] = [None] * len(vertexes)
    label = 1
    for i in range(len(vertexes)):
        if not edges[i]:
            continue
        color = colors[i]
        if color is None:
            visit(edges, colors, i, label)
            label += 1

    counter: Counter[int | None] = Counter()
    for i in range(len(vertexes)):
        counter[colors[i]] += 1

    return functools.reduce(operator.mul, (e[1] for e in counter.most_common(4)[1:]), 1)


def solve2(vertexes: list[tuple[int, ...]]) -> int:
    distances = []
    for i in range(len(vertexes)):
        for j in range(i + 1, len(vertexes)):
            a = vertexes[i]
            b = vertexes[j]
            distances.append((i, j, distance(a, b)))
    distances.sort(key=lambda e: e[-1])

    edges: list[set[int]] = [set() for _ in range(len(vertexes))]
    colors: list[int | None] = [None] * len(vertexes)

    for i, j, _ in distances:
        edges[i].add(j)
        edges[j].add(i)

        visit(edges, colors, i, 1)
        visit(edges, colors, j, 1)

        if all(e is not None for e in colors):
            return vertexes[i][0] * vertexes[j][0]

    return 0


def main(stream):
    vertexes = parse(stream)
    print("[1]:", solve1(vertexes))
    print("[2]:", solve2(vertexes))


if __name__ == "__main__":
    import sys

    main(sys.stdin)
