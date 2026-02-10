from io import StringIO
from aoc.day_07 import parse, solve1, solve2

EXAMPLE = (
    ".......S.......\n"
    "...............\n"
    ".......^.......\n"
    "...............\n"
    "......^.^......\n"
    "...............\n"
    ".....^.^.^.....\n"
    "...............\n"
    "....^.^...^....\n"
    "...............\n"
    "...^.^...^.^...\n"
    "...............\n"
    "..^...^.....^..\n"
    "...............\n"
    ".^.^.^.^.^...^.\n"
    "...............\n"
)


def test_solve1():
    result = solve1(*parse(StringIO(EXAMPLE)))
    assert result == 21


def test_solve2():
    result = solve2(*parse(StringIO(EXAMPLE)))
    assert result == 40
