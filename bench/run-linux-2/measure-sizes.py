"""Measure APT's install plan against a stock desktop image. Run inside a disposable Ubuntu container."""
import argparse
import concurrent.futures
import hashlib
import json
import os
import re
from pathlib import Path
import shlex
import subprocess
import tarfile
from urllib.parse import urlparse
from urllib.request import urlopen


def measure_package(entry, cache, snapshot):
    url, filename, length, digest = entry
    package = cache / filename
    path = urlparse(url).path
    url = url.replace("http://", "https://", 1)
    if "/ubuntu/" in path and "/pool/" in path:
        # Keep versions that have since disappeared from the distribution mirrors.
        url = f"https://snapshot.ubuntu.com/ubuntu/{snapshot}/pool/" + path.split("/pool/", 1)[1]
    cached = package.is_file()
    if cached:
        payload = package.read_bytes()
    else:
        with urlopen(url, timeout=90) as response:
            payload = response.read()
    sha256 = hashlib.sha256(payload).hexdigest()
    if len(payload) != int(length) or digest != "SHA256:" + sha256:
        raise ValueError(f"{filename} differs from the ISO index")
    if not cached:
        package.write_bytes(payload)
    # As in the existing benchmark, count the logical length of each installed regular file.
    with subprocess.Popen(["dpkg-deb", "--fsys-tarfile", package], stdout=subprocess.PIPE) as proc:
        with tarfile.open(fileobj=proc.stdout, mode="r|") as archive:
            sizes = {}
            for member in archive:
                if member.isfile():
                    sizes[member.name] = member.size
                elif member.islnk():
                    sizes[member.name] = sizes[member.linkname]
        # tarfile stops at the end marker. Drain dpkg's block padding before waiting.
        proc.stdout.read()
        if proc.wait():
            raise ValueError(f"Could not read {filename}")
    return dict(package=filename, download_bytes=len(payload), disk_bytes=sum(sizes.values()),
                sha256=sha256)


def portable(archive):
    with tarfile.open(archive) as tar:
        disk = sum(member.size for member in tar if member.isfile())
    return dict(tool="enquadre", download_bytes=archive.stat().st_size, disk_bytes=disk,
                sha256=hashlib.sha256(archive.read_bytes()).hexdigest())


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("work", type=Path, help="directory with extracted casper/ and image/ (see size-record.md)")
    parser.add_argument("published", type=Path, help="published 0.1.7 amd64 tar.gz")
    parser.add_argument("candidate", type=Path, help="candidate amd64 tar.xz")
    parser.add_argument("--desktop", choices=["ubuntu", "mint"], required=True)
    args = parser.parse_args()
    ubuntu = args.desktop == "ubuntu"
    desktop = "Ubuntu 24.04.4 default GNOME desktop" if ubuntu else "Mint 22.3 Cinnamon"
    snapshot = "20260210T000000Z" if ubuntu else "20260109T000000Z"
    work = args.work.resolve()
    image = work / "image"
    cache = work / "debs"
    cache.mkdir(exist_ok=True)
    removed = set() if ubuntu else set((work / "casper/filesystem.manifest-remove").read_text().split())
    status = (image / "var/lib/dpkg/status").read_text().strip().split("\n\n")
    status = [p for p in status if p.splitlines()[0].removeprefix("Package: ") not in removed]
    (work / "installed-status").write_text("\n\n".join(status) + "\n")
    conf = work / "apt.conf"
    conf.write_text(f'''Dir::Etc "{image}/etc/apt";
Dir::State "{image}/var/lib/apt";
Dir::State::status "{work}/installed-status";
Dir::Cache "{work}";
Dir::Cache::pkgcache "";
Dir::Cache::srcpkgcache "";
Dir::Log "{work}";
APT::Architecture "amd64";
APT::Architectures {{ "amd64"; "i386"; }};
''')
    env = dict(os.environ, APT_CONFIG=str(conf), LC_ALL="C")
    if ubuntu and not any((image / "var/lib/apt/lists").glob("*_binary-amd64_Packages*")):
        raise ValueError("Fetch the image-date APT lists as described in size-record.md")
    def install_plan(*targets):
        output = subprocess.check_output(
            ["apt-get", "-o", "Acquire::ForceHash=SHA256", "--print-uris", "--assume-yes", "install", *targets],
            env=env, text=True)
        changes = re.search(r"^0 upgraded, (\d+) newly installed, 0 to remove\b", output, re.MULTILINE)
        if not changes:
            raise ValueError(f"{targets} require measuring replacements or removals")
        plan = [tuple(shlex.split(line)) for line in output.splitlines() if line.startswith("'")]
        if not plan or len(plan) != int(changes[1]):
            raise ValueError(f"Incomplete install plan for {targets}")
        return plan

    plans = {tool: install_plan(tool) for tool in ["ksnip", "flameshot", "shutter", "kde-spectacle"]}
    # ELF dependencies and the graphics, font and desktop services used by the Linux build.
    runtime = {"libc6", "libgcc-s1", "libxkbcommon0", "libxkbcommon-x11-0", "libxcb1",
               "libvulkan1", "libfontconfig1", "libfreetype6", "libx11-6", "libwayland-client0",
               "xdg-desktop-portal", "xdg-utils", "libnotify-bin"}
    installed = {p.splitlines()[0].removeprefix("Package: ") for p in status
                 if "Status: install ok installed" in p.splitlines()}
    missing = sorted(runtime - installed)
    if missing:
        plans["enquadre"] = install_plan(*missing)
    entries = sorted(set().union(*plans.values()))
    with concurrent.futures.ThreadPoolExecutor(5) as pool:
        packages = dict(zip(entries, pool.map(lambda e: measure_package(e, cache, snapshot), entries)))
    rows = []
    extra = [packages[entry] for entry in plans.pop("enquadre", [])]
    for tool, plan in plans.items():
        closure = [packages[entry] for entry in plan]
        version = next(p["package"].split("_")[1] for p in closure if p["package"].startswith(tool + "_"))
        rows.append(dict(tool=tool, version=version, download_bytes=sum(p["download_bytes"] for p in closure),
                         disk_bytes=sum(p["disk_bytes"] for p in closure), packages=closure))
    published = portable(args.published)
    candidate = portable(args.candidate)
    candidate.update(version="0.1.7 size candidate", source="dist/linux/" + args.candidate.name)
    published.update(version="0.1.7", source="https://github.com/Microck/enquadre/releases/download/v0.1.7/" + args.published.name)
    candidate["packages"] = [dict(package=args.candidate.name, download_bytes=candidate["download_bytes"],
                                  disk_bytes=candidate["disk_bytes"], sha256=candidate["sha256"]), *extra]
    for field in ("download_bytes", "disk_bytes"):
        candidate[field] += sum(p[field] for p in extra)
        published[field] += sum(p[field] for p in extra)
    print(json.dumps(dict(
        method=f"{desktop} amd64. Each APT plan starts from the same installed image. "
               "Download sums the new .deb files including default recommendations. Disk sums regular-file "
               "payload bytes for those packages. Enquadre uses the portable archive plus any missing runtime "
               "packages. Optional OCR, caches and filesystem overhead are excluded. "
               "See size-record.md for the image checksum, scope and AppImage alternative.",
        tools=[candidate, *rows], baseline=published), indent=2))


if __name__ == "__main__":
    main()
