from io import StringIO
from aoc.day_06 import parse, solve1, solve2

EXAMPLE = (
    "123 328  51 64 \n"
    " 45 64  387 23 \n"
    "  6 98  215 314\n"
    "*   +   *   +  \n"
)


def test_solve1():
    result = solve1(parse(StringIO(EXAMPLE)))
    assert result == 4277556


def test_solve2():
    result = solve2(parse(StringIO(EXAMPLE)))
    assert result == 3263827
