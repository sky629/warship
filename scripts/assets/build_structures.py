#!/usr/bin/env python3
"""건물의 모형을 `crates/client/assets/models/structures`에 만듭니다.

사용법: python3 scripts/assets/build_structures.py

모형은 모두 이 스크립트가 만듭니다. 가운데가 원점이고, 바닥이 Y = 0이며, 정해진 크기입니다.
지붕과 깃발은 `team` 재질이어서 게임이 진영의 색을 입힙니다. 나머지 재질은 정해진 색입니다.
"""

import math
from pathlib import Path

from mesh import box, flat, pack, quad, rod, two_sided

OUT = Path(__file__).resolve().parents[2] / "crates/client/assets/models/structures"

MATERIALS = {
    "team": ((1.0, 1.0, 1.0), None),
    "stone": ((0.66, 0.64, 0.6), None),
    "shade": ((0.47, 0.46, 0.44), None),
    "wood": ((0.5, 0.34, 0.19), None),
    "plank": ((0.76, 0.62, 0.4), None),
    "dark": ((0.16, 0.13, 0.12), None),
    "canvas": ((0.88, 0.83, 0.7), None),
    "lamp": ((1.0, 0.8, 0.3), (0.9, 0.6, 0.1)),
}


def flag(x, y, z, size=0.3):
    """깃대와 깃발입니다. 깃대의 바닥이 (x, y, z)입니다."""
    top = y + size * 2.2
    pole = rod("dark", (x, y, z), (x, top, z), size * 0.05)
    banner = two_sided(flat("team", quad((x, top, z), (x + size, top - size * 0.1, z), (x + size, top - size * 0.6, z), (x, top - size * 0.7, z))))
    return [pole, banner]


def turret(x, z, radius, height, roof=True):
    """둥근 탑입니다. 위에 총안이 있고, `roof`이면 진영의 색의 뾰족한 지붕이 있습니다."""
    parts = [
        rod("stone", (x, 0.0, z), (x, height, z), radius * 1.12, radius, sides=10),
        rod("shade", (x, height, z), (x, height + radius * 0.35, z), radius * 1.18, radius * 1.18, sides=10),
    ]
    for index in range(6):
        turn = 2.0 * math.pi * index / 6
        cx, cz = x + math.cos(turn) * radius * 1.02, z + math.sin(turn) * radius * 1.02
        size = radius * 0.2
        parts.append(box("stone", (cx - size, height + radius * 0.35, cz - size), (cx + size, height + radius * 0.62, cz + size)))
    # 문과 창입니다.
    parts.append(box("dark", (x + radius * 0.98, height * 0.45, z - radius * 0.14), (x + radius * 1.1, height * 0.62, z + radius * 0.14)))
    if roof:
        parts.append(two_sided(rod("team", (x, height + radius * 0.35, z), (x, height + radius * 1.9, z), radius * 0.86, 0.004, sides=10)))
    return parts


def gable(material, x0, x1, z0, z1, y0, y1):
    """X 방향으로 용마루가 놓인 맞배지붕입니다."""
    middle = (z0 + z1) / 2
    a, b, c, d = (x0, y0, z0), (x1, y0, z0), (x1, y0, z1), (x0, y0, z1)
    e, f = (x0, y1, middle), (x1, y1, middle)
    return two_sided(flat(material, quad(a, b, f, e) + quad(d, e, f, c) + [(a, e, d), (b, c, f)]))


def dock(half_x, half_z, height=0.22):
    """말뚝 위의 나무 선창입니다."""
    parts = [box("plank", (-half_x, height * 0.7, -half_z), (half_x, height, half_z))]
    for x in (-half_x * 0.85, 0.0, half_x * 0.85):
        for z in (-half_z * 0.85, half_z * 0.85):
            parts.append(rod("wood", (x, 0.0, z), (x, height * 1.5, z), 0.045))
    return parts


def tower():
    """라인을 지키는 포탑입니다."""
    parts = turret(0.0, 0.0, 0.34, 1.0)
    parts += [rod("dark", (0.0, 0.7, 0.0), (0.56, 0.78, 0.0), 0.07, 0.06, sides=8)]
    parts += flag(0.0, 1.62, 0.0, 0.26)
    parts.append(rod("shade", (0.0, 0.0, 0.0), (0.0, 0.1, 0.0), 0.5, 0.46, sides=10))
    return parts


def harbor():
    """NPC 배가 나오는 항구입니다. 선창 위에 창고와 기중기가 있습니다."""
    parts = dock(1.0, 0.8)
    parts.append(box("stone", (-0.8, 0.22, -0.55), (0.15, 0.75, 0.45)))
    parts.append(gable("team", -0.86, 0.21, -0.62, 0.52, 0.75, 1.12))
    parts.append(box("dark", (0.15, 0.22, -0.2), (0.17, 0.55, 0.1)))
    # 기중기입니다.
    parts.append(rod("wood", (0.6, 0.22, 0.4), (0.6, 1.0, 0.4), 0.04))
    parts.append(rod("wood", (0.6, 0.95, 0.4), (0.98, 1.2, 0.1), 0.03))
    parts.append(rod("dark", (0.98, 1.2, 0.1), (0.98, 0.7, 0.1), 0.01))
    parts.append(box("wood", (0.9, 0.56, 0.02), (1.06, 0.7, 0.18)))
    parts += [box("wood", (0.45, 0.22, -0.6), (0.65, 0.4, -0.4)), box("canvas", (0.68, 0.22, -0.55), (0.84, 0.36, -0.39))]
    parts += flag(-0.3, 1.1, -0.05, 0.3)
    return parts


def base():
    """본진의 요새입니다. 성벽의 네 모서리에 탑이 있고 가운데에 높은 본채가 있습니다."""
    parts = []
    reach, wall = 0.85, 0.5
    for x in (-reach, reach):
        for z in (-reach, reach):
            parts += turret(x, z, 0.24, 0.8)
    for sign in (-1.0, 1.0):
        parts.append(box("stone", (-reach, 0.0, sign * reach - 0.08), (reach, wall, sign * reach + 0.08)))
        parts.append(box("stone", (sign * reach - 0.08, 0.0, -reach), (sign * reach + 0.08, wall, reach)))
        # 성벽 위의 총안입니다.
        for index in range(4):
            at = -0.5 + index * 0.33
            parts.append(box("shade", (at - 0.07, wall, sign * reach - 0.1), (at + 0.07, wall + 0.1, sign * reach + 0.1)))
            parts.append(box("shade", (sign * reach - 0.1, wall, at - 0.07), (sign * reach + 0.1, wall + 0.1, at + 0.07)))
    parts.append(box("dark", (reach + 0.07, 0.0, -0.16), (reach + 0.1, 0.36, 0.16)))
    # 본채입니다.
    parts.append(box("stone", (-0.42, 0.0, -0.42), (0.42, 1.1, 0.42)))
    parts.append(box("shade", (-0.47, 1.1, -0.47), (0.47, 1.2, 0.47)))
    parts += turret(0.0, 0.0, 0.26, 1.75)
    parts += flag(0.0, 2.3, 0.0, 0.4)
    return parts


def port():
    """교역항입니다. 선창 위에 천막을 친 가게와 등대가 있습니다."""
    parts = dock(0.8, 0.7)
    parts.append(box("wood", (-0.6, 0.22, -0.4), (0.1, 0.5, 0.3)))
    # 가게의 천막입니다.
    for x in (-0.66, 0.16):
        for z in (-0.46, 0.36):
            parts.append(rod("wood", (x, 0.22, z), (x, 0.8, z), 0.02))
    parts.append(gable("team", -0.7, 0.2, -0.5, 0.4, 0.8, 0.98))
    parts += [box("canvas", (-0.5, 0.5, -0.3), (-0.3, 0.6, -0.1)), box("plank", (-0.2, 0.5, 0.0), (0.0, 0.62, 0.2))]
    # 등대입니다.
    parts.append(rod("canvas", (0.5, 0.22, 0.3), (0.5, 1.15, 0.3), 0.16, 0.1, sides=8))
    parts.append(rod("shade", (0.5, 1.15, 0.3), (0.5, 1.2, 0.3), 0.15, 0.15, sides=8))
    parts.append(rod("lamp", (0.5, 1.2, 0.3), (0.5, 1.36, 0.3), 0.08, 0.08, sides=8))
    parts.append(two_sided(rod("team", (0.5, 1.36, 0.3), (0.5, 1.56, 0.3), 0.14, 0.004, sides=8)))
    return parts


# 파일의 이름, 모형을 만드는 함수, X 방향의 크기입니다.
STRUCTURES = [("tower", tower, 1.0), ("harbor", harbor, 2.0), ("base", base, 2.4), ("port", port, 1.6)]


def place(parts, size):
    """X 방향의 크기를 `size`로 맞추고 가운데를 원점에 놓습니다."""
    xs = [point[0] for part in parts for point in part[1]]
    zs = [point[2] for part in parts for point in part[1]]
    scale = size / (max(xs) - min(xs))
    middle = ((max(xs) + min(xs)) / 2, (max(zs) + min(zs)) / 2)
    return lambda point: ((point[0] - middle[0]) * scale, point[1] * scale, (point[2] - middle[1]) * scale)


def main():
    OUT.mkdir(parents=True, exist_ok=True)
    for name, make, size in STRUCTURES:
        parts = make()
        target = OUT / f"{name}.glb"
        target.write_bytes(pack(parts, MATERIALS, "warship build_structures.py", place(parts, size)))
        print(target.relative_to(OUT.parents[1]))


if __name__ == "__main__":
    main()
