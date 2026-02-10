from io import StringIO
from aoc.day_11 import parse, solve1, solve2

EXAMPLE1 = (
    "aaa: you hhh\n"
    "you: bbb ccc\n"
    "bbb: ddd eee\n"
    "ccc: ddd eee fff\n"
    "ddd: ggg\n"
    "eee: out\n"
    "fff: out\n"
    "ggg: out\n"
    "hhh: ccc fff iii\n"
    "iii: out\n"
)

EXAMPLE2 = (
    "svr: aaa bbb\n"
    "aaa: fft\n"
    "fft: ccc\n"
    "bbb: tty\n"
    "tty: ccc\n"
    "ccc: ddd eee\n"
    "ddd: hub\n"
    "hub: fff\n"
    "eee: dac\n"
    "dac: fff\n"
    "fff: ggg hhh\n"
    "ggg: out\n"
    "hhh: out\n"
)


def test_solve1():
    result = solve1(parse(StringIO(EXAMPLE1)))
    assert result == 5


def test_solve2():
    result = solve2(parse(StringIO(EXAMPLE2)))
    assert result == 2
