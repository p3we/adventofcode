"""AOC 2025 Day 10"""

import itertools
import math
from typing import cast

EPSILON = 1e-9

type Button = tuple[int, ...]
type Machine = tuple[int, tuple[Button, ...], tuple[int, ...]]


def parse(stream) -> list[Machine]:
    machines = []
    for line in stream:
        data = line.strip().split()
        lights: int = sum(2**i * int(e.count("#")) for i, e in enumerate(data[0][1:-1]))
        buttons = [tuple(int(i) for i in e[1:-1].split(",")) for e in data[1:-1]]
        joltages = [int(i) for i in data[-1][1:-1].split(",")]

        machines.append((lights, tuple(buttons), tuple(joltages)))

    return machines


def solve1(machines: list[Machine]) -> int:
    result = 0
    for lights, buttons, _ in machines:
        values = [sum(2 ** int(i) for i in button) for button in buttons]
        for i in range(100):
            found = False
            for sample in itertools.product(*([values] * (i + 1))):
                value = 0
                for button in sample:
                    value = value ^ button
                if value == lights:
                    found = True
                    result += i + 1
                    break
            if found:
                break

    return result


def simplex(
    coeff: list[list[int]], constraints: tuple[int, ...], *, big_m: int = 1_000_000
) -> tuple[int, tuple[int, ...]]:
    """Solve minimalization problem for sum of variables with equal constraints."""
    assert len(coeff) == len(constraints), "size of coeff and constrains don't match"
    m, n = len(coeff[0]), len(coeff)
    variables = [i for i in range(m, m + n)]
    basic = [-big_m] * len(constraints)
    tableau = [[-1 for _ in range(len(coeff[0]))] + [-big_m for _ in range(len(constraints))] + [0]]
    tableau.extend([coeff[i] + [int(j == i) for j in range(n)] + [constraints[i]] for i in range(n)])
    tableau.append(
        [
            sum(basic[j] * tableau[1 + j][i] for j in range(len(tableau) - 1)) - tableau[0][i]
            for i in range(len(tableau[0]))
        ]
    )

    while (largest_neg := min(tableau[-1][:-1])) < 0:
        i = tableau[-1].index(largest_neg)
        p = sorted((tableau[j][-1] / tableau[j][i], j) for j in range(1, len(tableau) - 1) if tableau[j][i] > 0)
        j = next((e[1] for e in p), -1)
        if j < 0:
            break
        pivot = tableau[j][i]
        basic[j - 1] = tableau[0][i]
        variables[j - 1] = i
        for c in range(len(tableau[j])):
            tableau[j][c] = cast(int, tableau[j][c] / pivot)
        for r in range(1, len(tableau) - 1):
            if r == j:
                continue
            change = -tableau[r][i]
            for c in range(len(tableau[r])):
                tableau[r][c] += change * tableau[j][c]
        for c in range(len(tableau[-1])):
            tableau[-1][c] = sum(basic[j] * tableau[1 + j][c] for j in range(len(tableau) - 2)) - tableau[0][c]

    values = [[button, tableau[1 + i][-1]] for i, button in enumerate(variables) if button < len(coeff[0])]
    results = tuple([next((e[1] for e in values if e[0] == i), 0) for i in range(m)])

    return (-tableau[-1][-1], results)


def is_feasible(coeff: list[list[int]], values: tuple[int, ...], constraints: tuple[int, ...]) -> bool:
    assert len(coeff) == len(constraints), "size of coeff and constrains don't match"
    results = tuple([sum(values[i] * coeff[j][i] for i in range(len(coeff[j]))) for j in range(len(coeff))])
    return all(abs(e[0] - e[1]) < EPSILON for e in zip(results, constraints))


def branch_and_bound(
    coeff: list[list[int]], constraints: tuple[int, ...], *, bound=math.inf
) -> tuple[int, tuple[int, ...]]:
    result, values = simplex(coeff, constraints)
    non_ints = sorted((e for e in enumerate(values) if abs(e[1] - round(e[1])) > EPSILON), key=lambda e: -e[1])
    if 0 < round(result) < bound and is_feasible(coeff, values, constraints):
        for pivot in non_ints:
            for branch in math.floor(pivot[1]), math.ceil(pivot[1]):
                coeff0 = [coeff[i] + [0] for i in range(len(coeff))]
                coeff0.append([int(i == pivot[0]) for i in range(len(coeff[0]) + 1)])
                constraints0 = tuple(list(constraints) + [branch])

                result0, values0 = branch_and_bound(coeff0, constraints0, bound=bound)
                is_integer = all(abs(e - round(e)) <= EPSILON for e in values0)

                if result0 > 0 and is_feasible(coeff0, values0, constraints0) and is_integer and result0 < bound:
                    result, values = result0, values0[: len(values)]
                    bound = result

        return round(result), values

    return -1, tuple()


def solve2(machines: list[Machine]):
    total = 0
    for _, buttons, joltages in machines:
        coeff = [[int(i in b) for b in buttons] for i in range(len(joltages))]
        result, values = branch_and_bound(coeff, joltages)
        assert result > 0, "no solution"
        total += result

    return total


def main(stream):
    machines = parse(stream)
    print("[1]:", solve1(machines))
    print("[2]:", solve2(machines))


if __name__ == "__main__":
    import sys

    main(sys.stdin)
