from io import StringIO
from aoc.day_02 import parse, solve1, solve2

EXAMPLE = (
    "11-22,95-115,998-1012,1188511880-1188511890,222220-222224,1698522-1698528,446443-446449,38593856-38593862,565653-565659,824824821-824824827,2121212118-2121212124\n"
)


def test_solve1():
    result = solve1(parse(StringIO(EXAMPLE)))
    assert result == 1227775554


def test_solve2():
    result = solve2(parse(StringIO(EXAMPLE)))
    assert result == 4174379265
