from io import StringIO
from aoc.day_01 import parse, solve1, solve2

EXAMPLE = (
    "L68\n"
    "L30\n"
    "R48\n"
    "L5\n"
    "R60\n"
    "L55\n"
    "L1\n"
    "L99\n"
    "R14\n"
    "L82\n"
)


def test_solve1():
    result = solve1(parse(StringIO(EXAMPLE)))
    assert result == 3


def test_solve2():
    result = solve2(parse(StringIO(EXAMPLE)))
    assert result == 6
