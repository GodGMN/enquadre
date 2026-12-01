"""Fill missing amd64 APT indexes for the 24.04.4 Desktop ISO from its signed release metadata."""
import hashlib
import lzma
from pathlib import Path
import shutil
import subprocess
import sys
from tempfile import TemporaryDirectory
from urllib.request import urlopen


def fetch(url, path):
    with urlopen(url, timeout=90) as response, path.open("wb") as output:
        shutil.copyfileobj(response, output)


def sha256(path):
    with path.open("rb") as stream:
        return hashlib.file_digest(stream, "sha256").hexdigest()


lists = Path(sys.argv[1]) / "var/lib/apt/lists"
snapshot = "https://snapshot.ubuntu.com/ubuntu/20260210T000000Z/dists"
for suite in ["noble", "noble-updates", "noble-security", "noble-backports"]:
    host = "security" if suite == "noble-security" else "archive"
    prefix = f"{host}.ubuntu.com_ubuntu_dists_{suite}_"
    release = lists / (prefix + "InRelease")
    if not release.exists():
        fetch(f"{snapshot}/{suite}/InRelease", release)
    subprocess.run(["gpgv", "--keyring", "/usr/share/keyrings/ubuntu-archive-keyring.gpg", release], check=True)
    records = release.read_text().split("\nSHA256:\n", 1)[1].split("\nSHA512:", 1)[0].splitlines()
    hashes = {parts[2]: parts[0] for line in records if line.startswith(" ") and len(parts := line.split()) == 3}
    for component in ("main", "restricted", "universe", "multiverse"):
        key = f"{component}/binary-amd64/Packages"
        local = lists / (prefix + key.replace("/", "_"))
        if local.exists() and sha256(local) == hashes[key]:
            continue
        with TemporaryDirectory(dir=lists) as scratch:
            archive = Path(scratch) / "Packages.xz"
            digest = hashes[key + ".xz"]
            fetch(f"{snapshot}/{suite}/{component}/binary-amd64/by-hash/SHA256/{digest}", archive)
            if sha256(archive) != digest:
                raise ValueError(f"{suite} {key}.xz checksum mismatch")
            expanded = Path(scratch) / "Packages"
            with lzma.open(archive) as source, expanded.open("wb") as output:
                shutil.copyfileobj(source, output)
            if sha256(expanded) != hashes[key]:
                raise ValueError(f"{suite} {key} checksum mismatch")
            expanded.replace(local)
