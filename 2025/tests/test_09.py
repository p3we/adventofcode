from io import StringIO
from aoc.day_09 import parse, solve1, solve2

EXAMPLE = (
    "7,1\n"
    "11,1\n"
    "11,7\n"
    "9,7\n"
    "9,5\n"
    "2,5\n"
    "2,3\n"
    "7,3\n"
)


def test_solve1():
    result = solve1(parse(StringIO(EXAMPLE)))
    assert result == 50


def test_solve2():
    result = solve2(parse(StringIO(EXAMPLE)))
    assert result == 24
