from io import StringIO
from aoc.day_12 import parse, solve1

EXAMPLE = (
    "0:\n"
    "###\n"
    "##.\n"
    "##.\n"
    "\n"
    "1:\n"
    "###\n"
    "##.\n"
    ".##\n"
    "\n"
    "2:\n"
    ".##\n"
    "###\n"
    "##.\n"
    "\n"
    "3:\n"
    "##.\n"
    "###\n"
    "##.\n"
    "\n"
    "4:\n"
    "###\n"
    "#..\n"
    "###\n"
    "\n"
    "5:\n"
    "###\n"
    ".#.\n"
    "###\n"
    "\n"
    "4x4: 0 0 0 0 2 0\n"
    "12x5: 1 0 1 0 2 2\n"
    "12x5: 1 0 1 0 3 2\n"
)


def test_solve1():
    result = solve1(*parse(StringIO(EXAMPLE)))
    assert result == 2
