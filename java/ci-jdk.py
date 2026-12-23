"""Install Temurin 22 into the CI runner temporary directory (never used by the gate)."""

import hashlib
import json
import os
import platform
import tarfile
import urllib.request
import zipfile
from pathlib import Path


def fetch(address: str, timeout: int) -> bytes:
    """Return the bytes at an https address; refuse any other scheme."""
    if not address.startswith("https://"):
        message = f"refusing non-https URL: {address}"
        raise SystemExit(message)
    opener = urllib.request.build_opener(urllib.request.HTTPSHandler)
    with opener.open(address, timeout=timeout) as response:
        return response.read()


system = {"Linux": "linux", "Darwin": "mac", "Windows": "windows"}[platform.system()]
machine = platform.machine().lower()
arch = "aarch64" if machine in {"arm64", "aarch64"} else "x64"
url = f"https://api.adoptium.net/v3/assets/latest/22/hotspot?architecture={arch}&image_type=jdk&os={system}&vendor=eclipse"
package = json.loads(fetch(url, 60))[0]["binary"]["package"]
root = Path(os.environ["RUNNER_TEMP"]) / "htconv-jdk"
root.mkdir(exist_ok=True)
archive = root / package["name"]
archive.write_bytes(fetch(package["link"], 120))
if hashlib.sha256(archive.read_bytes()).hexdigest() != package["checksum"]:
    message = "JDK archive checksum mismatch"
    raise SystemExit(message)
if system == "windows":
    with zipfile.ZipFile(archive) as contents:
        for name in contents.namelist():
            contents.extract(name, root)
else:
    with tarfile.open(archive) as contents:
        for member in contents:
            contents.extract(member, root, filter="data")
home = (
    next(root.glob("jdk-*/Contents/Home"))
    if system == "mac"
    else next(p for p in root.glob("jdk-*") if p.is_dir())
)
with Path(os.environ["GITHUB_ENV"]).open("a", encoding="utf-8") as output:
    output.write(f"JAVA_HOME={home}\n")
with Path(os.environ["GITHUB_PATH"]).open("a", encoding="utf-8") as output:
    output.write(f"{home / 'bin'}\n")
