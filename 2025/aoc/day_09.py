"""AOC 2025 Day 9"""

type Point = tuple[int, int]
type Rect = tuple[Point, Point, Point, Point]
type Polygon = list[Point]


def parse(stream) -> Polygon:
    return [tuple(int(e) for e in line.strip().split(",", maxsplit=1)) for line in stream]  # type: ignore


def area(a: Point, b: Point) -> int:
    return (1 + abs(a[0] - b[0])) * (1 + abs(a[1] - b[1]))


def intersect(polygon: Polygon, rect: Rect) -> bool:
    x, y = tuple(zip(*rect))
    x_min, x_max = min(x), max(x)
    y_min, y_max = min(y), max(y)

    for i in range(len(polygon)):
        a = polygon[i]
        b = polygon[(i + 1) % len(polygon)]
        if (x_min < a[0] < x_max or x_min < b[0] < x_max) and min(a[1], b[1]) < y_max and max(a[1], b[1]) > y_min:
            return True
        if (y_min < a[1] < y_max or y_min < b[1] < y_max) and min(a[0], b[0]) < x_max and max(a[0], b[0]) > x_min:
            return True

    return False


def solve1(polygon: Polygon) -> int:
    result = 0
    for i in range(len(polygon)):
        for j in range(i + 1, len(polygon)):
            result = max(result, area(polygon[i], polygon[j]))

    return result


def solve2(polygon: Polygon) -> int:
    result = 0
    for i in range(len(polygon)):
        for j in range(i + 1, len(polygon)):
            a = polygon[i]
            b = polygon[j]
            e = (a[0], b[1])
            f = (b[0], a[1])
            r = (b, e, a, f)
            if not intersect(polygon, r):
                result = max(result, area(a, b))

    return result


def main(stream):
    polygon = parse(stream)
    print("[1]:", solve1(polygon))
    print("[2]:", solve2(polygon))


if __name__ == "__main__":
    import sys

    main(sys.stdin)
