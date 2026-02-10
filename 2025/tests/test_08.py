from io import StringIO
from aoc.day_08 import parse, solve1, solve2

EXAMPLE = (
    "162,817,812\n"
    "57,618,57\n"
    "906,360,560\n"
    "592,479,940\n"
    "352,342,300\n"
    "466,668,158\n"
    "542,29,236\n"
    "431,825,988\n"
    "739,650,466\n"
    "52,470,668\n"
    "216,146,977\n"
    "819,987,18\n"
    "117,168,530\n"
    "805,96,715\n"
    "346,949,466\n"
    "970,615,88\n"
    "941,993,340\n"
    "862,61,35\n"
    "984,92,344\n"
    "425,690,689\n"
)


def test_solve1():
    result = solve1(parse(StringIO(EXAMPLE)))
    assert result == 1


def test_solve2():
    result = solve2(parse(StringIO(EXAMPLE)))
    assert result == 25272
