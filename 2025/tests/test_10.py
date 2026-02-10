from io import StringIO
from aoc.day_10 import parse, solve1, solve2, simplex

EXAMPLE = (
    "[.##.] (3) (1,3) (2) (2,3) (0,2) (0,1) {3,5,4,7}\n"
    "[...#.] (0,2,3,4) (2,3) (0,4) (0,1,2) (1,2,3,4) {7,5,12,7,2}\n"
    "[.###.#] (0,1,2,3,4) (0,3,4) (0,1,2,4,5) (1,2) {10,11,11,5,10,5}\n"
)


def test_solve1():
    result = solve1(parse(StringIO(EXAMPLE)))
    assert result == 7


def test_solve2():
    result = solve2(parse(StringIO(EXAMPLE)))
    assert result == 33


def test_simplex():
    coeff = [
        [0, 0, 0, 1, 0, 1, 1, 0, 0],
        [0, 0, 0, 1, 1, 1, 1, 1, 0],
        [0, 1, 0, 1, 0, 0, 0, 1, 0],
        [0, 1, 1, 1, 0, 1, 0, 1, 1],
        [1, 0, 0, 1, 0, 0, 0, 1, 0],
        [1, 1, 0, 0, 1, 1, 0, 1, 1],
        [1, 0, 1, 1, 1, 0, 1, 0, 1],
        [0, 0, 1, 0, 1, 0, 1, 1, 0],
    ]
    constraints = [31, 48, 17, 207, 17, 203, 231, 43]

    result, values = simplex(coeff, constraints)

    assert result == 238.5