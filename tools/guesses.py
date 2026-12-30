#!/usr/bin/env python3
"""What a bundle of trials rests on, before it goes into a pack (D-060).

    tools/guesses.py packs/northern_1400.toml trials/a.toml trials/b.toml ...

Counts the values that differ from the pack by how well founded the setting is in
docs/settings_guide.toml. A guess ADDED makes the model easier to bend to any curve;
a guess CHANGED should be given its source in the trial. A bundle should not add up to
more guesses than it takes away.
"""
import sys
import tomllib
from pathlib import Path

guide = tomllib.loads((Path(__file__).parent.parent / "docs/settings_guide.toml").read_text())


def leaves(value, path=(), rows=()):
    """Each value with its path, and the names of the rows it lies in."""
    if isinstance(value, dict):
        for key, inner in value.items():
            if key != "name":
                yield from leaves(inner, path + (key,), rows)
    elif isinstance(value, list) and value and isinstance(value[0], dict):
        for n, row in enumerate(value):
            yield from leaves(row, path, rows + (str(row.get("name", n)),))
    else:
        yield path, rows, value


def told(path):
    """The entry in the guide: the longest that fits, a good's name left out."""
    tries = [path] + ([path[:2] + path[3:]] if path[:2] == ("outside", "goods") else [])
    if path[:2] == ("recipe", "upgrades"):
        tries.append(("recipe", "upgrade") + path[2:])
    for t in tries:
        for n in range(len(t), 0, -1):
            entry = guide.get(".".join(t[:n]))
            if isinstance(entry, dict) and "basis" in entry:
                return entry["basis"]
    return "not in the guide"


pack = {(p, r): v for p, r, v in leaves(tomllib.loads(Path(sys.argv[1]).read_text()))}
last = {}
for name in sys.argv[2:]:
    for p, r, v in leaves(tomllib.loads(Path(name).read_text())):
        last[p, r] = (v, name)
found = {}
for (p, r), (v, name) in last.items():
    if pack.get((p, r)) != v:
        kind = "changed" if (p, r) in pack else "added"
        found.setdefault((told(p), kind), []).append(f"{'.'.join(p)} [{', '.join(r)}] {pack.get((p, r), '-')} -> {v}  ({name})")
for (basis, kind), rows in sorted(found.items()):
    print(f"{basis}, {kind}: {len(rows)}")
if ("guess", "added") in found or ("guess", "changed") in found:
    print()
    for kind in ("added", "changed"):
        for row in found.get(("guess", kind), []):
            print(f"guess {kind}: {row}")
