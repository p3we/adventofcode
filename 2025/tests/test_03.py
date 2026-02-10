from io import StringIO
from aoc.day_03 import parse, solve1, solve2

EXAMPLE = (
    "987654321111111\n"
    "811111111111119\n"
    "234234234234278\n"
    "818181911112111\n"
)


def test_solve1():
    result = solve1(parse(StringIO(EXAMPLE)))
    assert result == 357


def test_solve2():
    result = solve2(parse(StringIO(EXAMPLE)))
    assert result == 3121910778619
