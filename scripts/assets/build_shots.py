#!/usr/bin/env python3
"""무기마다 다른 포탄의 모형과, 자기 모형이 없는 무기가 쓰는 감속과 건물 파괴의 포탄의 모형을 `crates/client/assets/models/shots`에 만듭니다.

사용법: python3 scripts/assets/build_shots.py

모형은 모두 이 스크립트가 공, 원뿔대, 판으로 만듭니다. 날아가는 쪽이 +X이고 가운데가 원점입니다.
`team` 재질은 게임이 쏜 진영의 색(화염 무기는 불의 색)을 입힙니다. 나머지 재질은 정해진 색입니다.
파일의 이름은 무기의 이름을 소문자로 바꾸고 글자와 숫자가 아닌 것을 `_`로 바꾼 것입니다.
"""

import math
from pathlib import Path

from mesh import pack

OUT = Path(__file__).resolve().parents[2] / "crates/client/assets/models/shots"
SIDES = 12
# 도형의 치수에 곱하는 배율입니다. 가장 긴 포탄도 작은 배보다 짧게 보이게 합니다.
SCALE = 0.7

# 재질의 이름과 색, 스스로 내는 빛입니다. `team`의 색은 게임이 바꿉니다.
MATERIALS = {
    "team": ((1.0, 1.0, 1.0), None),
    "iron": ((0.1, 0.1, 0.12), None),
    "brass": ((0.75, 0.55, 0.2), None),
    "wood": ((0.4, 0.26, 0.13), None),
    "clay": ((0.6, 0.33, 0.2), None),
    "ember": ((1.0, 0.55, 0.1), (1.0, 0.4, 0.05)),
    "glow": ((1.0, 0.95, 0.6), (1.0, 0.9, 0.4)),
    "stone": ((0.55, 0.53, 0.5), None),
}


def ball(material, r, at=(0.0, 0.0, 0.0), stretch=1.0):
    """공입니다. `stretch`는 X 방향으로 늘이는 배율입니다."""
    rows = SIDES // 2
    points, normals, faces = [], [], []
    for row in range(rows + 1):
        tilt = math.pi * row / rows
        for side in range(SIDES):
            turn = 2.0 * math.pi * side / SIDES
            n = (math.cos(tilt), math.sin(tilt) * math.cos(turn), math.sin(tilt) * math.sin(turn))
            points.append((at[0] + n[0] * r * stretch, at[1] + n[1] * r, at[2] + n[2] * r))
            length = math.hypot(n[0] / stretch, n[1], n[2])
            normals.append((n[0] / stretch / length, n[1] / length, n[2] / length))
    for row in range(rows):
        for side in range(SIDES):
            a, b = row * SIDES + side, row * SIDES + (side + 1) % SIDES
            faces += [(a, a + SIDES, b), (b, a + SIDES, b + SIDES)]
    return material, points, normals, faces


def tube(material, x0, r0, x1, r1, at=(0.0, 0.0)):
    """X축을 따라 놓인 원뿔대입니다. 반지름이 0인 끝은 뾰족합니다. `at`은 축의 (Y, Z) 자리입니다."""
    points, normals, faces = [], [], []
    slope = (r0 - r1) / (x1 - x0)
    for x, r in ((x0, r0), (x1, r1)):
        for side in range(SIDES):
            turn = 2.0 * math.pi * side / SIDES
            c, s = math.cos(turn), math.sin(turn)
            points.append((x, at[0] + c * r, at[1] + s * r))
            length = math.hypot(slope, 1.0)
            normals.append((slope / length, c / length, s / length))
    for side in range(SIDES):
        a, b = side, (side + 1) % SIDES
        faces += [(a, b, a + SIDES), (b, b + SIDES, a + SIDES)]
    # 양 끝의 뚜껑입니다.
    for x, r, facing in ((x0, r0, -1.0), (x1, r1, 1.0)):
        if r <= 0.0:
            continue
        middle = len(points)
        points.append((x, at[0], at[1]))
        normals.append((facing, 0.0, 0.0))
        for side in range(SIDES):
            turn = 2.0 * math.pi * side / SIDES
            points.append((x, at[0] + math.cos(turn) * r, at[1] + math.sin(turn) * r))
            normals.append((facing, 0.0, 0.0))
        for side in range(SIDES):
            a, b = middle + 1 + side, middle + 1 + (side + 1) % SIDES
            faces.append((middle, b, a) if facing > 0.0 else (middle, a, b))
    return material, points, normals, faces


def fins(material, x0, x1, reach, count=4):
    """축에서 바깥으로 뻗은 얇은 삼각 날개입니다. 앞쪽(x1)이 축에 붙고 뒤쪽(x0)이 `reach`까지 나옵니다."""
    points, normals, faces = [], [], []
    for index in range(count):
        turn = 2.0 * math.pi * index / count + math.pi / 4.0
        c, s = math.cos(turn), math.sin(turn)
        # 양쪽 면이 모두 보이게 면마다 꼭짓점을 따로 둡니다.
        for facing in (1.0, -1.0):
            base = len(points)
            points += [(x1, 0.0, 0.0), (x0, 0.0, 0.0), (x0, c * reach, s * reach)]
            normals += [(0.0, -s * facing, c * facing)] * 3
            faces.append((base, base + 1, base + 2) if facing > 0.0 else (base, base + 2, base + 1))
    return material, points, normals, faces


def band(x, r, width=0.03):
    """몸통을 두른 황동 띠입니다."""
    return tube("brass", x - width / 2, r, x + width / 2, r)


def flame(x, r, length):
    """뒤로 끌리는 불꽃입니다."""
    return [ball("ember", r, at=(x, 0.0, 0.0)), tube("ember", x - length, 0.0, x, r * 0.9)]


def shell(length, r):
    """뾰족한 긴 포탄입니다. 몸통은 진영의 색이고 머리는 쇠입니다."""
    half = length / 2
    return [
        tube("team", -half, r * 0.8, half - r * 2.0, r),
        tube("iron", half - r * 2.0, r, half, 0.0),
        band(-half + 0.05, r * 0.95),
    ]


def round_bomb(r, bands):
    """심지가 달린 둥근 폭탄입니다."""
    parts = [ball("iron", r), tube("brass", -0.03, r * 0.3, 0.03, r * 0.3, at=(r, 0.0)), ball("ember", r * 0.22, at=(0.0, r * 1.25, 0.0))]
    parts += [tube("team", x - 0.02, r * 1.02 * math.sqrt(1.0 - (x / r) ** 2), x + 0.02, r * 1.02 * math.sqrt(1.0 - (x / r) ** 2)) for x in bands]
    return parts


def bar_shot(r, reach):
    """막대로 이은 반쪽 포탄 두 개입니다. 돌면서 날아가서 돛을 찢습니다."""
    return [ball("team", r, at=(0.0, 0.0, reach)), ball("team", r, at=(0.0, 0.0, -reach)), tube("iron", -0.02, r * 0.35, 0.02, r * 0.35)] + [
        ball("iron", r * 0.35, at=(0.0, 0.0, z)) for z in (reach * 0.5, 0.0, -reach * 0.5)
    ]


def rock(r, band=True):
    """돌 포탄입니다. 진영의 색의 띠를 두릅니다."""
    parts = [ball("stone", r, stretch=1.15), ball("stone", r * 0.6, at=(-r * 0.5, r * 0.45, r * 0.2))]
    if band:
        parts.append(tube("team", -0.025, r * 1.03, 0.025, r * 1.03))
    return parts


def grapnel(prongs, size=1.0):
    """앞쪽에 발이 `prongs`개 달린 갈고리와, 뒤로 끌리는 줄입니다."""
    parts = [tube("iron", -0.2 * size, 0.03 * size, 0.18 * size, 0.03 * size), tube("wood", -0.6 * size, 0.012, -0.2 * size, 0.012)]
    parts.append(fins("team", 0.02 * size, 0.2 * size, 0.2 * size, prongs))
    return parts


# 무기의 이름과 모형을 이루는 도형들입니다.
SHOTS = {
    # 기본 포의 둥근 포탄입니다.
    "Deck Gun": [ball("team", 0.15)],
    # 작은 납 알입니다.
    "Swivel Gun": [ball("team", 0.08), ball("iron", 0.05, at=(-0.1, 0.0, 0.0))],
    # 멀리 날아가는 긴 포탄입니다.
    "Long Nine": shell(0.5, 0.085),
    # 나란히 날아가는 포탄 두 발입니다.
    "Twin Deck Guns": [ball("team", 0.13, at=(0.0, 0.0, 0.15)), ball("team", 0.13, at=(0.0, 0.0, -0.15))],
    # 사슬로 이은 작은 알 두 개입니다.
    "Chain Gun": [
        ball("team", 0.07, at=(0.13, 0.0, 0.0)),
        ball("team", 0.07, at=(-0.13, 0.0, 0.0)),
        tube("iron", -0.13, 0.02, 0.13, 0.02),
    ],
    # 띠를 두른 큰 포탄입니다.
    "Culverin": [ball("team", 0.17), band(0.0, 0.172, 0.05)],
    # 날개가 달린 가장 긴 포탄입니다.
    "Long Twelve": shell(0.62, 0.095) + [fins("brass", -0.31, -0.12, 0.15)],
    # 한 줄로 날아가는 포탄 세 발입니다.
    "Grand Battery": [ball("team", 0.14, at=(x, 0.0, 0.0)) for x in (0.26, 0.0, -0.26)] + [tube("iron", -0.26, 0.03, 0.26, 0.03)],
    # 산탄의 알 하나입니다. 게임이 세 개를 함께 그립니다.
    "Carronade": [ball("team", 0.13), ball("iron", 0.07, at=(-0.14, 0.05, 0.0))],
    # 포도송이처럼 묶인 알입니다.
    "Heavy Carronade": [ball("team", 0.1, at=at) for at in ((0.08, 0.0, 0.0), (-0.07, 0.08, 0.05), (-0.07, -0.08, 0.05), (-0.07, 0.0, -0.1))],
    # 불꽃을 끌며 날아가는 로켓입니다.
    "Rocket Rack": [
        tube("team", -0.2, 0.06, 0.16, 0.06),
        tube("iron", 0.16, 0.06, 0.32, 0.0),
        fins("wood", -0.24, -0.06, 0.12),
    ]
    + flame(-0.22, 0.05, 0.22),
    # 심지가 달린 둥근 폭탄입니다.
    "Mortar": round_bomb(0.16, [0.0]),
    # 띠를 두 줄 두른 큰 폭탄입니다.
    "Siege Mortar": round_bomb(0.2, [-0.09, 0.09]),
    # 불이 붙은 질그릇입니다. 그릇의 목에서 불꽃이 나옵니다.
    "Fire Pot": [
        ball("clay", 0.14),
        tube("clay", -0.04, 0.07, 0.04, 0.07, at=(0.14, 0.0)),
        ball("team", 0.09, at=(0.0, 0.24, 0.0)),
        ball("team", 0.05, at=(-0.06, 0.34, 0.0)),
    ],
    # 길게 끌리는 불덩이입니다.
    "Greek Fire": [ball("team", 0.14, at=(0.1, 0.0, 0.0), stretch=1.3), tube("team", -0.42, 0.0, 0.1, 0.13)] + flame(-0.2, 0.06, 0.28),
    # 값싼 포의 작은 포탄입니다.
    "Falconet": [ball("team", 0.1)],
    "Bar Shot": bar_shot(0.08, 0.13),
    "Sail Ripper": bar_shot(0.1, 0.17),
    "Mast Breaker": bar_shot(0.12, 0.2) + [tube("brass", -0.03, 0.06, 0.03, 0.06)],
    # 긴 포탄에 막대탄의 고리를 단 추격포의 포탄입니다.
    "Chase Gun": shell(0.44, 0.075) + [tube("iron", -0.02, 0.14, 0.02, 0.14)],
    "Perrier": rock(0.13),
    "Battering Gun": rock(0.16),
    "Wall Breaker": rock(0.2) + [tube("iron", 0.1, 0.19, 0.3, 0.0)],
    # 쇠 띠를 두른 중간 크기의 포탄입니다.
    "Saker": [ball("team", 0.15), tube("iron", -0.02, 0.153, 0.02, 0.153)],
    # 한꺼번에 날아가는 작은 알 여러 개입니다.
    "Volley Gun": [ball("team", 0.06, at=(x, y, z)) for x, y, z in ((0.14, 0.0, 0.0), (0.0, 0.06, 0.08), (0.0, -0.06, -0.08), (-0.14, 0.0, 0.05), (-0.14, 0.0, -0.05))],
    # 띠를 두 줄 두른 큰 포탄 두 발입니다.
    "Demi-Cannon": [ball("team", 0.15, at=(0.0, 0.0, z)) for z in (0.17, -0.17)] + [tube("brass", -0.025, 0.152, 0.025, 0.152, at=(0.0, z)) for z in (0.17, -0.17)],
    # 날개가 두 겹인 가장 긴 포탄입니다.
    "Long Eighteen": shell(0.72, 0.1) + [fins("brass", -0.36, -0.16, 0.16), fins("iron", -0.1, 0.06, 0.13)],
    # 큰 알의 묶음입니다.
    "Smasher": [ball("team", 0.12, at=at) for at in ((0.1, 0.0, 0.0), (-0.08, 0.1, 0.06), (-0.08, -0.1, 0.06), (-0.08, 0.0, -0.12))] + [ball("iron", 0.07, at=(-0.2, 0.0, 0.0))],
    # 로켓 두 발입니다.
    "Rocket Battery": [part for z in (0.1, -0.1) for part in (tube("team", -0.2, 0.05, 0.16, 0.05, at=(0.0, z)), tube("iron", 0.16, 0.05, 0.3, 0.0, at=(0.0, z)), tube("ember", -0.4, 0.0, -0.2, 0.045, at=(0.0, z)))],
    # 띠를 세 줄 두른 가장 큰 폭탄입니다.
    "Great Bombard": round_bomb(0.24, [-0.13, 0.0, 0.13]),
    # 불꽃을 길게 끄는 큰 불덩이입니다.
    "Inferno": [ball("team", 0.18, at=(0.12, 0.0, 0.0), stretch=1.3), tube("team", -0.5, 0.0, 0.12, 0.17)] + flame(-0.2, 0.09, 0.36) + [ball("ember", 0.07, at=(0.2, 0.0, 0.0))],
    # 빨갛게 달군 포탄입니다.
    "Hot Shot": [ball("ember", 0.13), tube("team", -0.34, 0.0, 0.0, 0.11)],
    # 납작해서 수면에서 튀는 포탄입니다. 튕기는 횟수가 많은 포의 것일수록 큽니다.
    "Skipping Shot": [ball("team", 0.12, stretch=1.5), tube("iron", -0.02, 0.123, 0.02, 0.123)],
    "Ricochet Gun": [ball("team", 0.15, stretch=1.5), tube("iron", -0.07, 0.14, -0.04, 0.147), tube("iron", 0.04, 0.147, 0.07, 0.14)],
    "Storm Battery": [ball("team", 0.19, stretch=1.5), tube("brass", -0.02, 0.193, 0.02, 0.193), fins("iron", -0.3, -0.1, 0.2)],
    # 빛을 내며 날아가는 신호탄입니다.
    "Signal Gun": [ball("glow", 0.1), tube("team", -0.3, 0.0, -0.02, 0.09)],
    "Beacon Gun": [ball("glow", 0.13), tube("team", -0.42, 0.0, -0.02, 0.12), tube("brass", -0.03, 0.135, 0.03, 0.135)],
    "Lighthouse Battery": [ball("glow", 0.17), tube("team", -0.55, 0.0, -0.02, 0.16), tube("brass", -0.03, 0.175, 0.03, 0.175), fins("brass", -0.3, -0.1, 0.2)],
    # 작은 포탄 두 발과 네 발입니다.
    "Twin Falconets": [ball("team", 0.09, at=(0.0, 0.0, z)) for z in (0.11, -0.11)],
    "Organ Gun": [ball("team", 0.09, at=(0.0, y, z)) for y in (0.1, -0.1) for z in (0.1, -0.1)],
    # 띠를 두른 큰 포탄 두 발과, 띠를 두 줄 두른 가장 큰 포탄입니다.
    "Basilisk": [ball("team", 0.16, at=(0.0, 0.0, z)) for z in (0.18, -0.18)] + [tube("iron", -0.02, 0.163, 0.02, 0.163, at=(0.0, z)) for z in (0.18, -0.18)],
    "Royal Cannon": [ball("team", 0.24), tube("brass", -0.11, 0.215, -0.07, 0.23), tube("brass", 0.07, 0.23, 0.11, 0.215)],
    # 로켓 세 발입니다.
    "Congreve Battery": [part for z in (0.18, 0.0, -0.18) for part in (tube("team", -0.22, 0.055, 0.18, 0.055, at=(0.0, z)), tube("brass", 0.18, 0.055, 0.34, 0.0, at=(0.0, z)), tube("ember", -0.44, 0.0, -0.22, 0.05, at=(0.0, z)))],
    # 구멍에서 불꽃이 나오는 소이탄입니다.
    "Carcass": [ball("iron", 0.17)] + [ball("ember", 0.06, at=at) for at in ((0.0, 0.16, 0.0), (0.0, -0.05, 0.16), (0.0, -0.05, -0.16))] + [tube("team", -0.4, 0.0, -0.1, 0.12)],
    # 넓게 퍼지는 작은 알입니다.
    "Blunderbuss": [ball("team", 0.06, at=at) for at in ((0.08, 0.0, 0.0), (-0.05, 0.08, 0.0), (-0.05, -0.05, 0.07), (-0.05, -0.05, -0.07))],
    # 심지가 달린 큰 돌입니다.
    "Stone Mortar": rock(0.18) + [tube("wood", -0.02, 0.03, 0.02, 0.03, at=(0.2, 0.0))],
    # 납작한 알의 묶음입니다.
    "Hail Shot": [ball("team", 0.1, at=at, stretch=1.4) for at in ((0.12, 0.0, 0.0), (-0.1, 0.0, 0.13), (-0.1, 0.0, -0.13))],
    # 줄을 끌며 날아가는 갈고리입니다. 갈고리의 발이 많을수록 값이 높은 포의 것입니다.
    "Grapnel Gun": grapnel(2),
    "Boarding Gun": grapnel(3),
    "Corsair Battery": grapnel(4, 1.25),
    # 불꽃을 길게 끄는 로켓입니다.
    "Fire Rockets": [tube("team", -0.2, 0.06, 0.16, 0.06), tube("ember", 0.16, 0.06, 0.32, 0.0), fins("wood", -0.24, -0.06, 0.12)] + flame(-0.22, 0.07, 0.4),
    # 작은 알 세 개입니다.
    "Pepperbox": [ball("team", 0.06, at=(x, 0.0, 0.0)) for x in (0.14, 0.0, -0.14)],
    # 납작한 머리의 긴 포탄입니다.
    "Skimming Shot": [tube("team", -0.24, 0.07, 0.1, 0.085), ball("iron", 0.1, at=(0.14, 0.0, 0.0), stretch=1.5), fins("brass", -0.26, -0.1, 0.13)],
    # 불이 붙은 작은 알입니다.
    "Flame Swivel": [ball("ember", 0.07), tube("team", -0.22, 0.0, 0.0, 0.06)],
    # 모난 쇳조각입니다.
    "Scrap Shot": [ball("iron", 0.06, at=at, stretch=1.6) for at in ((0.07, 0.03, 0.0), (-0.06, -0.03, 0.05))] + [ball("team", 0.045, at=(-0.02, 0.05, -0.06))],
    # 날개가 달린 폭탄입니다.
    "Rocket Mortar": round_bomb(0.17, [0.0]) + [fins("wood", -0.36, -0.1, 0.16), tube("ember", -0.44, 0.0, -0.17, 0.06)],
    # 띠를 두른 큰 포탄 두 발입니다.
    "Demi-Culverin": [ball("team", 0.15, at=(x, 0.0, 0.0)) for x in (0.17, -0.17)] + [band(x, 0.152, 0.04) for x in (0.17, -0.17)],
    # 띠를 두른 작은 포탄입니다.
    "Minion": [ball("team", 0.12), tube("brass", -0.015, 0.123, 0.015, 0.123)],
    # 발이 넓은 짧은 갈고리입니다.
    "Boarding Carronade": [tube("iron", -0.1, 0.04, 0.14, 0.04), tube("wood", -0.4, 0.012, -0.1, 0.012), fins("team", -0.04, 0.16, 0.24, 3)],
    # 큰 막대탄입니다.
    "Dismaster": bar_shot(0.11, 0.19) + [tube("iron", -0.03, 0.05, 0.03, 0.05)],
    # 쇠 띠를 두 줄 두른 돌 포탄입니다.
    "Breaching Culverin": rock(0.16) + [tube("iron", x - 0.015, 0.165, x + 0.015, 0.165) for x in (-0.07, 0.07)],
}


# 공격 방식의 이름과, 자기 모형이 없는 무기가 쓰는 그 방식의 포탄입니다.
KINDS = {
    "snare": bar_shot(0.08, 0.13),
    "breach": rock(0.13),
}


def file_name(weapon):
    return "".join(letter if letter.isalnum() else "_" for letter in weapon.lower())


def build(parts):
    return pack(parts, MATERIALS, "warship build_shots.py", lambda point: tuple(value * SCALE for value in point))


def main():
    OUT.mkdir(parents=True, exist_ok=True)
    for weapon, parts in [*SHOTS.items(), *KINDS.items()]:
        target = OUT / f"{file_name(weapon)}.glb"
        target.write_bytes(build(parts))
        print(target.relative_to(OUT.parents[1]))


if __name__ == "__main__":
    main()
