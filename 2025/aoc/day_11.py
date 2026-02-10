"""AOC 2025 Day 11"""

from collections import Counter

NODES = {"fft": 1, "dac": 2}


def parse(stream) -> dict[str, list[str]]:
    graph = {}
    for line in stream:
        head, tail = line.strip().split(":")
        graph[head.strip()] = tail.strip().split(" ")

    return graph


def solve(graph: dict[str, list[str]], start: str, end: str, acc: list, memo: dict):
    if start in memo:
        return memo[start]
    if not acc:
        acc = [start]

    result: Counter[int] = Counter()
    for link in graph.get(start, []):
        if link in acc:
            raise ValueError("cycle")
        path = acc + [link]
        if link == end:
            result[0] += 1
            continue
        value = solve(graph, link, end, path, memo)
        result.update(value)

    if start in NODES:
        temp: Counter[int] = Counter()
        for i, count in result.items():
            temp[NODES[start] | i] += count
        result = temp

    memo[start] = result

    return result


def solve1(graph: dict[str, list[str]]) -> int:
    result = solve(graph, "you", "out", list(), dict())
    print(result)
    return result[0]


def solve2(graph: dict[str, list[str]]) -> int:
    result = solve(graph, "svr", "out", list(), dict())
    return result[3]


def main(stream):
    graph = parse(stream)
    print("[1]:", solve1(graph))
    print("[2]:", solve2(graph))


if __name__ == "__main__":
    import sys

    main(sys.stdin)
