#!/usr/bin/env python3
"""선체마다 다른 배의 모형을 `crates/client/assets/models/hulls`에, NPC 배의 모형을 `crates/client/assets/models/creeps`에 만듭니다.

사용법: python3 scripts/assets/build_ships.py

모형은 모두 이 스크립트가 만듭니다. 뱃머리가 +X이고, 선체의 길이는 같은 폴더의 모든 배가 같으며(게임이 배에 맞춰 크기를 바꿉니다),
가운데가 원점이고, 물에 잠기는 부분은 Y = 0의 아래에 있습니다.
돛과 깃발은 `team` 재질이어서 게임이 진영의 색을 입힙니다. 나머지 재질은 정해진 색입니다.
파일의 이름은 선체의 이름을 소문자로 바꾸고 글자와 숫자가 아닌 것을 `_`로 바꾼 것입니다.
"""

import math
from pathlib import Path

from mesh import box, flat, pack, quad, rod, two_sided

OUT = Path(__file__).resolve().parents[2] / "crates/client/assets/models"
# 게임이 기대하는 모형 파일의 선체의 길이입니다. 플레이어의 배와 NPC 배의 것입니다.
LENGTH = 1.3
CREEP_LENGTH = 0.7
# 선체를 나누는 자리입니다. 0이 배꼬리이고 1이 뱃머리입니다.
STATIONS = [0.0, 0.08, 0.18, 0.3, 0.45, 0.6, 0.72, 0.82, 0.9, 0.96, 1.0]
# 갑판에서 뱃전의 위까지의 높이입니다.
BULWARK = 0.028
# 가로돛의 활대를 돌린 각도의 코사인과 사인입니다.
BRACE = (math.cos(math.radians(28.0)), math.sin(math.radians(28.0)))

MATERIALS = {
    "team": ((1.0, 1.0, 1.0), None),
    "oak": ((0.55, 0.37, 0.2), None),
    "walnut": ((0.3, 0.2, 0.14), None),
    "pine": ((0.74, 0.58, 0.36), None),
    "deck": ((0.8, 0.67, 0.45), None),
    "keel": ((0.2, 0.14, 0.1), None),
    "black": ((0.08, 0.08, 0.1), None),
    "ochre": ((0.86, 0.66, 0.22), None),
    "cream": ((0.9, 0.87, 0.78), None),
    "iron": ((0.42, 0.44, 0.48), None),
    "green": ((0.22, 0.42, 0.3), None),
    "kraken": ((0.5, 0.2, 0.3), None),
    "mast": ((0.35, 0.24, 0.15), None),
    "canvas": ((0.85, 0.8, 0.68), None),
    "lamp": ((1.0, 0.8, 0.3), (0.9, 0.6, 0.1)),
}


class Hull:
    """선체의 모양입니다. 길이는 1이고, `beam`은 폭의 반, `height`는 가운데에서 뱃전의 높이입니다.

    `stern`은 배꼬리의 폭의 비율, `bow`는 뱃머리가 좁아지기 시작하는 자리,
    `rise`는 배꼬리와 뱃머리에서 뱃전이 올라가는 비율입니다.
    `bands`는 옆면을 아래에서 위로 나누는 (시작, 끝, 재질)의 목록입니다.
    """

    def __init__(self, beam, height, bands, stern=0.6, bow=0.62, rise=(0.3, 0.5)):
        self.beam, self.height, self.bands = beam, height, bands
        self.stern, self.bow, self.rise = stern, bow, rise
        self.parts = []
        self.build()

    def x(self, t):
        return t - 0.5

    def half(self, t):
        if t < 0.3:
            return self.beam * (self.stern + (1.0 - self.stern) * math.sin(math.pi / 2 * t / 0.3))
        if t <= self.bow:
            return self.beam
        return self.beam * (1.0 - ((t - self.bow) / (1.0 - self.bow)) ** 1.8)

    def top(self, t):
        aft = max(0.0, (0.3 - t) / 0.3) ** 2
        fore = max(0.0, (t - 0.7) / 0.3) ** 2
        return self.height * (1.0 + self.rise[0] * aft + self.rise[1] * fore)

    def keel(self, t):
        return self.height * (0.55 * max(0.0, (t - 0.82) / 0.18) ** 2 + 0.15 * max(0.0, (0.12 - t) / 0.12))

    def deck(self, t):
        return self.top(t) - BULWARK

    def side(self, t, share, sign=1.0):
        """옆면의 점입니다. `share`는 0이 물에 잠기는 굽이이고 1이 뱃전입니다."""
        low, high = self.keel(t), self.top(t)
        y = low + (high - low) * (0.28 + 0.72 * share)
        z = self.half(t) * (0.78 + 0.22 * share)
        return (self.x(t), y, sign * z)

    def build(self):
        for sign in (1.0, -1.0):
            for a, b in zip(STATIONS, STATIONS[1:]):
                keel = [(self.x(t), self.keel(t), 0.0) for t in (a, b)]
                self.add("keel", quad(keel[0], keel[1], self.side(b, 0.0, sign), self.side(a, 0.0, sign)))
                for low, high, material in self.bands:
                    corners = (self.side(a, low, sign), self.side(b, low, sign), self.side(b, high, sign), self.side(a, high, sign))
                    self.add(material, quad(*corners))
        for a, b in zip(STATIONS, STATIONS[1:]):
            corners = [(self.x(t), self.deck(t), sign * self.half(t)) for t, sign in ((a, -1.0), (b, -1.0), (b, 1.0), (a, 1.0))]
            self.add("deck", quad(*corners))
        # 배꼬리의 판입니다.
        middle = (self.x(0.0), self.keel(0.0), 0.0)
        rim = [self.side(0.0, 1.0, -1.0), self.side(0.0, 0.0, -1.0), middle, self.side(0.0, 0.0, 1.0), self.side(0.0, 1.0, 1.0)]
        self.add(self.bands[-1][2], [(rim[0], rim[k], rim[k + 1]) for k in range(1, 4)])

    def add(self, material, triangles):
        self.parts.append(flat(material, triangles))

    def cloth(self, triangles):
        """돛과 깃발입니다. 게임이 입히는 진영의 재질은 한쪽 면만 그리므로, 양쪽 면을 따로 둡니다."""
        self.parts.append(two_sided(flat("team", triangles)))

    def post(self, t, height, thick=0.013):
        """갑판에 선 돛대입니다. 꼭대기의 자리를 돌려줍니다."""
        foot = (self.x(t), self.deck(t), 0.0)
        tip = (foot[0], foot[1] + height, 0.0)
        self.parts.append(rod("mast", foot, tip, thick, thick * 0.5))
        return tip

    def flag(self, tip, size=0.07):
        x, y, _ = tip
        self.parts.append(rod("mast", tip, (x, y + size * 0.9, 0.0), 0.004))
        self.cloth(quad((x, y + size * 0.2, 0.0), (x - size * 1.4, y + size * 0.3, 0.0), (x - size * 1.4, y + size * 0.8, 0.0), (x, y + size * 0.85, 0.0)))

    def square(self, t, height, tiers=2, width=0.2, flag=True):
        """가로돛을 여러 단으로 단 돛대입니다."""
        tip = self.post(t, height)
        x, base = self.x(t), self.deck(t)
        weights = [1.0, 0.8, 0.62][:tiers]
        low = 0.14
        for tier, weight in enumerate(weights):
            high = low + (0.95 - 0.14) * weight / sum(weights)
            y0, y1 = base + height * (low + 0.02), base + height * high
            w0, w1 = width * weight, width * weight * 0.86
            bulge = 0.035 * weight
            # 활대는 바람을 받는 쪽으로 조금 돌려서, 배를 옆에서 보아도 돛이 보입니다.
            turned = lambda ahead, across: (x + (0.016 + ahead) * BRACE[0] + across * BRACE[1], across * BRACE[0] - (0.016 + ahead) * BRACE[1])
            at = lambda ahead, y, across: (turned(ahead, across)[0], y, turned(ahead, across)[1])
            # 돛은 가운데가 앞으로 부푼 두 장의 면입니다.
            for sign in (1.0, -1.0):
                self.cloth(quad(at(0.0, y0, sign * w0), at(bulge, y0, 0.0), at(bulge * 0.8, y1, 0.0), at(0.0, y1, sign * w1)))
            self.parts.append(rod("mast", at(0.0, y1, -w1 * 1.08), at(0.0, y1, w1 * 1.08), 0.006))
            low = high
        if flag:
            self.flag(tip)

    def gaff(self, t, height, boom, flag=True):
        """돛대의 뒤로 뻗은 세로돛입니다."""
        tip = self.post(t, height)
        x, base = self.x(t), self.deck(t)
        z = 0.012
        corners = ((x, base + height * 0.14, z), (x - boom, base + height * 0.17, z), (x - boom * 0.8, base + height * 0.78, z), (x, base + height * 0.95, z))
        self.cloth(quad(*corners))
        self.parts.append(rod("mast", corners[0], corners[1], 0.006))
        self.parts.append(rod("mast", corners[3], corners[2], 0.005))
        if flag:
            self.flag(tip)

    def lateen(self, t, height, reach):
        """비스듬한 활대에 단 세모돛입니다."""
        self.post(t, height * 0.7)
        x, base = self.x(t), self.deck(t)
        fore = (x + reach * 0.45, base + height * 0.22, 0.014)
        aft = (x - reach * 0.55, base + height, 0.014)
        clew = (x - reach * 0.5, base + height * 0.16, 0.014)
        self.cloth([(fore, clew, aft)])
        self.parts.append(rod("mast", fore, aft, 0.006))
        self.flag((aft[0], aft[1], 0.0), 0.05)

    def bowsprit(self, length, lift=0.35):
        """뱃머리에서 앞으로 뻗은 기움 돛대입니다. 끝의 자리를 돌려줍니다."""
        foot = (self.x(0.93), self.deck(0.93), 0.0)
        tip = (self.x(1.0) + length, foot[1] + length * lift, 0.0)
        self.parts.append(rod("mast", foot, tip, 0.01, 0.005))
        return tip

    def jib(self, t, height, tip, share=0.9):
        """돛대와 기움 돛대의 사이에 단 세모돛입니다."""
        x, base = self.x(t), self.deck(t)
        self.cloth([((x + 0.02, base + height * share, 0.0), tip, (x + 0.06, base + height * 0.16, 0.0))])

    def cabin(self, t0, t1, height, material, roof=None, inset=0.92):
        """갑판 위의 선실입니다. 지붕의 높이를 돌려줍니다."""
        width = min(self.half(t0), self.half(t1)) * inset
        floor = min(self.deck(t0), self.deck(t1))
        ceiling = max(self.deck(t0), self.deck(t1)) + height
        self.parts.append(box(material, (self.x(t0), floor, -width), (self.x(t1), ceiling, width)))
        if roof:
            self.parts.append(box(roof, (self.x(t0) - 0.01, ceiling, -width - 0.01), (self.x(t1) + 0.01, ceiling + 0.012, width + 0.01)))
        return ceiling

    def cargo(self, t, size, material, z=0.0):
        y = self.deck(t)
        self.parts.append(box(material, (self.x(t) - size, y, z - size), (self.x(t) + size, y + size * 1.6, z + size)))

    def ports(self, count, t0, t1, share):
        """옆면의 포문입니다."""
        for index in range(count):
            t = t0 + (t1 - t0) * index / max(1, count - 1)
            for sign in (1.0, -1.0):
                x, y, z = self.side(t, share, sign)
                self.parts.append(box("black", (x - 0.014, y - 0.011, z - 0.004), (x + 0.014, y + 0.011, z + 0.004)))

    def mortar(self, t):
        """갑판에 놓인 박격포입니다."""
        x, y = self.x(t), self.deck(t)
        self.parts.append(box("walnut", (x - 0.04, y, -0.04), (x + 0.04, y + 0.02, 0.04)))
        self.parts.append(rod("iron", (x - 0.012, y + 0.02, 0.0), (x + 0.03, y + 0.085, 0.0), 0.03, 0.026, sides=8))

    def lamp(self, t=0.0):
        x, y = self.x(t), self.top(t)
        self.parts.append(rod("mast", (x, y, 0.0), (x - 0.02, y + 0.05, 0.0), 0.004))
        self.parts.append(box("lamp", (x - 0.035, y + 0.05, -0.014), (x - 0.007, y + 0.085, 0.014)))


def stripes(wood, stripe, count):
    """옆면에 `count`개의 띠를 같은 간격으로 둡니다."""
    bands, step = [], 1.0 / (2 * count + 1)
    for index in range(2 * count + 1):
        bands.append((index * step, (index + 1) * step, stripe if index % 2 else wood))
    return bands


def sloop():
    """처음 타는 작은 배입니다. 돛대가 하나이고 세로돛과 앞돛을 답니다."""
    hull = Hull(0.13, 0.11, [(0.0, 1.0, "oak")])
    tip = hull.bowsprit(0.14)
    hull.gaff(0.55, 0.55, 0.36)
    hull.jib(0.55, 0.55, tip)
    return hull


def lugger():
    """작은 교역선입니다. 폭이 넓고 갑판에 화물이 있습니다."""
    hull = Hull(0.17, 0.12, [(0.0, 0.7, "pine"), (0.7, 1.0, "green")], stern=0.75)
    hull.square(0.56, 0.46, tiers=1, width=0.21)
    hull.gaff(0.14, 0.26, 0.1, flag=False)
    hull.cargo(0.3, 0.035, "canvas", 0.04)
    hull.cargo(0.38, 0.03, "walnut", -0.05)
    hull.cargo(0.76, 0.03, "walnut")
    return hull


def cutter():
    """빠르고 날씬한 배입니다. 높은 돛대에 세로돛과 앞돛 두 장을 답니다."""
    hull = Hull(0.1, 0.09, [(0.0, 0.7, "walnut"), (0.7, 1.0, "cream")], stern=0.5, bow=0.5)
    tip = hull.bowsprit(0.24, lift=0.2)
    hull.gaff(0.5, 0.72, 0.42)
    hull.jib(0.5, 0.72, tip)
    hull.jib(0.5, 0.72, (hull.x(0.97), hull.deck(0.97) + 0.02, 0.0), share=0.7)
    return hull


def brig():
    """돛대가 둘인 튼튼한 전투선입니다."""
    hull = Hull(0.15, 0.14, [(0.0, 0.5, "oak"), (0.5, 0.78, "ochre"), (0.78, 1.0, "oak")])
    tip = hull.bowsprit(0.15)
    hull.cabin(0.0, 0.18, 0.035, "oak")
    hull.square(0.32, 0.6, width=0.2)
    hull.square(0.66, 0.56, width=0.19)
    hull.jib(0.66, 0.56, tip, share=0.75)
    hull.ports(4, 0.3, 0.72, 0.64)
    return hull


def corvette():
    """빠른 전투선입니다. 낮고 어두운 선체에 가로돛과 세로돛을 함께 답니다."""
    hull = Hull(0.12, 0.105, [(0.0, 0.62, "black"), (0.62, 0.84, "cream"), (0.84, 1.0, "black")], stern=0.5, bow=0.52)
    tip = hull.bowsprit(0.2, lift=0.25)
    hull.gaff(0.26, 0.56, 0.24)
    hull.square(0.6, 0.66, width=0.18)
    hull.jib(0.6, 0.66, tip)
    hull.ports(4, 0.3, 0.7, 0.73)
    return hull


def frigate():
    """돛대가 셋인 군함입니다."""
    hull = Hull(0.15, 0.15, [(0.0, 0.45, "oak"), (0.45, 0.75, "black"), (0.75, 1.0, "ochre")], rise=(0.5, 0.5))
    tip = hull.bowsprit(0.16)
    hull.cabin(0.0, 0.2, 0.04, "oak")
    hull.square(0.24, 0.52, width=0.17)
    hull.square(0.5, 0.68, width=0.21)
    hull.square(0.75, 0.56, width=0.18)
    hull.jib(0.75, 0.56, tip, share=0.7)
    hull.ports(6, 0.24, 0.78, 0.6)
    return hull


def tender():
    """아군을 수리하는 지원선입니다. 갑판에 작업실과 기중기가 있습니다."""
    hull = Hull(0.17, 0.14, [(0.0, 0.6, "pine"), (0.6, 1.0, "green")], stern=0.8, bow=0.66)
    hull.cabin(0.3, 0.5, 0.06, "cream", roof="green", inset=0.6)
    hull.gaff(0.18, 0.5, 0.14)
    hull.square(0.62, 0.52, tiers=1, width=0.2, flag=False)
    # 기중기입니다.
    foot = (hull.x(0.82), hull.deck(0.82), 0.0)
    hull.parts.append(rod("iron", foot, (foot[0], foot[1] + 0.16, 0.0), 0.01))
    hull.parts.append(rod("iron", (foot[0], foot[1] + 0.15, 0.0), (foot[0] - 0.13, foot[1] + 0.21, 0.0), 0.007))
    hull.cargo(0.72, 0.03, "walnut", 0.05)
    hull.cargo(0.72, 0.026, "canvas", -0.05)
    return hull


def xebec():
    """세모돛 세 장을 단 빠른 배입니다. 뱃머리가 길게 나와 있습니다."""
    hull = Hull(0.125, 0.11, [(0.0, 0.55, "pine"), (0.55, 0.8, "ochre"), (0.8, 1.0, "walnut")], stern=0.45, bow=0.48, rise=(0.6, 0.3))
    hull.bowsprit(0.26, lift=0.1)
    hull.cabin(0.0, 0.14, 0.03, "walnut")
    hull.lateen(0.24, 0.46, 0.34)
    hull.lateen(0.5, 0.6, 0.42)
    hull.lateen(0.76, 0.5, 0.36)
    hull.ports(5, 0.26, 0.74, 0.67)
    return hull


def merchantman():
    """큰 교역선입니다. 선체가 통통하고 갑판에 화물이 가득합니다."""
    hull = Hull(0.19, 0.16, [(0.0, 0.62, "oak"), (0.62, 0.82, "cream"), (0.82, 1.0, "oak")], stern=0.85, bow=0.68, rise=(0.6, 0.4))
    hull.bowsprit(0.12)
    hull.cabin(0.0, 0.22, 0.06, "oak", roof="walnut")
    hull.square(0.3, 0.5, width=0.2)
    hull.square(0.56, 0.58, width=0.22)
    hull.square(0.8, 0.44, tiers=1, width=0.17, flag=False)
    hull.cargo(0.42, 0.04, "canvas", 0.07)
    hull.cargo(0.43, 0.035, "walnut", -0.07)
    hull.cargo(0.68, 0.038, "canvas", -0.06)
    hull.cargo(0.69, 0.03, "walnut", 0.07)
    return hull


def galleon():
    """배꼬리와 뱃머리에 높은 누각이 있는 큰 전투선입니다."""
    hull = Hull(0.17, 0.15, [(0.0, 0.5, "walnut"), (0.5, 0.72, "ochre"), (0.72, 1.0, "walnut")], stern=0.8, rise=(1.0, 0.8))
    tip = hull.bowsprit(0.18, lift=0.45)
    roof = hull.cabin(0.0, 0.3, 0.05, "walnut")
    hull.parts.append(box("ochre", (hull.x(0.0), roof, -0.11), (hull.x(0.17), roof + 0.055, 0.11)))
    hull.cabin(0.8, 0.93, 0.045, "walnut", inset=0.8)
    hull.lateen(0.1, 0.5, 0.26)
    hull.square(0.42, 0.66, width=0.21)
    hull.square(0.7, 0.58, width=0.19)
    hull.jib(0.7, 0.58, tip, share=0.7)
    hull.ports(6, 0.26, 0.76, 0.61)
    hull.lamp()
    return hull


def bulwark():
    """철판을 두른 방어선입니다. 선체가 넓고 뭉툭하며 돛이 작습니다."""
    hull = Hull(0.2, 0.15, [(0.0, 0.3, "black"), (0.3, 1.0, "iron")], stern=0.9, bow=0.72, rise=(0.1, 0.15))
    roof = hull.cabin(0.22, 0.74, 0.06, "iron", inset=0.78)
    hull.parts.append(box("black", (hull.x(0.3), roof, -0.07), (hull.x(0.66), roof + 0.012, 0.07)))
    hull.square(0.34, 0.42, tiers=1, width=0.17)
    hull.square(0.62, 0.42, tiers=1, width=0.17, flag=False)
    hull.ports(5, 0.26, 0.72, 0.6)
    # 철판을 잇는 세로 띠입니다.
    for t in (0.2, 0.4, 0.6, 0.78):
        for sign in (1.0, -1.0):
            low, high = hull.side(t, 0.3, sign), hull.side(t, 1.0, sign)
            hull.parts.append(rod("black", low, high, 0.006, sides=4))
    return hull


def bomb_ketch():
    """박격포를 실은 배입니다. 돛대를 뒤에 두어서 앞갑판을 비워 놓습니다."""
    hull = Hull(0.17, 0.13, [(0.0, 0.55, "oak"), (0.55, 1.0, "black")], stern=0.75, bow=0.7)
    hull.bowsprit(0.12)
    hull.gaff(0.14, 0.42, 0.11, flag=False)
    hull.square(0.4, 0.62, width=0.2)
    hull.mortar(0.66)
    hull.mortar(0.82)
    hull.ports(3, 0.28, 0.52, 0.76)
    return hull


def man_of_war():
    """포갑판이 두 층인 큰 군함입니다."""
    hull = Hull(0.17, 0.19, stripes("black", "ochre", 2), stern=0.8, rise=(0.5, 0.35))
    tip = hull.bowsprit(0.18)
    hull.cabin(0.0, 0.22, 0.045, "black", roof="ochre")
    hull.square(0.22, 0.6, tiers=3, width=0.18)
    hull.square(0.5, 0.74, tiers=3, width=0.22)
    hull.square(0.76, 0.64, tiers=3, width=0.19)
    hull.jib(0.76, 0.64, tip, share=0.7)
    hull.ports(7, 0.2, 0.8, 0.3)
    hull.ports(7, 0.2, 0.8, 0.7)
    hull.lamp()
    return hull


def ship_of_the_line():
    """포갑판이 세 층인 가장 큰 군함입니다."""
    hull = Hull(0.18, 0.235, stripes("black", "cream", 3), stern=0.85, bow=0.66, rise=(0.55, 0.3))
    tip = hull.bowsprit(0.2)
    roof = hull.cabin(0.0, 0.26, 0.045, "black", roof="cream")
    hull.parts.append(box("ochre", (hull.x(0.0), roof, -0.12), (hull.x(0.13), roof + 0.05, 0.12)))
    hull.square(0.2, 0.66, tiers=3, width=0.19)
    hull.square(0.48, 0.82, tiers=3, width=0.24)
    hull.square(0.76, 0.7, tiers=3, width=0.2)
    hull.jib(0.76, 0.7, tip, share=0.75)
    hull.jib(0.76, 0.7, tip, share=0.5)
    for share in (0.214, 0.5, 0.786):
        hull.ports(8, 0.18, 0.82, share)
    hull.lamp()
    return hull


def ketch():
    """케치: 큰 돛대의 뒤에 작은 돛대가 있는 튼튼한 작은 배입니다."""
    hull = Hull(0.14, 0.12, [(0.0, 0.6, "walnut"), (0.6, 1.0, "pine")], stern=0.7)
    tip = hull.bowsprit(0.16)
    hull.gaff(0.2, 0.38, 0.14, flag=False)
    hull.gaff(0.56, 0.58, 0.3)
    hull.jib(0.56, 0.58, tip)
    return hull


def schooner():
    """스쿠너: 세로돛을 단 돛대 둘과 흰 선실이 있는 지원용 배입니다."""
    hull = Hull(0.125, 0.11, [(0.0, 0.6, "pine"), (0.6, 0.82, "green"), (0.82, 1.0, "pine")], stern=0.55, bow=0.55)
    tip = hull.bowsprit(0.22, lift=0.2)
    hull.cabin(0.36, 0.5, 0.04, "cream", roof="green", inset=0.55)
    hull.gaff(0.24, 0.6, 0.26)
    hull.gaff(0.62, 0.56, 0.24, flag=False)
    hull.jib(0.62, 0.56, tip)
    return hull


def patrol_boat():
    """포함: 낮고 넓은 선체에 철판을 대고 뱃머리에 큰 포를 둔 배입니다."""
    hull = Hull(0.17, 0.12, [(0.0, 0.5, "black"), (0.5, 1.0, "iron")], stern=0.85, bow=0.7, rise=(0.15, 0.2))
    hull.cabin(0.1, 0.3, 0.04, "iron", inset=0.75)
    hull.square(0.46, 0.44, tiers=1, width=0.18)
    foot = (hull.x(0.72), hull.deck(0.72) + 0.03, 0.0)
    hull.parts.append(rod("black", foot, (hull.x(0.93), hull.deck(0.93) + 0.055, 0.0), 0.028, 0.022))
    hull.ports(3, 0.3, 0.62, 0.62)
    return hull


def ironside():
    """철갑 프리깃: 옆면에 철판을 댄 프리깃입니다."""
    hull = Hull(0.16, 0.15, [(0.0, 0.35, "oak"), (0.35, 0.85, "iron"), (0.85, 1.0, "black")], stern=0.7, rise=(0.35, 0.35))
    tip = hull.bowsprit(0.15)
    hull.cabin(0.0, 0.2, 0.04, "black")
    hull.square(0.28, 0.52, width=0.18)
    hull.square(0.56, 0.62, width=0.2)
    hull.jib(0.56, 0.62, tip, share=0.7)
    hull.ports(5, 0.24, 0.76, 0.6)
    return hull


def privateer():
    """사략선: 좁고 검은 선체에 돛을 많이 단 빠른 큰 배입니다."""
    hull = Hull(0.14, 0.13, [(0.0, 0.55, "black"), (0.55, 0.75, "ochre"), (0.75, 1.0, "black")], stern=0.5, bow=0.5, rise=(0.6, 0.45))
    tip = hull.bowsprit(0.26, lift=0.2)
    hull.cabin(0.0, 0.16, 0.035, "black", roof="ochre")
    hull.gaff(0.2, 0.56, 0.2, flag=False)
    hull.square(0.46, 0.72, tiers=3, width=0.2)
    hull.square(0.72, 0.62, tiers=3, width=0.18)
    hull.jib(0.72, 0.62, tip)
    hull.jib(0.72, 0.62, tip, share=0.6)
    hull.ports(6, 0.24, 0.76, 0.66)
    return hull


def commodore():
    """기함 호위선: 높은 선미루에 등불과 큰 깃발을 단 지휘용 배입니다."""
    hull = Hull(0.17, 0.15, [(0.0, 0.5, "oak"), (0.5, 0.72, "cream"), (0.72, 1.0, "green")], stern=0.85, rise=(0.9, 0.5))
    tip = hull.bowsprit(0.16, lift=0.4)
    roof = hull.cabin(0.0, 0.28, 0.055, "oak", roof="green")
    hull.parts.append(box("cream", (hull.x(0.02), roof, -0.1), (hull.x(0.16), roof + 0.045, 0.1)))
    hull.square(0.38, 0.62, width=0.21)
    hull.square(0.68, 0.56, width=0.19)
    hull.jib(0.68, 0.56, tip, share=0.7)
    hull.ports(5, 0.3, 0.74, 0.6)
    hull.lamp()
    return hull


def east_indiaman():
    """대형 무역선: 군함처럼 크고 포문이 있지만 갑판에 화물이 가득한 교역선입니다."""
    hull = Hull(0.2, 0.18, [(0.0, 0.5, "oak"), (0.5, 0.7, "ochre"), (0.7, 0.86, "black"), (0.86, 1.0, "ochre")], stern=0.88, bow=0.68, rise=(0.7, 0.4))
    tip = hull.bowsprit(0.16)
    hull.cabin(0.0, 0.24, 0.06, "oak", roof="ochre")
    hull.square(0.26, 0.58, tiers=3, width=0.2)
    hull.square(0.52, 0.7, tiers=3, width=0.23)
    hull.square(0.78, 0.56, width=0.19, flag=False)
    hull.jib(0.78, 0.56, tip, share=0.7)
    hull.ports(5, 0.26, 0.76, 0.78)
    hull.cargo(0.38, 0.04, "canvas", 0.08)
    hull.cargo(0.39, 0.036, "walnut", -0.08)
    hull.cargo(0.64, 0.04, "walnut", 0.08)
    hull.cargo(0.65, 0.036, "canvas", -0.07)
    hull.lamp()
    return hull


def razee():
    """쾌속 군함: 위쪽 갑판을 잘라 내어 낮고 긴 선체에 높은 돛을 단 군함입니다."""
    hull = Hull(0.155, 0.15, stripes("black", "cream", 1), stern=0.6, bow=0.56, rise=(0.3, 0.3))
    tip = hull.bowsprit(0.24, lift=0.25)
    hull.cabin(0.0, 0.14, 0.03, "black")
    hull.square(0.22, 0.66, tiers=3, width=0.18)
    hull.square(0.5, 0.82, tiers=3, width=0.22)
    hull.square(0.76, 0.7, tiers=3, width=0.19)
    hull.jib(0.76, 0.7, tip)
    hull.jib(0.76, 0.7, tip, share=0.6)
    hull.ports(8, 0.18, 0.82, 0.6)
    return hull


def ironclad():
    """장갑함: 선체의 옆면 전체와 갑판 위의 포곽을 철판으로 덮은 배입니다."""
    hull = Hull(0.21, 0.17, [(0.0, 0.2, "black"), (0.2, 1.0, "iron")], stern=0.92, bow=0.76, rise=(0.05, 0.1))
    roof = hull.cabin(0.16, 0.8, 0.075, "iron", inset=0.74)
    hull.parts.append(box("black", (hull.x(0.24), roof, -0.08), (hull.x(0.72), roof + 0.014, 0.08)))
    hull.parts.append(rod("black", (hull.x(0.48), roof, 0.0), (hull.x(0.48), roof + 0.12, 0.0), 0.03, 0.026))
    hull.square(0.3, 0.46, tiers=1, width=0.17)
    hull.square(0.66, 0.46, tiers=1, width=0.17, flag=False)
    hull.ports(7, 0.2, 0.78, 0.55)
    for sign in (-1.0, 1.0):
        for index in range(9):
            t = 0.12 + index * 0.09
            hull.parts.append(rod("black", hull.side(t, 0.2, sign), hull.side(t, 1.0, sign), 0.006, sides=4))
    return hull


def flagship():
    """기함: 금빛 선미루와 등불 셋, 세 층의 포문이 있는 지휘용 전열함입니다."""
    hull = Hull(0.185, 0.23, stripes("walnut", "ochre", 3), stern=0.9, bow=0.66, rise=(0.8, 0.35))
    tip = hull.bowsprit(0.2, lift=0.4)
    roof = hull.cabin(0.0, 0.3, 0.05, "walnut", roof="ochre")
    top = hull.cabin(0.0, 0.16, 0.05, "ochre")
    hull.parts.append(box("cream", (hull.x(0.01), max(roof, top), -0.1), (hull.x(0.1), max(roof, top) + 0.03, 0.1)))
    hull.square(0.24, 0.66, tiers=3, width=0.19)
    hull.square(0.5, 0.8, tiers=3, width=0.24)
    hull.square(0.77, 0.68, tiers=3, width=0.2)
    hull.jib(0.77, 0.68, tip, share=0.75)
    for share in (0.24, 0.5, 0.76):
        hull.ports(7, 0.22, 0.8, share)
    hull.lamp()
    hull.lamp(0.06)
    return hull


def great_corsair():
    """대해적선: 세모꼴 돛 셋과 가로돛을 함께 단 검고 긴 큰 배입니다."""
    hull = Hull(0.165, 0.19, [(0.0, 0.6, "black"), (0.6, 0.78, "keel"), (0.78, 1.0, "ochre")], stern=0.55, bow=0.5, rise=(0.8, 0.5))
    tip = hull.bowsprit(0.3, lift=0.15)
    hull.cabin(0.0, 0.2, 0.045, "black", roof="ochre")
    hull.lateen(0.2, 0.6, 0.4)
    hull.square(0.48, 0.8, tiers=3, width=0.22)
    hull.lateen(0.74, 0.66, 0.44)
    hull.jib(0.74, 0.66, tip, share=0.6)
    hull.ports(8, 0.2, 0.8, 0.4)
    hull.ports(8, 0.2, 0.8, 0.7)
    hull.lamp()
    return hull


def fire_sloop():
    """화공 슬루프: 화약통을 가득 실은 작고 검은 배입니다."""
    hull = Hull(0.12, 0.1, [(0.0, 0.6, "black"), (0.6, 1.0, "keel")], stern=0.55)
    tip = hull.bowsprit(0.16)
    hull.gaff(0.5, 0.5, 0.3)
    hull.jib(0.5, 0.5, tip)
    for t, z in ((0.28, 0.03), (0.36, -0.03), (0.7, 0.0), (0.8, 0.03)):
        hull.cargo(t, 0.028, "ochre", z)
    hull.lamp(0.9)
    return hull


def smack():
    """어선: 폭이 넓고 낮은 배입니다. 돛대에서 그물을 내리는 긴 활대가 옆으로 뻗어 있습니다."""
    hull = Hull(0.16, 0.11, [(0.0, 0.65, "pine"), (0.65, 1.0, "cream")], stern=0.8, bow=0.66)
    hull.gaff(0.42, 0.5, 0.3)
    hull.cabin(0.05, 0.22, 0.04, "cream", roof="walnut", inset=0.7)
    foot = (hull.x(0.42), hull.deck(0.42) + 0.2, 0.0)
    for sign in (-1.0, 1.0):
        hull.parts.append(rod("mast", foot, (hull.x(0.6), hull.deck(0.6) + 0.1, sign * 0.3), 0.006))
    hull.cargo(0.72, 0.03, "canvas")
    return hull


def ram_galley():
    """충각 갤리: 낮고 긴 선체의 뱃머리에 쇠 충각이 있는 배입니다."""
    hull = Hull(0.12, 0.11, [(0.0, 0.5, "walnut"), (0.5, 0.75, "ochre"), (0.75, 1.0, "walnut")], stern=0.5, bow=0.45, rise=(0.5, 0.1))
    nose = (hull.x(1.0), hull.keel(1.0) + 0.04, 0.0)
    hull.parts.append(rod("iron", (hull.x(0.9), hull.keel(0.9) + 0.04, 0.0), (nose[0] + 0.14, nose[1], 0.0), 0.03, 0.004))
    hull.square(0.5, 0.56, tiers=1, width=0.24)
    hull.cabin(0.0, 0.14, 0.04, "ochre")
    hull.ports(7, 0.2, 0.85, 0.5)
    return hull


def hunter():
    """사냥선: 날씬한 선체의 뱃머리에 긴 포 하나를 둔 배입니다."""
    hull = Hull(0.12, 0.12, [(0.0, 0.6, "walnut"), (0.6, 1.0, "green")], stern=0.55, bow=0.5)
    hull.gaff(0.22, 0.6, 0.2)
    hull.square(0.52, 0.66, width=0.19)
    foot = (hull.x(0.68), hull.deck(0.68) + 0.03, 0.0)
    hull.parts.append(rod("black", foot, (hull.x(1.02), hull.deck(1.0) + 0.06, 0.0), 0.02, 0.012))
    hull.ports(3, 0.25, 0.6, 0.68)
    return hull


def fire_brig():
    """화공 브리그: 돛대가 둘인 검은 배입니다. 갑판에 화약통이 줄지어 있습니다."""
    hull = Hull(0.14, 0.13, [(0.0, 0.55, "black"), (0.55, 0.75, "ochre"), (0.75, 1.0, "black")], stern=0.6)
    tip = hull.bowsprit(0.18)
    hull.square(0.3, 0.58, width=0.19)
    hull.square(0.66, 0.54, width=0.18, flag=False)
    hull.jib(0.66, 0.54, tip, share=0.7)
    for t in (0.42, 0.5, 0.58, 0.8, 0.88):
        hull.cargo(t, 0.028, "ochre")
    hull.lamp(0.95)
    return hull


def weather_ship():
    """폭풍선: 뭉툭한 선체의 가운데에 큰 닻과 사슬 감개를 실은 배입니다."""
    hull = Hull(0.18, 0.15, [(0.0, 0.5, "keel"), (0.5, 1.0, "iron")], stern=0.82, bow=0.7)
    hull.square(0.26, 0.52, width=0.19)
    hull.square(0.7, 0.5, width=0.18, flag=False)
    drum = (hull.x(0.48), hull.deck(0.48) + 0.04, 0.0)
    hull.parts.append(rod("black", (drum[0], drum[1], -0.09), (drum[0], drum[1], 0.09), 0.04, sides=8))
    hull.parts.append(rod("iron", (drum[0] + 0.1, drum[1] - 0.02, 0.0), (drum[0] + 0.1, drum[1] + 0.12, 0.0), 0.012))
    hull.parts.append(rod("iron", (drum[0] + 0.1, drum[1], -0.06), (drum[0] + 0.1, drum[1], 0.06), 0.012))
    hull.ports(5, 0.2, 0.8, 0.6)
    return hull


def shadow():
    """그림자선: 낮고 검은 선체에 검은 세모돛을 단 빠른 배입니다."""
    hull = Hull(0.12, 0.1, [(0.0, 1.0, "black")], stern=0.5, bow=0.46, rise=(0.6, 0.4))
    tip = hull.bowsprit(0.26, lift=0.12)
    hull.lateen(0.3, 0.56, 0.4)
    hull.lateen(0.66, 0.6, 0.42)
    hull.jib(0.66, 0.6, tip, share=0.6)
    hull.ports(4, 0.25, 0.75, 0.6)
    return hull


def netter():
    """그물선: 양쪽으로 긴 활대를 뻗고 갑판에 그물 더미를 실은 넓은 배입니다."""
    hull = Hull(0.19, 0.14, [(0.0, 0.6, "oak"), (0.6, 1.0, "green")], stern=0.82, bow=0.68)
    hull.square(0.3, 0.52, width=0.19)
    hull.gaff(0.68, 0.5, 0.16, flag=False)
    foot = (hull.x(0.5), hull.deck(0.5) + 0.22, 0.0)
    for sign in (-1.0, 1.0):
        hull.parts.append(rod("mast", foot, (hull.x(0.56), hull.deck(0.56) + 0.12, sign * 0.36), 0.007))
    hull.cargo(0.44, 0.04, "canvas", 0.05)
    hull.cargo(0.52, 0.04, "canvas", -0.05)
    hull.ports(4, 0.2, 0.75, 0.6)
    return hull


def turtle_ship():
    """거북선: 갑판 전체를 둥근 철 지붕으로 덮고 지붕에 쇠못을 박은 배입니다."""
    hull = Hull(0.2, 0.14, [(0.0, 0.4, "walnut"), (0.4, 1.0, "oak")], stern=0.9, bow=0.8, rise=(0.05, 0.1))
    roof = hull.cabin(0.06, 0.92, 0.07, "green", inset=0.86)
    for t in (0.18, 0.34, 0.5, 0.66, 0.82):
        for z in (-0.07, 0.0, 0.07):
            base = (hull.x(t), roof, z)
            hull.parts.append(rod("iron", base, (base[0], base[1] + 0.03, z), 0.008, 0.001, sides=4))
    hull.parts.append(rod("ochre", (hull.x(0.96), hull.deck(0.96) + 0.02, 0.0), (hull.x(1.06), hull.deck(1.0) + 0.09, 0.0), 0.03, 0.02))
    hull.square(0.38, 0.5, tiers=1, width=0.18)
    hull.square(0.66, 0.5, tiers=1, width=0.18, flag=False)
    hull.ports(8, 0.12, 0.88, 0.6)
    return hull


def thunderer():
    """천둥함: 갑판에 굵은 포신 넷을 세운 넓은 군함입니다."""
    hull = Hull(0.19, 0.16, [(0.0, 0.45, "walnut"), (0.45, 0.7, "ochre"), (0.7, 1.0, "walnut")], stern=0.75, bow=0.68)
    tip = hull.bowsprit(0.16)
    hull.cabin(0.0, 0.2, 0.05, "walnut", roof="ochre")
    hull.square(0.28, 0.62, width=0.2)
    hull.square(0.76, 0.58, width=0.19, flag=False)
    hull.jib(0.76, 0.58, tip, share=0.7)
    for t in (0.42, 0.52, 0.6):
        hull.mortar(t)
    hull.ports(7, 0.18, 0.82, 0.55)
    return hull


def longship():
    """롱십: 뱃머리와 배꼬리가 높이 말려 올라간 길고 낮은 배입니다. 큰 가로돛 하나와 뱃전의 방패가 있습니다."""
    hull = Hull(0.13, 0.11, [(0.0, 0.7, "oak"), (0.7, 1.0, "walnut")], stern=0.4, bow=0.4, rise=(0.9, 0.9))
    hull.square(0.5, 0.62, tiers=1, width=0.3)
    for index in range(9):
        t = 0.14 + index * 0.09
        for sign in (-1.0, 1.0):
            at = hull.side(t, 0.95, sign)
            material = "ochre" if index % 2 else "team"
            hull.parts.append(rod(material, at, (at[0], at[1], at[2] + sign * 0.01), 0.028, sides=8))
    return hull


def phantom():
    """유령함: 해진 돛을 단 잿빛 큰 배입니다. 푸른 등불이 여럿 달려 있습니다."""
    hull = Hull(0.18, 0.18, [(0.0, 0.5, "iron"), (0.5, 1.0, "cream")], stern=0.6, bow=0.6, rise=(0.6, 0.35))
    tip = hull.bowsprit(0.2)
    hull.cabin(0.0, 0.22, 0.07, "iron", roof="black")
    hull.square(0.26, 0.66, tiers=3, width=0.2)
    hull.square(0.52, 0.76, tiers=3, width=0.22, flag=False)
    hull.lateen(0.78, 0.5, 0.3)
    hull.jib(0.78, 0.5, tip, share=0.6)
    hull.ports(8, 0.18, 0.82, 0.5)
    for t in (0.0, 0.35, 0.65, 0.95):
        hull.lamp(t)
    return hull


def guardian():
    """수호함: 흰 선체에 금빛 띠를 두르고 뱃머리에 큰 방패를 단 군함입니다."""
    hull = Hull(0.2, 0.18, [(0.0, 0.4, "cream"), (0.4, 0.6, "ochre"), (0.6, 1.0, "cream")], stern=0.75, bow=0.7)
    hull.cabin(0.0, 0.22, 0.07, "cream", roof="ochre")
    hull.square(0.28, 0.66, tiers=3, width=0.2)
    hull.square(0.56, 0.74, tiers=3, width=0.21, flag=False)
    hull.square(0.8, 0.56, width=0.18, flag=False)
    front = (hull.x(1.0), hull.deck(1.0) + 0.02, 0.0)
    hull.parts.append(rod("ochre", front, (front[0] + 0.012, front[1], 0.0), 0.07, sides=8))
    hull.ports(8, 0.18, 0.84, 0.5)
    hull.lamp()
    return hull


def sovereign():
    """군주함: 세 층의 포문과 높은 금빛 선미루, 뱃머리의 큰 포가 있는 군함입니다."""
    hull = Hull(0.21, 0.21, [(0.0, 0.3, "walnut"), (0.3, 0.5, "ochre"), (0.5, 0.7, "walnut"), (0.7, 1.0, "ochre")], stern=0.7, bow=0.68, rise=(0.6, 0.3))
    tip = hull.bowsprit(0.2)
    hull.cabin(0.0, 0.24, 0.09, "ochre", roof="walnut")
    hull.square(0.26, 0.72, tiers=3, width=0.21)
    hull.square(0.54, 0.84, tiers=3, width=0.23, flag=False)
    hull.square(0.8, 0.64, tiers=3, width=0.19, flag=False)
    hull.jib(0.8, 0.64, tip, share=0.7)
    foot = (hull.x(0.86), hull.deck(0.86) + 0.035, 0.0)
    hull.parts.append(rod("black", foot, (hull.x(1.04), hull.deck(1.0) + 0.08, 0.0), 0.03, 0.02))
    for share in (0.35, 0.55, 0.75):
        hull.ports(9, 0.16, 0.84, share)
    hull.lamp()
    return hull


def tempest():
    """폭풍우함: 좁고 긴 푸른 선체에 높은 돛대 셋을 세운 빠른 군함입니다."""
    hull = Hull(0.16, 0.16, [(0.0, 0.5, "green"), (0.5, 0.7, "cream"), (0.7, 1.0, "green")], stern=0.5, bow=0.48, rise=(0.6, 0.4))
    tip = hull.bowsprit(0.28, lift=0.2)
    hull.square(0.24, 0.78, tiers=3, width=0.19)
    hull.square(0.5, 0.9, tiers=3, width=0.21, flag=False)
    hull.square(0.76, 0.74, tiers=3, width=0.18, flag=False)
    hull.jib(0.76, 0.74, tip, share=0.8)
    hull.jib(0.76, 0.74, tip, share=0.5)
    hull.ports(8, 0.18, 0.82, 0.55)
    return hull


def abyss():
    """심연함: 검은 선체에 쇠 띠를 두르고 낮은 돛을 단 넓은 배입니다. 갑판에 작은 배를 싣고 있습니다."""
    hull = Hull(0.22, 0.2, [(0.0, 0.5, "black"), (0.5, 0.62, "iron"), (0.62, 1.0, "black")], stern=0.85, bow=0.72, rise=(0.2, 0.2))
    hull.cabin(0.0, 0.2, 0.07, "black", roof="iron")
    hull.square(0.3, 0.6, width=0.21)
    hull.square(0.7, 0.6, width=0.21, flag=False)
    for z in (-0.07, 0.07):
        at = (hull.x(0.5), hull.deck(0.5) + 0.02, z)
        hull.parts.append(rod("oak", (at[0] - 0.08, at[1], z), (at[0] + 0.08, at[1], z), 0.03, 0.012, sides=6))
    for share in (0.4, 0.75):
        hull.ports(8, 0.16, 0.84, share)
    hull.lamp()
    hull.lamp(0.5)
    return hull


def corsair_king():
    """해적왕: 검고 긴 선체에 금빛 띠, 돛대 넷에 가로돛과 세모돛을 가득 단 가장 빠른 큰 배입니다."""
    hull = Hull(0.18, 0.2, [(0.0, 0.45, "black"), (0.45, 0.6, "ochre"), (0.6, 0.85, "black"), (0.85, 1.0, "ochre")], stern=0.5, bow=0.46, rise=(0.9, 0.55))
    tip = hull.bowsprit(0.34, lift=0.18)
    hull.cabin(0.0, 0.22, 0.08, "black", roof="ochre")
    hull.lateen(0.12, 0.56, 0.3)
    hull.square(0.34, 0.8, tiers=3, width=0.21)
    hull.square(0.58, 0.92, tiers=3, width=0.23, flag=False)
    hull.square(0.8, 0.74, tiers=3, width=0.19, flag=False)
    hull.jib(0.8, 0.74, tip, share=0.85)
    hull.jib(0.8, 0.74, tip, share=0.55)
    for share in (0.4, 0.7):
        hull.ports(10, 0.16, 0.86, share)
    for t in (0.0, 0.1):
        hull.lamp(t)
    return hull


def sea_sovereign():
    """바다의 군주: 네 층의 포문, 금빛 누각 둘, 등불 넷이 있는 가장 큰 배입니다."""
    hull = Hull(0.24, 0.25, [(0.0, 0.25, "keel"), (0.25, 0.4, "ochre"), (0.4, 0.55, "walnut"), (0.55, 0.7, "ochre"), (0.7, 0.85, "walnut"), (0.85, 1.0, "ochre")], stern=0.78, bow=0.72, rise=(0.7, 0.35))
    tip = hull.bowsprit(0.22)
    roof = hull.cabin(0.0, 0.26, 0.11, "ochre", roof="walnut")
    hull.parts.append(box("ochre", (hull.x(0.02), roof, -0.06), (hull.x(0.16), roof + 0.05, 0.06)))
    hull.cabin(0.84, 0.98, 0.06, "ochre", roof="walnut", inset=0.7)
    hull.square(0.24, 0.8, tiers=3, width=0.23)
    hull.square(0.5, 0.96, tiers=3, width=0.26, flag=False)
    hull.square(0.74, 0.8, tiers=3, width=0.22, flag=False)
    hull.jib(0.74, 0.8, tip, share=0.75)
    for share in (0.3, 0.46, 0.62, 0.78):
        hull.ports(11, 0.14, 0.86, share)
    for t in (0.0, 0.08, 0.16, 0.9):
        hull.lamp(t)
    return hull


def gunboat():
    """라인을 따라가는 작은 NPC 배입니다. 돛대가 하나이고 뱃머리에 포가 하나 있습니다."""
    hull = Hull(0.15, 0.12, [(0.0, 0.6, "walnut"), (0.6, 1.0, "oak")], stern=0.7)
    hull.square(0.46, 0.5, tiers=1, width=0.2)
    hull.parts.append(rod("iron", (hull.x(0.74), hull.deck(0.74) + 0.03, 0.0), (hull.x(0.92), hull.deck(0.92) + 0.05, 0.0), 0.025, 0.02))
    return hull


def war_brig():
    """라인을 따라가는 큰 NPC 배입니다. 돛대가 둘이고 옆면에 포문이 있습니다."""
    hull = Hull(0.16, 0.14, [(0.0, 0.5, "walnut"), (0.5, 0.8, "cream"), (0.8, 1.0, "walnut")], stern=0.75)
    hull.bowsprit(0.12)
    hull.square(0.32, 0.52, tiers=1, width=0.2)
    hull.square(0.66, 0.56, width=0.19, flag=False)
    hull.ports(3, 0.3, 0.7, 0.65)
    return hull


def raider():
    """물길을 지키는 중립 해적선입니다. 검은 선체에 세모돛을 답니다."""
    hull = Hull(0.14, 0.12, [(0.0, 0.7, "black"), (0.7, 1.0, "keel")], stern=0.5, bow=0.5, rise=(0.8, 0.6))
    hull.bowsprit(0.22, lift=0.3)
    hull.cabin(0.0, 0.16, 0.035, "black")
    hull.lateen(0.3, 0.56, 0.36)
    hull.lateen(0.66, 0.5, 0.32)
    hull.lamp()
    return hull


# 선체의 이름과 모형을 만드는 함수입니다.
SHIPS = {
    "Sloop": sloop,
    "Lugger": lugger,
    "Cutter": cutter,
    "Ketch": ketch,
    "Fire Sloop": fire_sloop,
    "Smack": smack,
    "Brig": brig,
    "Corvette": corvette,
    "Schooner": schooner,
    "Gunboat": patrol_boat,
    "Ram Galley": ram_galley,
    "Hunter": hunter,
    "Fire Brig": fire_brig,
    "Frigate": frigate,
    "Tender": tender,
    "Xebec": xebec,
    "Ironside": ironside,
    "Merchantman": merchantman,
    "Weather Ship": weather_ship,
    "Shadow": shadow,
    "Netter": netter,
    "Galleon": galleon,
    "Bulwark": bulwark,
    "Bomb Ketch": bomb_ketch,
    "Privateer": privateer,
    "Commodore": commodore,
    "East Indiaman": east_indiaman,
    "Turtle Ship": turtle_ship,
    "Thunderer": thunderer,
    "Longship": longship,
    "Man-of-War": man_of_war,
    "Razee": razee,
    "Ironclad": ironclad,
    "Phantom": phantom,
    "Guardian": guardian,
    "Sovereign": sovereign,
    "Tempest": tempest,
    "Ship of the Line": ship_of_the_line,
    "Flagship": flagship,
    "Great Corsair": great_corsair,
    "Abyss": abyss,
    "Corsair King": corsair_king,
    "Sea Sovereign": sea_sovereign,
}


def file_name(hull):
    return "".join(letter if letter.isalnum() else "_" for letter in hull.lower())


def war_galleon():
    """5분마다 라인에 나오는 큰 NPC 배입니다. 돛대가 셋이고 포문이 두 줄입니다."""
    hull = Hull(0.17, 0.16, [(0.0, 0.45, "walnut"), (0.45, 0.75, "ochre"), (0.75, 1.0, "walnut")], stern=0.8, rise=(0.9, 0.3))
    hull.bowsprit(0.14)
    hull.cabin(0.0, 0.2, 0.05, "walnut")
    hull.square(0.26, 0.5, tiers=2, width=0.18)
    hull.square(0.52, 0.6, tiers=2, width=0.2, flag=False)
    hull.square(0.76, 0.5, tiers=1, width=0.17, flag=False)
    for share in (0.45, 0.7):
        hull.ports(5, 0.22, 0.78, share)
    return hull


def harbor_warden():
    """본진의 앞을 지키는 수호함입니다. 폭이 넓고 높은 선체에 포문이 세 줄이고 등불이 여럿입니다."""
    hull = Hull(0.2, 0.2, [(0.0, 0.3, "black"), (0.3, 0.55, "cream"), (0.55, 0.75, "black"), (0.75, 1.0, "ochre")], stern=0.9, rise=(1.1, 0.4))
    hull.bowsprit(0.16)
    hull.cabin(0.0, 0.24, 0.07, "ochre")
    hull.square(0.24, 0.56, tiers=3, width=0.2)
    hull.square(0.5, 0.68, tiers=3, width=0.23)
    hull.square(0.76, 0.56, tiers=2, width=0.2, flag=False)
    for share in (0.35, 0.55, 0.75):
        hull.ports(7, 0.16, 0.84, share)
    for t in (0.0, 0.1, 0.9):
        hull.lamp(t)
    return hull


class Beast:
    """배가 아닌 중립 몬스터의 모형입니다. 길이는 1이고, 물에 잠기는 굽이가 없습니다."""

    height = 0.0

    def __init__(self):
        self.parts = []

    def limb(self, material, points, r0, r1):
        """점들을 차례로 잇는 굽은 몸입니다. 굵기가 `r0`에서 `r1`로 바뀝니다."""
        last = len(points) - 1
        for index in range(last):
            near = r0 + (r1 - r0) * index / last
            far = r0 + (r1 - r0) * (index + 1) / last
            self.parts.append(rod(material, points[index], points[index + 1], near, far, sides=8))


def sea_serpent():
    """물 위로 등을 세 번 내민 바다뱀입니다. 머리를 들고 있습니다."""
    beast = Beast()
    spine = []
    for step in range(25):
        t = step / 24
        spine.append((-0.5 + 0.8 * t, 0.13 * math.sin(t * 3.0 * math.pi) - 0.03, 0.05 * math.sin(t * 2.0 * math.pi)))
    beast.limb("green", spine, 0.03, 0.06)
    neck = [(0.3, -0.03, 0.0), (0.36, 0.1, 0.0), (0.4, 0.2, 0.0), (0.46, 0.24, 0.0)]
    beast.limb("green", neck, 0.06, 0.05)
    beast.parts.append(rod("green", (0.44, 0.24, 0.0), (0.56, 0.2, 0.0), 0.06, 0.025, sides=8))
    for side in (-1.0, 1.0):
        beast.parts.append(rod("lamp", (0.49, 0.25, 0.035 * side), (0.5, 0.25, 0.045 * side), 0.012))
    for t in (0.17, 0.5, 0.83):
        x = -0.5 + 0.8 * t
        beast.parts.append(rod("ochre", (x, 0.1, 0.0), (x - 0.03, 0.2, 0.0), 0.03, 0.004, sides=4))
    return beast


def kraken():
    """물 위로 머리와 다리 여덟을 내민 크라켄입니다."""
    beast = Beast()
    head = [(0.0, -0.05, 0.0), (0.0, 0.1, 0.0), (-0.02, 0.24, 0.0), (-0.06, 0.36, 0.0), (-0.12, 0.44, 0.0)]
    beast.limb("kraken", head, 0.17, 0.05)
    for side in (-1.0, 1.0):
        beast.parts.append(rod("lamp", (0.13, 0.12, 0.07 * side), (0.16, 0.12, 0.08 * side), 0.03))
    for arm in range(8):
        turn = 2.0 * math.pi * (arm + 0.5) / 8
        reach = [(0.2, -0.05), (0.3, 0.1), (0.38, 0.2), (0.44, 0.22), (0.5, 0.16)]
        points = [(math.cos(turn) * out, up, math.sin(turn) * out) for out, up in reach]
        beast.limb("kraken", points, 0.045, 0.012)
    return beast


# NPC 배의 이름과 모형을 만드는 함수입니다.
CREEPS = {
    "Cutter": gunboat,
    "Brig": war_brig,
    "Sea Raider": raider,
    "Sea Serpent": sea_serpent,
    "War Galleon": war_galleon,
    "Harbor Warden": harbor_warden,
    "Kraken": kraken,
}


def place(hull, length=LENGTH):
    """선체의 길이를 `length`로 맞추고, 물에 잠기는 굽이를 Y = 0에 놓습니다."""
    sunk = hull.height * 0.28
    return lambda point: (point[0] * length, (point[1] - sunk) * length, point[2] * length)


def main():
    for folder, ships, length in (("hulls", SHIPS, LENGTH), ("creeps", CREEPS, CREEP_LENGTH)):
        for name, make in ships.items():
            hull = make()
            target = OUT / folder / f"{file_name(name)}.glb"
            target.parent.mkdir(parents=True, exist_ok=True)
            target.write_bytes(pack(hull.parts, MATERIALS, "warship build_ships.py", place(hull, length)))
            print(target.relative_to(OUT.parent))


if __name__ == "__main__":
    main()
