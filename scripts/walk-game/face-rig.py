"""Add facial and ponytail controls to the simplified CC0 Sam and Maya GLBs."""

import json
import struct
import sys
from pathlib import Path

CONTROLS = ("upper", "lower", "brow", "jaw", "smile_l", "smile_r", "cheek_l", "cheek_r", "eye_l", "eye_r")


def ramp(x):
    t = min(1, max(0, x))
    return t * t * (3 - 2 * t)


def influence(part, point, maya):
    # Measurements in mm from the simplified skins, before the head bind.
    x, y, z = (v * 1000 for v in point)
    side = "l" if x > 0 else "r"
    if part == "low-poly":
        return {"eye_" + side: 1}
    x = abs(x)
    eye, mouth, front = (1553, 1483, 132) if maya else (1656, 1577, 146)
    if part.startswith("eyebrow"):
        return {"brow": 1}
    if part == "teeth_base":
        return {"jaw": ramp((mouth - y) / 5)}
    if part == "eyelashes01":
        return {"upper" if y >= eye else "lower": 0.9}
    depth = ramp((z - front + 26) / 18)
    if not depth or x > 65 or y < mouth - 69:
        return {}
    cheek = ramp((24 - abs(x - 39)) / 18) * ramp((26 - abs(y - eye + 35)) / 18) * depth
    if y > eye - 21:
        dy = y - eye
        span = ramp((23 - abs(x - 32)) / 12)
        lid = span * ramp((16 - abs(dy)) / 10) * depth
        brow = ramp((13 - abs(dy - 14)) / 9) * span * depth * (1 - lid)
        return {"upper" if dy >= 0 else "lower": lid, "brow": brow, "cheek_" + side: cheek * (1 - lid - brow)}
    smile = ramp((21 - abs(x - 23)) / 17) * ramp((19 - abs(y - mouth)) / 16) * depth
    jaw = ramp((mouth + 2 - y) / 6) * ramp((54 - x) / 30) * depth
    return {
        "smile_" + side: smile,
        "jaw": jaw * (1 - smile),
        "cheek_" + side: cheek * (1 - smile) * (1 - jaw),
    }


def rig(path):
    data = path.read_bytes()
    size = struct.unpack_from("<I", data, 12)[0]
    doc = json.loads(data[20 : 20 + size])
    binary = bytearray(data[28 + size :])
    (skin,) = doc["skins"]
    nodes = doc["nodes"]
    if any(n.get("name") == "face_upper" for n in nodes):
        raise ValueError("Already rigged")
    head = next(i for i, n in enumerate(nodes) if n.get("name") == "head")
    bind = doc["accessors"][skin["inverseBindMatrices"]]
    view = doc["bufferViews"][bind["bufferView"]]
    start = view.get("byteOffset", 0) + bind.get("byteOffset", 0)
    matrices = binary[start : start + bind["count"] * 64]
    maya = "maya" in path.stem
    indices = {}

    def add_joint(parent, control, name, centre=None):
        offset = skin["joints"].index(parent) * 64
        indices[control] = len(skin["joints"])
        skin["joints"].append(len(nodes))
        nodes[parent].setdefault("children", []).append(len(nodes))
        node = {"name": name}
        matrix = list(struct.unpack_from("<16f", matrices, offset))
        if centre is not None:
            # Move the joint origin and cancel it in the inverse bind.
            x, y, z = centre
            pivot = [
                matrix[i] * x + matrix[i + 4] * y + matrix[i + 8] * z + matrix[i + 12]
                for i in range(3)
            ]
            node["translation"] = pivot
            for i, value in enumerate(pivot):
                matrix[i + 12] -= value
        nodes.append(node)
        matrices.extend(struct.pack("<16f", *matrix))

    for control in CONTROLS:
        centre = None
        if control.startswith("eye_"):
            x = 0.0312 if control.endswith("_l") else -0.0312
            y, z = (1.553, 0.117) if maya else (1.657, 0.130)
            centre = (x, y, z)
        add_joint(head, control, "face_" + control, centre)
    if maya:
        # Keep the tip outside the upper back when the head turns.
        # Both influences swing about the same tie in the rest pose.
        spine = next(i for i, n in enumerate(nodes) if n.get("name") == "spine_03")
        for parent, key in [(head, "hair_upper"), (spine, "hair_lower")]:
            add_joint(parent, key, key, (0.0, 1.556, -0.091))
    bind.update(bufferView=len(doc["bufferViews"]), byteOffset=0, count=len(skin["joints"]))
    doc["bufferViews"].append(dict(buffer=0, byteOffset=len(binary), byteLength=len(matrices)))
    binary.extend(matrices)

    def layout(key, kind):
        a = doc["accessors"][key]
        v = doc["bufferViews"][a["bufferView"]]
        if a["componentType"] != kind:
            raise ValueError("Unexpected vertex encoding")
        return v.get("byteOffset", 0) + a.get("byteOffset", 0), v["byteStride"]

    used = set()

    def store(j, w, pairs):
        top = sorted(pairs, reverse=True)[:4]
        total = sum(v for v, _ in top)
        used.update(k for v, k in top if v > 0.1)
        struct.pack_into("<4B", binary, j, *(k for _, k in top))
        struct.pack_into("<4f", binary, w, *(v / total for v, _ in top))

    for mesh in doc["meshes"]:
        part = mesh["name"]
        tail = maya and part == "ponytail01"
        if not tail and part not in ("base", "eyelashes01", "teeth_base", "low-poly") and not part.startswith("eyebrow"):
            continue
        attributes = mesh["primitives"][0]["attributes"]
        pos, ps = layout(attributes["POSITION"], 5126)
        joints, js = layout(attributes["JOINTS_0"], 5121)
        weights, ws = layout(attributes["WEIGHTS_0"], 5126)
        for i in range(doc["accessors"][attributes["POSITION"]]["count"]):
            point = struct.unpack_from("<3f", binary, pos + ps * i)
            if tail:
                # The long cards are separate from the scalp below the tie.
                # Fade from the original rig to the head, then to the chest.
                _, y, z = point
                free = ramp((1.556 - y) / 0.05) * ramp((-z - 0.035) / 0.016)
                if free == 0:
                    continue
                j, w = joints + js * i, weights + ws * i
                ids = struct.unpack_from("<4B", binary, j)
                weights_in = struct.unpack_from("<4f", binary, w)
                lower = ramp((1.51 - y) / 0.13)
                pairs = [(value * (1 - free), k) for value, k in zip(weights_in, ids, strict=True)]
                pairs.extend([(free * (1 - lower), indices["hair_upper"]), (free * lower, indices["hair_lower"])])
                store(j, w, pairs)
                continue
            effect = influence(part, point, maya)
            if sum(effect.values()) <= 0:
                continue
            j, w = joints + js * i, weights + ws * i
            # Split only the head's contribution. Keep the neck blend intact.
            ids = struct.unpack_from("<4B", binary, j)
            values = struct.unpack_from("<4f", binary, w)
            pairs = list(zip(values, ids, strict=True))
            h = skin["joints"].index(head)
            if h not in ids:
                continue
            slot = ids.index(h)
            pairs[slot] = (values[slot] * (1 - sum(effect.values())), h)
            pairs.extend((values[slot] * amount, indices[key]) for key, amount in effect.items())
            store(j, w, pairs)
    if not used.issuperset(indices.values()):
        raise ValueError("Missing control weights")
    doc["buffers"][0]["byteLength"] = len(binary)
    meta = json.dumps(doc, separators=(",", ":")).encode()
    meta += b" " * (-len(meta) % 4)
    header = struct.pack("<4sIIII", b"glTF", 2, 28 + len(meta) + len(binary), len(meta), 0x4E4F534A)
    path.write_bytes(header + meta + struct.pack("<II", len(binary), 0x004E4942) + binary)


if __name__ == "__main__":
    for filename in sys.argv[1:]:
        rig(Path(filename))
