"""AOC 2025 Day 4"""


def parse(stream) -> list[list[str]]:
    return [list(line.rstrip("\n")) for line in stream]


def solve1(tiles: list[list[str]]) -> int:
    counter = 0
    h = len(tiles)
    for i in range(h):
        w = len(tiles[i])
        for j in range(w):
            value = 0
            for n in range(9):
                p1 = i + (1 - n % 3)
                p2 = j + (1 - n // 3)
                if 0 <= p1 < h and 0 <= p2 < w and tiles[p1][p2] == "@":
                    value += 1
            if tiles[i][j] == "@" and value < 5:
                counter += 1
    return counter


def solve2(tiles: list[list[str]]) -> int:
    total = 0
    h = len(tiles)
    while True:
        counter = 0
        for i in range(h):
            w = len(tiles[i])
            for j in range(w):
                value = 0
                for n in range(9):
                    p1 = i + (1 - n % 3)
                    p2 = j + (1 - n // 3)
                    if 0 <= p1 < h and 0 <= p2 < w and tiles[p1][p2] == "@":
                        value += 1
                if tiles[i][j] == "@" and value < 5:
                    tiles[i][j] = "x"
                    counter += 1
        total += counter
        if not counter:
            break
    return total


def main(stream):
    tiles = parse(stream)
    print("[1]:", solve1(tiles))
    print("[2]:", solve2(tiles))


if __name__ == "__main__":
    import sys

    main(sys.stdin)
