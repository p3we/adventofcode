"""AOC 2025 Day 3"""


def parse(stream) -> list[str]:
    return [line.rstrip("\n") for line in stream]


def solve1(banks) -> int:
    total = 0
    for bank in banks:
        value = 0
        for i in range(0, len(bank)):
            for j in range(i + 1, len(bank)):
                value = max(value, int(f"{bank[i]}{bank[j]}"))
        total += value

    return total


def solve2(banks) -> int:
    total = 0
    for k, bank in enumerate(banks, start=1):
        value = 0
        n = 0
        for i in range(12, 0, -1):
            n = min(bank.index(max(bank[n : (1 - i)] if i > 1 else bank[n:]), n), len(bank) - i)
            e = int(bank[n : n + 1])
            value += e * 10 ** (i - 1)
            n += 1
        total += value

    return total


def main(stream):
    banks = parse(stream)
    print("[1]:", solve1(banks))
    print("[2]:", solve2(banks))


if __name__ == "__main__":
    import sys

    main(sys.stdin)
