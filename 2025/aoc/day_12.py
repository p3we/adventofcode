"""AOC 2025 Day 12"""

import itertools

type Shape = tuple[tuple[int, ...], ...]
type Region = tuple[tuple[int, ...], tuple[int, ...]]
type Pixmap = list[list[int]]


def parse_shape(f) -> Shape:
    pixmap = []
    for line in f:
        data = line.strip()
        if not data:
            break
        pixmap.append(tuple(int(e == "#") for e in data))
    return tuple(pixmap)


def parse(stream) -> tuple[list[Shape], list[Region]]:
    shapes: list[Shape] = []
    regions: list[Region] = []

    for line in stream:
        data = line.strip()
        head, tail = data.split(":")
        if tail:
            size = tuple(int(e) for e in head.split("x"))
            quantities = tuple(int(e) for e in tail.strip().split())
            regions.append((size, quantities))
        else:
            assert int(head) == len(shapes), "invalid index of shape"
            shapes.append(parse_shape(stream))

    return shapes, regions


def fit(pixmap: Pixmap, shape: Shape, i: int, j: int) -> Pixmap | None:
    width = len(shape[0])
    height = len(shape)
    if height + j > len(pixmap):
        return None
    if width + i > len(pixmap[0]):
        return None
    for n in range(width * height):
        x = n % width
        y = n // width
        if shape[y][x] == 0:
            continue
        if shape[y][x] == pixmap[j + y][i + x]:
            return None
    result = [list(e) for e in pixmap]
    for n in range(width * height):
        x = n % width
        y = n // width
        result[j + y][i + x] = shape[y][x]
    return result


def flip(shape: Shape) -> Shape:
    width = len(shape[0])
    height = len(shape)
    other = [[0] * width for _ in range(height)]
    for i, j in itertools.product(range(width), range(height)):
        other[height - j - 1][width - i - 1] = shape[j][i]
    return tuple(tuple(row) for row in other)


def rotate(shape: Shape) -> Shape:
    width = len(shape[0])
    height = len(shape)
    other = [[0] * height for _ in range(width)]
    for i, j in itertools.product(range(width), range(height)):
        other[i][j] = shape[j][i]
    return tuple(tuple(row) for row in other)


def solve(shapes: list[tuple[Shape, Shape, Shape, Shape]], quantities: tuple[int, ...], pixmap: Pixmap, memo) -> int:
    key = (str(pixmap), quantities)
    if key in memo:
        return memo[key]

    if not any(quantities):
        return True

    result = False

    for i in range(len(quantities)):
        if quantities[i] <= 0:
            continue
        counters = tuple(n - int(j == i) for j, n in enumerate(quantities))
        for x, y in itertools.product(range(0, len(pixmap[0])), range(0, len(pixmap))):
            for shape in shapes[i]:
                pixels = fit(pixmap, shape, x, y)
                if pixels is None:
                    continue
                if solve(shapes, counters, pixels, memo):
                    result = True
                    break
            if result:
                break
        break

    memo[key] = result

    return result


def solve1(shapes: list[Shape], regions: list[Region]):
    result = 0

    areas = [sum(int(px == 1) for px in itertools.chain.from_iterable(shape)) for shape in shapes]
    shape_variants = [(shape, rotate(shape), flip(shape), flip(rotate(shape))) for shape in shapes]

    for size, quantities in regions:
        region_area = size[0] * size[1]
        shape_area = sum(quantity * area for area, quantity in zip(areas, quantities))
        if region_area < shape_area:
            continue

        pixmap = [[0] * size[0] for _ in range(size[1])]
        if solve(shape_variants, quantities, pixmap, {}):
            result += 1

    return result


def main(stream):
    shapes, regions = parse(stream)
    print("[1]:", solve1(shapes, regions))


if __name__ == "__main__":
    import sys

    main(sys.stdin)
