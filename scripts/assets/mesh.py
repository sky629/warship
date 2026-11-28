"""모형을 코드로 만드는 도구입니다. 도형은 (재질의 이름, 꼭짓점들, 법선들, 삼각형들)이고, 좌표는 glTF처럼 Y가 위입니다.

파이썬의 표준 라이브러리만 씁니다.
"""

import json
import math
import struct


def flat(material, triangles):
    """삼각형마다 꼭짓점을 따로 두어서 면이 각지게 보이는 도형입니다. `triangles`는 꼭짓점 세 개씩의 목록입니다."""
    points, normals, faces = [], [], []
    for a, b, c in triangles:
        u = [b[axis] - a[axis] for axis in range(3)]
        v = [c[axis] - a[axis] for axis in range(3)]
        n = (u[1] * v[2] - u[2] * v[1], u[2] * v[0] - u[0] * v[2], u[0] * v[1] - u[1] * v[0])
        length = math.sqrt(sum(value * value for value in n))
        if length < 1e-12:
            continue
        base = len(points)
        points += [tuple(a), tuple(b), tuple(c)]
        normals += [tuple(value / length for value in n)] * 3
        faces.append((base, base + 1, base + 2))
    return material, points, normals, faces


def two_sided(part):
    """도형의 모든 면에 뒤집은 면을 더합니다. 게임이 입히는 진영의 재질은 한쪽 면만 그리므로, `team` 재질의 도형에 씁니다."""
    material, points, normals, faces = part
    base = len(points)
    back = [tuple(-value for value in normal) for normal in normals]
    flipped = [(a + base, c + base, b + base) for a, b, c in faces]
    return material, points + points, normals + back, faces + flipped


def quad(a, b, c, d):
    """네 꼭짓점을 차례로 이은 네모를 삼각형 둘로 나눕니다."""
    return [(a, b, c), (a, c, d)]


def box(material, low, high):
    """축에 나란한 상자입니다."""
    (x0, y0, z0), (x1, y1, z1) = low, high
    corner = lambda i, j, k: ((x0, x1)[i], (y0, y1)[j], (z0, z1)[k])
    triangles = []
    triangles += quad(corner(0, 0, 0), corner(0, 0, 1), corner(0, 1, 1), corner(0, 1, 0))
    triangles += quad(corner(1, 0, 0), corner(1, 1, 0), corner(1, 1, 1), corner(1, 0, 1))
    triangles += quad(corner(0, 0, 0), corner(1, 0, 0), corner(1, 0, 1), corner(0, 0, 1))
    triangles += quad(corner(0, 1, 0), corner(0, 1, 1), corner(1, 1, 1), corner(1, 1, 0))
    triangles += quad(corner(0, 0, 0), corner(0, 1, 0), corner(1, 1, 0), corner(1, 0, 0))
    triangles += quad(corner(0, 0, 1), corner(1, 0, 1), corner(1, 1, 1), corner(0, 1, 1))
    return flat(material, triangles)


def rod(material, start, end, r0, r1=None, sides=6):
    """두 점을 잇는 막대입니다. 양 끝의 굵기가 다를 수 있습니다."""
    r1 = r0 if r1 is None else r1
    axis = [end[i] - start[i] for i in range(3)]
    length = math.sqrt(sum(value * value for value in axis))
    axis = [value / length for value in axis]
    # 축에 수직인 두 방향입니다.
    helper = (0.0, 1.0, 0.0) if abs(axis[1]) < 0.9 else (1.0, 0.0, 0.0)
    u = (axis[1] * helper[2] - axis[2] * helper[1], axis[2] * helper[0] - axis[0] * helper[2], axis[0] * helper[1] - axis[1] * helper[0])
    size = math.sqrt(sum(value * value for value in u))
    u = [value / size for value in u]
    v = (axis[1] * u[2] - axis[2] * u[1], axis[2] * u[0] - axis[0] * u[2], axis[0] * u[1] - axis[1] * u[0])

    def ring(center, r):
        turns = [2.0 * math.pi * side / sides for side in range(sides)]
        return [tuple(center[i] + (math.cos(turn) * u[i] + math.sin(turn) * v[i]) * r for i in range(3)) for turn in turns]

    low, high = ring(start, r0), ring(end, r1)
    triangles = []
    for side in range(sides):
        other = (side + 1) % sides
        triangles += quad(low[side], low[other], high[other], high[side])
        triangles += [(tuple(start), low[other], low[side]), (tuple(end), high[side], high[other])]
    return flat(material, triangles)


def linear(value):
    """화면의 색(sRGB)의 값을 glTF가 쓰는 선형의 값으로 바꿉니다."""
    return value / 12.92 if value <= 0.04045 else ((value + 0.055) / 1.055) ** 2.4


def pack(parts, materials, generator, place=lambda point: point):
    """도형들을 재질마다 한 묶음으로 모아서 glb 파일의 내용을 만듭니다.

    `materials`는 재질의 이름마다 (색, 스스로 내는 빛 또는 None)이고, 색은 화면의 색(sRGB)입니다. `place`는 꼭짓점을 옮기는 함수입니다.
    """
    names = [name for name in materials if any(part[0] == name for part in parts)]
    listed = []
    for name in names:
        color, glow = materials[name]
        material = {
            "name": name,
            "doubleSided": True,
            "pbrMetallicRoughness": {"baseColorFactor": [*map(linear, color), 1.0], "metallicFactor": 0.0, "roughnessFactor": 0.8},
        }
        if glow:
            material["emissiveFactor"] = [linear(value) for value in glow]
        listed.append(material)
    binary = bytearray()
    views, accessors, primitives = [], [], []

    def store(data, target, kind, count, extra):
        views.append({"buffer": 0, "byteOffset": len(binary), "byteLength": len(data), "target": target})
        accessors.append({"bufferView": len(views) - 1, "componentType": kind, "count": count, **extra})
        binary.extend(data)
        binary.extend(b"\0" * (-len(binary) % 4))
        return len(accessors) - 1

    for index, name in enumerate(names):
        points, normals, faces = [], [], []
        for material, part_points, part_normals, part_faces in parts:
            if material != name:
                continue
            base = len(points)
            points += [place(point) for point in part_points]
            normals += part_normals
            faces += [tuple(corner + base for corner in face) for face in part_faces]
        low = [min(point[axis] for point in points) for axis in range(3)]
        high = [max(point[axis] for point in points) for axis in range(3)]
        floats = lambda rows: struct.pack(f"<{len(rows) * 3}f", *(value for row in rows for value in row))
        position = store(floats(points), 34962, 5126, len(points), {"type": "VEC3", "min": low, "max": high})
        normal = store(floats(normals), 34962, 5126, len(points), {"type": "VEC3"})
        corners = [corner for face in faces for corner in face]
        indices = store(struct.pack(f"<{len(corners)}H", *corners), 34963, 5123, len(corners), {"type": "SCALAR"})
        primitives.append({"attributes": {"POSITION": position, "NORMAL": normal}, "indices": indices, "material": index})

    out = {
        "asset": {"version": "2.0", "generator": generator},
        "scene": 0,
        "scenes": [{"nodes": [0]}],
        "nodes": [{"name": "model", "mesh": 0}],
        "meshes": [{"name": "model", "primitives": primitives}],
        "materials": listed,
        "accessors": accessors,
        "bufferViews": views,
        "buffers": [{"byteLength": len(binary)}],
    }
    text = json.dumps(out, separators=(",", ":")).encode()
    text += b" " * (-len(text) % 4)
    total = 12 + 8 + len(text) + 8 + len(binary)
    return b"glTF" + struct.pack("<II", 2, total) + struct.pack("<I", len(text)) + b"JSON" + text + struct.pack("<I", len(binary)) + b"BIN\0" + bytes(binary)
