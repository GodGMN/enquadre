"""Print the eight benchmark columns after copying either host's results locally."""
import argparse
import json
from pathlib import Path
from statistics import median

parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("platform", choices=["mac", "linux"])
parser.add_argument("results", type=Path)
args = parser.parse_args()
bench = Path(__file__).resolve().parents[1]


def rows(path, count, index):
    if not path.is_file():
        return []
    parsed = [json.loads(line) for line in path.read_text().splitlines() if line]
    if [row.get(index) for row in parsed] != list(range(count)):
        return []
    return parsed


def middle(values):
    return median(values) if values and all(isinstance(v, (int, float)) for v in values) else None


def cell(value, unit):
    if value is None:
        return "-"
    return f"{value:.1f} {unit}"


print("| Tool | Shortcut to capture screen | First press | Memory at idle | Editor opens in | Memory while editing | Memory after closing editor | Download | Disk |")
print("| --- | --- | --- | --- | --- | --- | --- | --- | --- |")
verified = args.results / "packages.tsv"
installed = dict(line.split("\t") for line in verified.read_text().splitlines()) if verified.exists() else {}
for tool in json.loads((bench / f"{args.platform}-sizes.json").read_text())["tools"]:
    name = {"CleanShot X": "cleanshot", "kde-spectacle": "spectacle"}.get(tool["tool"], tool["tool"].lower())
    pattern = rows(args.results / f"{name}-pattern.jsonl", 21, "run")
    mem = rows(args.results / f"{name}-mem.jsonl", 12, "sample")
    if args.platform == "linux":
        prior = bench / "run-linux-laptop"
        # Enquadre's published row used the native build. The other rows used the laptop suite.
        if not pattern:
            old = prior / ("native-x11/native-21.jsonl" if name == "enquadre" else f"{name}-pattern.jsonl")
            pattern = rows(old, 21, "run")
        if not mem:
            mem = rows(prior / f"{name}-mem.jsonl", 12, "sample")
    warm = [r["frozen"] if r["closed"] != "still-open" else None for r in pattern[1:]]
    first = pattern[0].get("frozen") if pattern and pattern[0]["closed"] != "still-open" else None
    idle = middle([r["mb"] for r in mem]) if mem and all(r["processes"] for r in mem) else None
    editors = rows(args.results / f"{name}-editor.jsonl", 11, "run")[1:]
    if not all(r.get("closed") for r in editors):
        editors = []
    package_version = tool["version"]
    version = installed.get(tool["tool"], package_version)
    suffix = " (archive version)" if args.platform == "linux" and name != "enquadre" and tool["tool"] not in installed else ""
    cells = [f'{tool["tool"]} {version}{suffix}', cell(middle(warm), "ms"), cell(first, "ms"), cell(idle, "MiB")]
    for field, unit in [("ms", "ms"), ("editor_mb", "MiB"), ("after_mb", "MiB")]:
        cells.append(cell(middle([r.get(field) for r in editors]), unit))
    for field in ("download_bytes", "disk_bytes"):
        size = tool[field] if version == package_version else None
        cells.append(cell(size / 1048576 if size is not None else None, "MiB"))
    print("| " + " | ".join(cells) + " |")
