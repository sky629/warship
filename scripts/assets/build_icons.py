#!/usr/bin/env python3
"""아이콘을 `crates/client/assets/icons`에 만듭니다. ffmpeg가 필요합니다.

사용법: python3 scripts/assets/build_icons.py [<Board Game Icons를 푼 폴더> <Game Icons를 푼 폴더>]

폴더를 주지 않으면 이 스크립트가 그리는 그림 문자만 쓰는 아이콘을 만듭니다.

아이콘은 종류의 색의 둥근 네모 위에 밝은 그림 문자를 놓은 것입니다. 대포, 배, 포탄 같은 그림 문자는 이 스크립트가 그리고,
나머지는 Kenney의 Board Game Icons와 Game Icons(CC0)의 그림 문자를 가져옵니다.
"""

import math
import sys
from pathlib import Path

from raster import Canvas, box, capsule, circle, mask_of, minus, moved, polygon, scaled, union

OUT = Path(__file__).resolve().parents[2] / "crates/client/assets/icons"
SIZE = 96
INK = (0.97, 0.94, 0.86)
SHADOW = (0.0, 0.0, 0.0)

# 종류마다의 바탕색입니다. 아이콘이 없을 때의 칸의 색과 같습니다.
TILES = {
    "weapons": (0.55, 0.25, 0.2),
    "gear": (0.2, 0.4, 0.5),
    "supplies": (0.25, 0.5, 0.3),
    "hulls": (0.35, 0.3, 0.55),
    "skills": (0.55, 0.45, 0.15),
    "trades": (0.5, 0.35, 0.2),
    "hire": (0.4, 0.4, 0.45),
}


def cannon(length, girth, at=0.5, tilt=14.0):
    """왼쪽 아래에서 오른쪽 위를 향하는 포신입니다. 가운데의 세로 자리가 `at`입니다."""
    c, s = math.cos(math.radians(tilt)), math.sin(math.radians(tilt))
    ax, ay = 0.5 - c * length / 2, at + s * length / 2
    bx, by = 0.5 + c * length / 2, at - s * length / 2
    barrel = capsule(ax, ay, bx, by, girth / 2, girth * 0.36)
    muzzle = capsule(bx - c * 0.03, by + s * 0.03, bx, by, girth * 0.5)
    knob = circle(ax - c * girth * 0.55, ay + s * girth * 0.55, girth * 0.24)
    return union(barrel, muzzle, knob)


def carriage(at=0.5):
    wheel = minus(circle(0.36, at + 0.2, 0.13), circle(0.36, at + 0.2, 0.045))
    return union(wheel, box(0.47, at + 0.13, 0.2, 0.035, 0.02, -8.0))


def gun(length, girth, count=1):
    """포신 `count`개를 위아래로 놓고 포가 하나를 붙입니다."""
    gap = girth * 1.25
    tops = [0.44 - gap * (count - 1) / 2 + gap * index for index in range(count)]
    return scaled(union(*[cannon(length, girth, top) for top in tops], carriage(tops[-1])), 0.8)


def swivel(count=1):
    """받침대 위의 가는 포신입니다."""
    gap = 0.11
    tops = [0.38 - gap * (count - 1) / 2 + gap * index for index in range(count)]
    post = union(capsule(0.5, tops[-1] + 0.05, 0.5, 0.8, 0.035), box(0.5, 0.82, 0.16, 0.035, 0.02))
    return scaled(union(*[cannon(0.6, 0.085, top, 10.0) for top in tops], post), 0.86)


def mortar(size):
    """위를 향하는 짧고 굵은 포신과 받침입니다."""
    barrel = capsule(0.42, 0.66, 0.42 + 0.2 * size, 0.66 - 0.3 * size, 0.13 * size, 0.11 * size)
    return union(barrel, box(0.45, 0.8, 0.27, 0.05, 0.03))


def bomb(cx, cy, r):
    fuse = capsule(cx + r * 0.6, cy - r * 0.75, cx + r * 1.15, cy - r * 1.35, r * 0.13)
    return union(circle(cx, cy, r), fuse, circle(cx + r * 1.2, cy - r * 1.45, r * 0.2))


def pellets(cx, cy, r):
    return union(circle(cx, cy - r * 1.1, r), circle(cx - r * 1.2, cy + r * 0.9, r), circle(cx + r * 1.2, cy + r * 0.9, r))


def rocket(cx, cy, length):
    c = s = math.sqrt(0.5)
    ax, ay, bx, by = cx - c * length / 2, cy + s * length / 2, cx + c * length / 2, cy - s * length / 2
    tip = polygon([(bx + c * 0.1, by - s * 0.1), (bx - s * 0.06, by - c * 0.06), (bx + s * 0.06, by + c * 0.06)])
    fins = polygon([(ax - s * 0.09, ay - c * 0.09), (ax + s * 0.09, ay + c * 0.09), (ax + c * 0.1, ay - s * 0.1)])
    return union(capsule(ax, ay, bx, by, 0.04), tip, fins)


def chain_shot():
    links = [circle(0.36 + 0.07 * index, 0.6 - 0.05 * index, 0.028) for index in range(5)]
    return union(circle(0.26, 0.68, 0.13), circle(0.74, 0.34, 0.13), *links)


def flame(cx=0.5, cy=0.56, size=1.0):
    """불꽃입니다."""
    r = 0.2 * size
    tip = polygon([(cx - r * 0.86, cy - r * 0.5), (cx + r * 0.86, cy - r * 0.5), (cx + r * 0.2, cy - r * 2.3)])
    return minus(union(circle(cx, cy, r), tip), circle(cx, cy + r * 0.25, r * 0.42))


def bar(cx, cy, size=1.0):
    """막대로 이은 포탄 두 개입니다."""
    reach = 0.1 * size
    return union(circle(cx - reach, cy + reach, 0.055 * size), circle(cx + reach, cy - reach, 0.055 * size), capsule(cx - reach, cy + reach, cx + reach, cy - reach, 0.02 * size))


def stone(cx, cy, r):
    """모난 돌 포탄입니다."""
    turns = [(0.0, 1.0), (0.9, 0.85), (1.9, 1.05), (2.9, 0.8), (3.8, 1.0), (4.8, 0.9), (5.6, 0.8)]
    return polygon([(cx + math.cos(turn) * r * reach, cy + math.sin(turn) * r * reach) for turn, reach in turns])


def hops(cx, cy, size=1.0):
    """수면에서 튀는 포탄의 자리입니다. 점이 갈수록 작아집니다."""
    return union(*[circle(cx + (index - 1) * 0.11 * size, cy - (index % 2) * 0.07 * size, (0.05 - 0.012 * index) * size) for index in range(3)])


def flare(cx, cy, r):
    """빛을 내는 신호탄입니다."""
    rays = [capsule(cx + math.cos(turn) * r * 1.5, cy + math.sin(turn) * r * 1.5, cx + math.cos(turn) * r * 2.3, cy + math.sin(turn) * r * 2.3, r * 0.22) for turn in [index * math.pi / 3 for index in range(6)]]
    return union(circle(cx, cy, r), *rays)


def hook(cx, cy, size=1.0):
    """줄을 매는 고리가 달린 갈고리입니다."""
    r = 0.1 * size
    ring = minus(circle(cx, cy - r * 1.5, r * 0.45), circle(cx, cy - r * 1.5, r * 0.2))
    shaft = capsule(cx, cy - r * 1.1, cx, cy + r, r * 0.16)
    prongs = [capsule(cx, cy + r, cx + side * r * 0.95, cy + r * 0.1, r * 0.16) for side in (-1.0, 1.0)]
    return union(ring, shaft, *prongs)


def moon():
    return minus(circle(0.48, 0.5, 0.3), circle(0.6, 0.42, 0.26))


def mark(kind):
    """선체의 아이콘의 오른쪽 위에 놓는 역할의 표시입니다. 방어, 수리, 교역, 가장 큰 배의 것입니다."""
    cx, cy = 0.83, 0.19
    if kind == "shield":
        return polygon([(cx - 0.09, cy - 0.09), (cx + 0.09, cy - 0.09), (cx + 0.09, cy + 0.01), (cx, cy + 0.11), (cx - 0.09, cy + 0.01)])
    if kind == "plus":
        return union(box(cx, cy, 0.1, 0.035, 0.01), box(cx, cy, 0.035, 0.1, 0.01))
    if kind == "coin":
        return minus(circle(cx, cy, 0.1), box(cx, cy, 0.018, 0.05, 0.01))
    crown = [(cx - 0.1, cy + 0.08), (cx - 0.1, cy - 0.07), (cx - 0.05, cy), (cx, cy - 0.1), (cx + 0.05, cy), (cx + 0.1, cy - 0.07), (cx + 0.1, cy + 0.08)]
    return polygon(crown)


def marked(shape, kind):
    """배의 그림에서 표시의 둘레를 비우고 표시를 놓습니다. 돛과 표시가 붙어 보이지 않습니다."""
    sign = mark(kind)
    return union(minus(shape, lambda x, y: sign(x, y) - 0.03), sign)


def boat(masts, lateen=False):
    """배의 옆모습입니다. 돛대가 `masts`개이고, `lateen`이면 세모꼴 돛입니다."""
    hull = polygon([(0.1, 0.62), (0.9, 0.62), (0.76, 0.8), (0.22, 0.8)])
    bowsprit = capsule(0.86, 0.62, 0.97, 0.52, 0.015)
    places = {1: [0.5], 2: [0.36, 0.62], 3: [0.27, 0.5, 0.73]}[masts]
    heights = {1: [0.46], 2: [0.38, 0.44], 3: [0.32, 0.44, 0.34]}[masts]
    width = {1: 0.17, 2: 0.115, 3: 0.095}[masts]
    parts = [hull, bowsprit]
    for x, tall in zip(places, heights):
        top = 0.6 - tall
        parts.append(capsule(x, 0.62, x, top - 0.04, 0.012))
        if lateen:
            parts.append(polygon([(x - width * 0.5, 0.57), (x + width * 1.1, 0.57), (x - width * 0.3, top)]))
        else:
            parts.append(box(x, top + tall / 2 - 0.02, width, tall / 2 - 0.02, 0.025))
    return union(*parts)


def pips(count):
    """아래쪽 가장자리에 놓는 등급의 점입니다."""
    return union(*[circle(0.5 + (index - (count - 1) / 2) * 0.09, 0.9, 0.028) for index in range(count)])


def musket():
    """어깨에 대고 쏘는 긴 총과 표적의 표시입니다."""
    barrel = capsule(0.2, 0.62, 0.74, 0.3, 0.022)
    stock = polygon([(0.12, 0.6), (0.3, 0.52), (0.34, 0.6), (0.18, 0.74)])
    sight = minus(circle(0.76, 0.6, 0.11), circle(0.76, 0.6, 0.07))
    return union(barrel, stock, sight, circle(0.76, 0.6, 0.025))


def sheath():
    """선체를 덮는 피복입니다. 방패의 모양입니다."""
    return polygon([(0.24, 0.14), (0.76, 0.14), (0.76, 0.46), (0.5, 0.78), (0.24, 0.46)])


def planks():
    """나란히 놓은 판재 세 장입니다."""
    return union(*[box(0.5, 0.24 + index * 0.2, 0.32, 0.075, 0.015) for index in range(3)])


def sail():
    """돛대와 바람을 받은 돛입니다."""
    cloth = polygon([(0.34, 0.16), (0.78, 0.6), (0.34, 0.66)])
    return union(capsule(0.28, 0.1, 0.28, 0.78, 0.02), cloth)


def hammer():
    """수리공의 망치입니다."""
    return union(capsule(0.3, 0.74, 0.6, 0.36, 0.035), box(0.62, 0.33, 0.17, 0.08, 0.02, 38.0))


def drawn(shape):
    return ("drawn", shape)


def board(name, scale=0.72, lift=0.0):
    """Board Game Icons의 그림 문자입니다. `lift`만큼 위로 올려 놓습니다."""
    return ("board", name, scale, lift)


def game(name, scale=0.9):
    """Game Icons의 그림 문자입니다. 이 팩의 그림에는 둘레에 여백이 있어서 크게 놓습니다."""
    return ("game", name, scale, 0.0)


# 폴더, 파일 이름, 그림 문자들입니다. 그림 문자는 차례로 겹쳐 그립니다.
ICONS = [
    ("weapons", "deck_gun", [drawn(gun(0.62, 0.17))]),
    ("weapons", "swivel_gun", [drawn(swivel())]),
    ("weapons", "long_nine", [drawn(gun(0.82, 0.12))]),
    ("weapons", "carronade", [drawn(moved(gun(0.5, 0.25), -0.06, 0.0)), drawn(pellets(0.8, 0.24, 0.05))]),
    ("weapons", "mortar", [drawn(mortar(1.0)), drawn(bomb(0.76, 0.3, 0.085))]),
    ("weapons", "twin_deck_guns", [drawn(gun(0.62, 0.15, 2))]),
    ("weapons", "chain_gun", [drawn(swivel(3))]),
    ("weapons", "heavy_carronade", [drawn(moved(gun(0.5, 0.21, 2), -0.06, 0.0)), drawn(pellets(0.82, 0.2, 0.05))]),
    ("weapons", "siege_mortar", [drawn(mortar(1.25)), drawn(bomb(0.78, 0.26, 0.11))]),
    ("weapons", "fire_pot", [board("fire", 0.46, lift=0.2), drawn(union(circle(0.5, 0.72, 0.16), box(0.5, 0.57, 0.13, 0.03, 0.02)))]),
    ("weapons", "culverin", [drawn(gun(0.74, 0.15)), drawn(pips(2))]),
    ("weapons", "rocket_rack", [drawn(union(rocket(0.34, 0.5, 0.42), rocket(0.52, 0.52, 0.42), rocket(0.7, 0.54, 0.42)))]),
    ("weapons", "greek_fire", [board("fire", 0.8)]),
    ("weapons", "long_twelve", [drawn(gun(0.86, 0.14)), drawn(pips(3))]),
    ("weapons", "grand_battery", [drawn(gun(0.66, 0.13, 3))]),
    ("weapons", "falconet", [drawn(gun(0.5, 0.11))]),
    ("weapons", "bar_shot", [drawn(moved(gun(0.6, 0.15), -0.05, 0.03)), drawn(bar(0.8, 0.22))]),
    ("weapons", "perrier", [drawn(moved(gun(0.52, 0.22), -0.06, 0.03)), drawn(stone(0.8, 0.22, 0.09))]),
    ("weapons", "saker", [drawn(gun(0.7, 0.16)), drawn(pips(1))]),
    ("weapons", "volley_gun", [drawn(swivel(3)), drawn(pips(2))]),
    ("weapons", "demi_cannon", [drawn(gun(0.74, 0.14, 2)), drawn(pips(3))]),
    ("weapons", "long_eighteen", [drawn(gun(0.9, 0.15)), drawn(pips(4))]),
    ("weapons", "smasher", [drawn(moved(gun(0.5, 0.17, 3), -0.06, 0.0)), drawn(pellets(0.83, 0.18, 0.05))]),
    ("weapons", "rocket_battery", [drawn(union(*[rocket(0.22 + 0.14 * index, 0.5 + 0.01 * index, 0.42) for index in range(5)]))]),
    ("weapons", "great_bombard", [drawn(mortar(1.45)), drawn(bomb(0.8, 0.26, 0.13)), drawn(pips(3))]),
    ("weapons", "inferno", [drawn(flame(0.5, 0.6, 1.25)), drawn(pips(3))]),
    ("weapons", "sail_ripper", [drawn(moved(gun(0.6, 0.14, 2), -0.05, 0.03)), drawn(bar(0.8, 0.2))]),
    ("weapons", "mast_breaker", [drawn(moved(gun(0.6, 0.12, 3), -0.05, 0.03)), drawn(bar(0.8, 0.18, 1.2))]),
    ("weapons", "battering_gun", [drawn(moved(gun(0.52, 0.2, 2), -0.06, 0.03)), drawn(stone(0.8, 0.2, 0.1))]),
    ("weapons", "wall_breaker", [drawn(moved(gun(0.52, 0.16, 3), -0.06, 0.03)), drawn(stone(0.8, 0.19, 0.12))]),
    ("weapons", "hot_shot", [drawn(moved(gun(0.62, 0.17), -0.04, 0.04)), drawn(flame(0.8, 0.26, 0.5))]),
    ("weapons", "chase_gun", [drawn(moved(gun(0.82, 0.12), -0.02, 0.05)), drawn(bar(0.8, 0.2))]),
    ("weapons", "skipping_shot", [drawn(moved(gun(0.6, 0.15), -0.05, 0.05)), drawn(hops(0.76, 0.24))]),
    ("weapons", "ricochet_gun", [drawn(moved(gun(0.6, 0.14, 2), -0.05, 0.05)), drawn(hops(0.76, 0.2))]),
    ("weapons", "storm_battery", [drawn(moved(gun(0.6, 0.12, 3), -0.05, 0.05)), drawn(hops(0.74, 0.17, 1.2))]),
    ("weapons", "signal_gun", [drawn(moved(gun(0.6, 0.15), -0.05, 0.05)), drawn(flare(0.8, 0.22, 0.045))]),
    ("weapons", "beacon_gun", [drawn(moved(gun(0.82, 0.12), -0.02, 0.06)), drawn(flare(0.8, 0.2, 0.055))]),
    ("weapons", "twin_falconets", [drawn(gun(0.5, 0.11, 2))]),
    ("weapons", "organ_gun", [drawn(gun(0.5, 0.09, 4))]),
    ("weapons", "basilisk", [drawn(gun(0.7, 0.15, 2)), drawn(pips(2))]),
    ("weapons", "congreve_battery", [drawn(union(*[rocket(0.22 + 0.14 * index, 0.46 + 0.01 * index, 0.42) for index in range(5)])), drawn(pips(3))]),
    ("weapons", "royal_cannon", [drawn(gun(0.74, 0.12, 3)), drawn(pips(4))]),
    ("weapons", "lighthouse_battery", [drawn(moved(gun(0.82, 0.11, 2), -0.02, 0.07)), drawn(flare(0.8, 0.19, 0.06))]),
    ("weapons", "carcass", [drawn(mortar(1.0)), drawn(flame(0.78, 0.32, 0.5))]),
    ("weapons", "blunderbuss", [drawn(moved(swivel(), -0.06, 0.03)), drawn(pellets(0.82, 0.24, 0.045))]),
    ("weapons", "stone_mortar", [drawn(mortar(1.0)), drawn(stone(0.78, 0.3, 0.09))]),
    ("weapons", "hail_shot", [drawn(moved(gun(0.5, 0.25), -0.06, 0.04)), drawn(hops(0.76, 0.22))]),
    ("weapons", "grapnel_gun", [drawn(moved(gun(0.6, 0.15), -0.06, 0.05)), drawn(hook(0.8, 0.26))]),
    ("weapons", "boarding_gun", [drawn(moved(gun(0.6, 0.14, 2), -0.06, 0.05)), drawn(hook(0.8, 0.24))]),
    ("weapons", "corsair_battery", [drawn(moved(gun(0.6, 0.12, 3), -0.06, 0.05)), drawn(hook(0.8, 0.22, 1.15))]),
    ("weapons", "fire_rockets", [drawn(union(rocket(0.3, 0.56, 0.42), rocket(0.5, 0.58, 0.42))), drawn(flame(0.78, 0.34, 0.5))]),
    ("weapons", "pepperbox", [drawn(swivel(2)), drawn(pips(1))]),
    ("weapons", "skimming_shot", [drawn(moved(gun(0.82, 0.12), -0.02, 0.06)), drawn(hops(0.76, 0.2))]),
    ("weapons", "flame_swivel", [drawn(moved(swivel(), -0.06, 0.03)), drawn(flame(0.82, 0.3, 0.45))]),
    ("weapons", "scrap_shot", [drawn(moved(swivel(), -0.06, 0.03)), drawn(bar(0.82, 0.24, 0.8))]),
    ("weapons", "rocket_mortar", [drawn(mortar(1.0)), drawn(rocket(0.78, 0.28, 0.3))]),
    ("weapons", "demi_culverin", [drawn(gun(0.72, 0.15, 2)), drawn(pips(1))]),
    ("weapons", "minion", [drawn(gun(0.56, 0.14)), drawn(pips(1))]),
    ("weapons", "boarding_carronade", [drawn(moved(gun(0.5, 0.25), -0.06, 0.04)), drawn(hook(0.8, 0.26))]),
    ("weapons", "dismaster", [drawn(moved(gun(0.7, 0.16), -0.04, 0.05)), drawn(bar(0.8, 0.2, 1.2))]),
    ("weapons", "breaching_culverin", [drawn(moved(gun(0.74, 0.15), -0.04, 0.05)), drawn(stone(0.8, 0.2, 0.09))]),
    ("weapons", "musketeers", [drawn(musket()), drawn(pips(1))]),
    ("weapons", "sharpshooters", [drawn(musket()), drawn(pips(2))]),
    ("weapons", "marine_company", [drawn(musket()), drawn(pips(3))]),
    ("weapons", "deadeye_battery", [drawn(musket()), drawn(pips(4))]),
    ("weapons", "reaper_battery", [drawn(musket()), drawn(pips(5))]),
    ("weapons", "hailstorm_battery", [drawn(swivel(2)), drawn(pips(3))]),
    ("weapons", "devastator", [drawn(moved(gun(0.5, 0.27), -0.06, 0.0)), drawn(pellets(0.8, 0.22, 0.06)), drawn(pips(3))]),
    ("weapons", "long_thirty_two", [drawn(gun(0.86, 0.13)), drawn(pips(3))]),
    ("gear", "tarred_hull", [drawn(sheath()), drawn(pips(1))]),
    ("gear", "copper_sheathing", [drawn(sheath()), drawn(pips(2))]),
    ("gear", "iron_plating", [drawn(sheath()), drawn(pips(3))]),
    ("gear", "oak_planking", [drawn(planks()), drawn(pips(1))]),
    ("gear", "teak_decking", [drawn(planks()), drawn(pips(2))]),
    ("gear", "ironwood_decking", [drawn(planks()), drawn(pips(3))]),
    ("gear", "steel_bracing", [drawn(planks()), drawn(pips(4))]),
    ("gear", "great_keel", [drawn(planks()), drawn(pips(5))]),
    ("gear", "extra_sails", [drawn(sail()), drawn(pips(1))]),
    ("gear", "lateen_rig", [drawn(sail()), drawn(pips(2))]),
    ("gear", "storm_sails", [drawn(sail()), drawn(pips(3))]),
    ("gear", "deckhands", [drawn(hammer()), drawn(pips(1))]),
    ("gear", "carpenters", [drawn(hammer()), drawn(pips(2))]),
    ("gear", "shipwrights", [drawn(hammer()), drawn(pips(3))]),
    ("gear", "master_shipwrights", [drawn(hammer()), drawn(pips(4))]),
    ("gear", "dockyard_crew", [drawn(hammer()), drawn(pips(5))]),
    ("supplies", "repair_kit", [game("plus")]),
    ("supplies", "spare_canvas", [board("flag_square")]),
    ("supplies", "sandbags", [board("pouch")]),
    # 수리 소모품의 큰 것은 십자에 등급의 점을 더합니다. 그 뒤는 그물, 연기, 망원경입니다.
    ("supplies", "shipwright_s_chest", [drawn(union(box(0.5, 0.46, 0.26, 0.09, 0.02), box(0.5, 0.46, 0.09, 0.26, 0.02))), drawn(pips(2))]),
    ("supplies", "dockyard_stores", [drawn(union(box(0.5, 0.46, 0.26, 0.09, 0.02), box(0.5, 0.46, 0.09, 0.26, 0.02))), drawn(pips(3))]),
    ("supplies", "casting_net", [drawn(union(*[box(0.5, 0.26 + index * 0.16, 0.3, 0.014, 0.0) for index in range(4)], *[box(0.26 + index * 0.16, 0.5, 0.014, 0.26, 0.0) for index in range(4)]))]),
    ("supplies", "smoke_pots", [drawn(union(circle(0.36, 0.42, 0.14), circle(0.54, 0.34, 0.17), circle(0.66, 0.48, 0.13), box(0.5, 0.72, 0.16, 0.1, 0.03)))]),
    ("supplies", "spyglass", [drawn(union(capsule(0.2, 0.7, 0.5, 0.48, 0.05), capsule(0.5, 0.48, 0.78, 0.28, 0.08)))]),
    ("trades", "timber", [board("resource_lumber")]),
    ("trades", "salt", [board("rhombus")]),
    ("trades", "spice", [board("resource_wheat")]),
    ("trades", "silk", [board("award")]),
    # 굽은 엄니와 깎은 보석입니다.
    ("trades", "ivory", [drawn(union(capsule(0.3, 0.72, 0.5, 0.66, 0.085, 0.07), capsule(0.5, 0.66, 0.66, 0.5, 0.07, 0.05), capsule(0.66, 0.5, 0.7, 0.26, 0.05, 0.012)))]),
    ("trades", "jade", [drawn(minus(polygon([(0.5, 0.2), (0.76, 0.42), (0.5, 0.8), (0.24, 0.42)]), polygon([(0.5, 0.32), (0.62, 0.43), (0.5, 0.62), (0.38, 0.43)])))]),
    # 임무입니다. 봉한 편지, 구명부환, 선장의 모자입니다.
    ("trades", "dispatch_run", [drawn(minus(box(0.5, 0.5, 0.3, 0.2, 0.02), union(capsule(0.22, 0.33, 0.5, 0.54, 0.012), capsule(0.5, 0.54, 0.78, 0.33, 0.012))))]),
    ("trades", "castaway_rescue", [drawn(minus(circle(0.5, 0.5, 0.3), union(circle(0.5, 0.5, 0.15), box(0.5, 0.5, 0.33, 0.035, 0.0, 45.0), box(0.5, 0.5, 0.33, 0.035, 0.0, -45.0))))]),
    ("trades", "captain_rescue", [drawn(union(polygon([(0.14, 0.62), (0.3, 0.3), (0.5, 0.44), (0.7, 0.3), (0.86, 0.62)]), box(0.5, 0.68, 0.38, 0.05, 0.02)))]),
    ("skills", "patch_up", [game("plus")]),
    ("skills", "grapeshot", [drawn(pellets(0.5, 0.52, 0.13))]),
    ("skills", "full_sail", [game("fastForward")]),
    ("skills", "broadside", [board("exploding")]),
    ("skills", "iron_hull", [board("shield")]),
    ("skills", "field_repairs", [game("wrench")]),
    ("skills", "chain_shot", [drawn(chain_shot())]),
    ("skills", "night_run", [drawn(moon())]),
    # 선체마다 하나씩 가진 고유 스킬입니다.
    ("skills", "fire_ship", [drawn(flame(0.5, 0.64, 1.05))]),
    ("skills", "grappling_hooks", [drawn(hook(0.5, 0.52, 2.6))]),
    ("skills", "boarding_party", [drawn(union(capsule(0.26, 0.74, 0.74, 0.26, 0.035, 0.012), capsule(0.74, 0.74, 0.26, 0.26, 0.035, 0.012), box(0.34, 0.66, 0.09, 0.022, 0.01, 45.0), box(0.66, 0.66, 0.09, 0.022, 0.01, -45.0)))]),
    ("skills", "powder_fire", [drawn(union(flame(0.36, 0.62, 0.9), flame(0.68, 0.66, 0.6)))]),
    ("skills", "long_tom", [drawn(gun(0.86, 0.1))]),
    ("skills", "fair_wind", [drawn(union(capsule(0.2, 0.34, 0.72, 0.34, 0.03), capsule(0.28, 0.5, 0.84, 0.5, 0.03), capsule(0.2, 0.66, 0.62, 0.66, 0.03)))]),
    ("skills", "close_order", [drawn(union(*[polygon([(x - 0.1, 0.34), (x + 0.1, 0.34), (x + 0.1, 0.52), (x, 0.7), (x - 0.1, 0.52)]) for x in (0.24, 0.5, 0.76)]))]),
    ("skills", "signal_escort", [drawn(scaled(boat(1), 0.8)), drawn(flare(0.8, 0.22, 0.06))]),
    ("skills", "ramming_speed", [drawn(union(polygon([(0.5, 0.26), (0.86, 0.5), (0.5, 0.74)]), capsule(0.16, 0.38, 0.44, 0.38, 0.03), capsule(0.12, 0.5, 0.44, 0.5, 0.03), capsule(0.16, 0.62, 0.44, 0.62, 0.03)))]),
    ("skills", "careen", [drawn(union(minus(circle(0.5, 0.5, 0.34), circle(0.5, 0.5, 0.26)), box(0.5, 0.5, 0.17, 0.05, 0.01), box(0.5, 0.5, 0.05, 0.17, 0.01)))]),
    ("skills", "thunder_volley", [drawn(polygon([(0.56, 0.14), (0.28, 0.54), (0.46, 0.54), (0.38, 0.86), (0.72, 0.42), (0.52, 0.42)]))]),
    ("skills", "sea_anchor", [drawn(union(minus(circle(0.5, 0.24, 0.07), circle(0.5, 0.24, 0.035)), capsule(0.5, 0.3, 0.5, 0.78, 0.03), capsule(0.36, 0.4, 0.64, 0.4, 0.025), capsule(0.5, 0.8, 0.26, 0.62, 0.03), capsule(0.5, 0.8, 0.74, 0.62, 0.03)))]),
    ("skills", "ghost_sail", [drawn(union(minus(polygon([(0.34, 0.18), (0.78, 0.7), (0.34, 0.7)]), circle(0.48, 0.52, 0.09)), capsule(0.3, 0.14, 0.3, 0.82, 0.02), capsule(0.2, 0.82, 0.84, 0.82, 0.03)))]),
    ("skills", "hellfire", [drawn(union(flame(0.5, 0.66, 1.0), flame(0.2, 0.72, 0.5), flame(0.8, 0.72, 0.5)))]),
    ("skills", "kraken_grip", [drawn(union(*[capsule(x, 0.82, x + lean, 0.3, 0.05, 0.02) for x, lean in ((0.26, -0.08), (0.5, 0.0), (0.74, 0.08))], *[circle(x + lean * 1.3, 0.24, 0.05) for x, lean in ((0.26, -0.08), (0.5, 0.0), (0.74, 0.08))]))]),
    ("skills", "call_the_fleet", [drawn(union(*[polygon([(x - 0.1, y), (x + 0.1, y), (x - 0.06, y - 0.24)]) for x, y in ((0.28, 0.56), (0.72, 0.56), (0.5, 0.84))], *[capsule(x - 0.14, y + 0.04, x + 0.14, y + 0.04, 0.025) for x, y in ((0.28, 0.56), (0.72, 0.56), (0.5, 0.84))]))]),
    ("skills", "royal_salute", [drawn(flare(0.5, 0.5, 0.14))]),
    ("skills", "powder_keg", [drawn(union(minus(box(0.5, 0.56, 0.2, 0.24, 0.08), union(box(0.5, 0.44, 0.2, 0.018), box(0.5, 0.68, 0.2, 0.018))), capsule(0.5, 0.3, 0.62, 0.16, 0.018), circle(0.64, 0.14, 0.035)))]),
    ("skills", "plunder", [drawn(union(minus(circle(0.4, 0.58, 0.2), box(0.4, 0.58, 0.03, 0.1, 0.01)), minus(circle(0.66, 0.38, 0.15), box(0.66, 0.38, 0.025, 0.075, 0.01))))]),
    ("skills", "bastion", [drawn(minus(polygon([(0.2, 0.18), (0.8, 0.18), (0.8, 0.5), (0.5, 0.86), (0.2, 0.5)]), union(box(0.5, 0.44, 0.15, 0.04, 0.01), box(0.5, 0.44, 0.04, 0.15, 0.01))))]),
    ("skills", "trade_wind", [drawn(union(polygon([(0.56, 0.2), (0.86, 0.66), (0.56, 0.66)]), capsule(0.52, 0.16, 0.52, 0.78, 0.02), capsule(0.12, 0.36, 0.42, 0.36, 0.028), capsule(0.16, 0.52, 0.42, 0.52, 0.028), capsule(0.4, 0.8, 0.9, 0.8, 0.03)))]),
    # 앞으로 뻗는 화살표 둘, 번지는 연기, 겹친 격벽입니다.
    ("skills", "sea_dash", [drawn(union(*[polygon([(x, 0.26), (x + 0.26, 0.5), (x, 0.74), (x + 0.1, 0.5)]) for x in (0.2, 0.48)]))]),
    ("skills", "powder_smoke", [drawn(union(circle(0.34, 0.56, 0.17), circle(0.54, 0.44, 0.2), circle(0.68, 0.6, 0.15), circle(0.48, 0.66, 0.14)))]),
    ("skills", "sealed_bulkheads", [drawn(minus(box(0.5, 0.5, 0.32, 0.3, 0.04), box(0.5, 0.5, 0.24, 0.22, 0.02))), drawn(union(box(0.5, 0.5, 0.03, 0.22, 0.0), box(0.5, 0.5, 0.24, 0.03, 0.0)))]),
    ("hire", "sea_raider", [board("skull")]),
    ("hire", "captain", [drawn(union(polygon([(0.14, 0.56), (0.3, 0.24), (0.5, 0.38), (0.7, 0.24), (0.86, 0.56)]), box(0.5, 0.62, 0.38, 0.05, 0.02), circle(0.5, 0.8, 0.07)))]),
    ("hire", "tower_repair", [drawn(moved(scaled(hammer(), 0.8), -0.12, 0.02)), drawn(box(0.7, 0.5, 0.09, 0.2, 0.01)), drawn(box(0.7, 0.27, 0.12, 0.04, 0.01))]),
    ("hire", "harbor_repair", [drawn(moved(scaled(hammer(), 0.8), -0.12, 0.02)), drawn(hook(0.7, 0.5, 1.6))]),
    ("hire", "base_repair", [drawn(moved(scaled(hammer(), 0.8), -0.12, 0.02)), drawn(mark("crown"))]),
    ("hulls", "sloop", [drawn(boat(1)), drawn(pips(1))]),
    ("hulls", "lugger", [drawn(boat(1, lateen=True)), drawn(pips(1))]),
    ("hulls", "cutter", [drawn(boat(1, lateen=True)), drawn(pips(2))]),
    ("hulls", "ketch", [drawn(boat(2)), drawn(pips(1))]),
    ("hulls", "brig", [drawn(boat(2)), drawn(pips(2))]),
    ("hulls", "corvette", [drawn(boat(2, lateen=True)), drawn(pips(2))]),
    ("hulls", "schooner", [drawn(marked(boat(2, lateen=True), "plus")), drawn(pips(2))]),
    ("hulls", "gunboat", [drawn(marked(boat(1), "shield")), drawn(pips(2))]),
    ("hulls", "frigate", [drawn(boat(2)), drawn(pips(3))]),
    ("hulls", "tender", [drawn(marked(boat(2), "plus")), drawn(pips(3))]),
    ("hulls", "xebec", [drawn(boat(3, lateen=True)), drawn(pips(3))]),
    ("hulls", "ironside", [drawn(marked(boat(2), "shield")), drawn(pips(3))]),
    ("hulls", "merchantman", [drawn(marked(boat(3), "coin")), drawn(pips(3))]),
    ("hulls", "galleon", [drawn(boat(3)), drawn(pips(4))]),
    ("hulls", "bulwark", [drawn(marked(boat(3), "shield")), drawn(pips(4))]),
    ("hulls", "bomb_ketch", [drawn(boat(2)), drawn(pips(4)), drawn(bomb(0.14, 0.2, 0.06))]),
    ("hulls", "privateer", [drawn(boat(3, lateen=True)), drawn(pips(4))]),
    ("hulls", "commodore", [drawn(marked(boat(3), "plus")), drawn(pips(4))]),
    ("hulls", "east_indiaman", [drawn(marked(boat(3), "coin")), drawn(pips(4))]),
    ("hulls", "man_of_war", [drawn(boat(3)), drawn(pips(5))]),
    ("hulls", "razee", [drawn(boat(2, lateen=True)), drawn(pips(5))]),
    ("hulls", "ironclad", [drawn(marked(boat(2), "shield")), drawn(pips(5))]),
    ("hulls", "ship_of_the_line", [drawn(marked(boat(3), "crown")), drawn(pips(5))]),
    ("hulls", "flagship", [drawn(marked(boat(3), "plus")), drawn(pips(5))]),
    ("hulls", "great_corsair", [drawn(boat(3, lateen=True)), drawn(pips(5))]),
    # 왼쪽 위의 작은 그림은 그 선체의 고유 스킬입니다.
    ("hulls", "fire_sloop", [drawn(boat(1)), drawn(pips(1)), drawn(flame(0.14, 0.24, 0.42))]),
    ("hulls", "smack", [drawn(boat(1)), drawn(pips(1)), drawn(hook(0.14, 0.2, 0.9))]),
    ("hulls", "ram_galley", [drawn(boat(1)), drawn(pips(2)), drawn(polygon([(0.06, 0.12), (0.24, 0.2), (0.06, 0.28)]))]),
    ("hulls", "hunter", [drawn(boat(2)), drawn(pips(2)), drawn(flare(0.14, 0.2, 0.04))]),
    ("hulls", "fire_brig", [drawn(boat(2)), drawn(pips(2)), drawn(flame(0.14, 0.24, 0.42))]),
    ("hulls", "weather_ship", [drawn(boat(2)), drawn(pips(3)), drawn(stone(0.14, 0.2, 0.07))]),
    ("hulls", "shadow", [drawn(boat(2, lateen=True)), drawn(pips(3))]),
    ("hulls", "netter", [drawn(boat(2)), drawn(pips(3)), drawn(hook(0.14, 0.2, 0.9))]),
    ("hulls", "turtle_ship", [drawn(marked(boat(2), "shield")), drawn(pips(4))]),
    ("hulls", "thunderer", [drawn(boat(3)), drawn(pips(4)), drawn(pellets(0.14, 0.2, 0.035))]),
    ("hulls", "longship", [drawn(boat(1)), drawn(pips(4))]),
    ("hulls", "phantom", [drawn(boat(3, lateen=True)), drawn(pips(5)), drawn(flare(0.14, 0.2, 0.04))]),
    ("hulls", "guardian", [drawn(marked(boat(3), "shield")), drawn(pips(5))]),
    ("hulls", "sovereign", [drawn(marked(boat(3), "crown")), drawn(pips(5)), drawn(flare(0.14, 0.2, 0.04))]),
    ("hulls", "tempest", [drawn(boat(3)), drawn(pips(5)), drawn(pellets(0.14, 0.2, 0.035))]),
    ("hulls", "abyss", [drawn(boat(2)), drawn(pips(5)), drawn(bomb(0.14, 0.22, 0.05))]),
    ("hulls", "corsair_king", [drawn(marked(boat(3, lateen=True), "crown")), drawn(pips(5))]),
    ("hulls", "sea_sovereign", [drawn(marked(boat(3), "crown")), drawn(pips(5)), drawn(flame(0.14, 0.24, 0.42))]),
]


def tile(folder):
    """종류의 색의 둥근 네모입니다. 위쪽이 밝고, 가장자리는 어둡습니다."""
    r, g, b = TILES[folder]
    canvas = Canvas(SIZE)
    canvas.fill(box(0.5, 0.5, 0.5, 0.5, 0.14), (r * 0.45, g * 0.45, b * 0.45))
    shade = lambda y: tuple(min(1.0, value * (1.25 - 0.45 * y)) for value in (r, g, b))
    canvas.fill(box(0.5, 0.5, 0.465, 0.465, 0.11), shade)
    return canvas


def main():
    if len(sys.argv) not in (1, 3):
        sys.exit(__doc__)
    # 팩의 폴더를 주지 않으면 스크립트가 그리는 그림 문자만 쓰는 아이콘을 만듭니다.
    packs = len(sys.argv) == 3
    sources = {
        "board": Path(sys.argv[1]) / "PNG/Double (128px)",
        "game": Path(sys.argv[2]) / "PNG/White/2x",
    } if packs else {}
    for folder, name, glyphs in ICONS:
        if not packs and any(glyph[0] != "drawn" for glyph in glyphs):
            continue
        canvas = tile(folder)
        for glyph in glyphs:
            if glyph[0] == "drawn":
                canvas.fill(moved(glyph[1], 0.0, 0.025), SHADOW, 0.35)
                canvas.fill(glyph[1], INK)
            else:
                kind, picture, scale, lift = glyph
                size = round(SIZE * scale)
                # 작은 그림 문자는 오른쪽 위의 표시이고, 큰 그림 문자는 가운데에 놓습니다.
                left, top = (SIZE - size - 6, 6) if scale < 0.4 else ((SIZE - size) // 2, (SIZE - size) // 2 - round(SIZE * lift))
                mask = mask_of(sources[kind] / f"{picture}.png", size)
                canvas.stamp(mask, size, left, top + 2, SHADOW, 0.35)
                canvas.stamp(mask, size, left, top, INK)
        canvas.save(OUT / folder / f"{name}.png")
        print(f"icons/{folder}/{name}.png")


if __name__ == "__main__":
    main()
