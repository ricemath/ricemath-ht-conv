"""Install Temurin 22 into the CI runner temporary directory (never used by the gate)."""

import hashlib
import json
import os
import platform
import tarfile
import urllib.request
import zipfile
from pathlib import Path

system = {"Linux": "linux", "Darwin": "mac", "Windows": "windows"}[platform.system()]
machine = platform.machine().lower()
arch = "aarch64" if machine in {"arm64", "aarch64"} else "x64"
query = f"architecture={arch}&image_type=jdk&os={system}&vendor=eclipse"
with urllib.request.urlopen(
    f"https://api.adoptium.net/v3/assets/latest/22/hotspot?{query}", timeout=60
) as response:
    package = json.load(response)[0]["binary"]["package"]
root = Path(os.environ["RUNNER_TEMP"]) / "htconv-jdk"
root.mkdir(exist_ok=True)
archive = root / package["name"]
with urllib.request.urlopen(
    "https://" + package["link"].removeprefix("https://"), timeout=120
) as response:
    archive.write_bytes(response.read())
if hashlib.sha256(archive.read_bytes()).hexdigest() != package["checksum"]:
    message = "JDK archive checksum mismatch"
    raise SystemExit(message)
if system == "windows":
    with zipfile.ZipFile(archive) as bundle:
        unpack = bundle.extractall  # zipfile strips absolute and .. parts from member names
        unpack(root)
else:
    with tarfile.open(archive) as contents:
        contents.extractall(root, filter="data")
home = (
    next(root.glob("jdk-*/Contents/Home"))
    if system == "mac"
    else next(p for p in root.glob("jdk-*") if p.is_dir())
)
with Path(os.environ["GITHUB_ENV"]).open("a", encoding="utf-8") as output:
    output.write(f"JAVA_HOME={home}\n")
with Path(os.environ["GITHUB_PATH"]).open("a", encoding="utf-8") as output:
    output.write(f"{home / 'bin'}\n")
