from io import StringIO
from aoc.day_05 import parse, solve1, solve2

EXAMPLE = (
    "3-5\n"
    "10-14\n"
    "16-20\n"
    "12-18\n"
    "\n"
    "1\n"
    "5\n"
    "8\n"
    "11\n"
    "17\n"
    "32\n"
)


def test_solve1():
    result = solve1(*parse(StringIO(EXAMPLE)))
    assert result == 3


def test_solve2():
    result = solve2(*parse(StringIO(EXAMPLE)))
    assert result == 14
