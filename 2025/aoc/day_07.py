"""AOC 2025 Day 7"""


def parse(stream) -> tuple[set[int], list[set[int]]]:
    beams = {stream.readline().index("S")}
    manifolds = [{i for i, char in enumerate(line) if char == "^"} for line in stream]
    return beams, manifolds


def solve1(beams: set[int], manifolds: list[set[int]]) -> int:
    total = 0
    for splitters in manifolds:
        if collisions := (beams & splitters):
            total += len(collisions)
            beams = beams - collisions
            beams.update({i + j for i in collisions for j in (-1, 1)})
    return total


def solve2(beams: set[int], manifolds: list[set[int]]) -> int:
    totals = {i: 1 for i in beams}
    for splitters in manifolds:
        if collisions := (beams & splitters):
            sources = [(i + j, totals.get(i, 0)) for i in collisions for j in (-1, 1)]
            beams = beams - collisions
            beams.update(set(i for i, _ in sources))
            totals = {i: totals.get(i, 0) + sum(c for j, c in sources if j == i) for i in beams}

    return sum(totals[i] for i in beams)


def main(stream):
    beams, manifolds = parse(stream)
    print("[1]:", solve1(beams, manifolds))
    print("[2]:", solve2(beams, manifolds))


if __name__ == "__main__":
    import sys

    main(sys.stdin)
