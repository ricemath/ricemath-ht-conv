"""Check the NuGet package of the C# binding: metadata, version and native library.

Usage: check_nupkg.py <package folder> <Cargo.toml> <rid> <library file>
Standard library only. Prints one line per fault and exits 1 when there is a fault.
"""
import re
import sys
import tomllib
import zipfile
from pathlib import Path


def report(faults):
    for fault in faults:
        print("check_nupkg:", fault)
    return 1 if faults else 0


def main(argv):
    folder, cargo, rid, native = Path(argv[1]), Path(argv[2]), argv[3], argv[4]
    version = tomllib.loads(cargo.read_text(encoding="utf-8"))["package"]["version"]
    packages = sorted(folder.glob("*.nupkg"))
    if [p.name for p in packages] != [f"RiceMath.HtConv.{version}.nupkg"]:
        return report([f"expected only RiceMath.HtConv.{version}.nupkg, found {[p.name for p in packages]}"])
    with zipfile.ZipFile(packages[0]) as archive:
        names = archive.namelist()
        nuspec = archive.read("RiceMath.HtConv.nuspec").decode("utf-8")

    def field(tag):
        found = re.search(rf"<{tag}(?: [^>]*)?>([^<]*)</{tag}>", nuspec)
        return found.group(1) if found else None

    faults = []
    expected = {"id": "RiceMath.HtConv", "version": version, "license": "MIT OR Apache-2.0",
                "readme": "README.md", "projectUrl": "https://ricemath.com"}
    for tag, value in expected.items():
        # NuGet writes the project url with a closing slash.
        if (field(tag) or "").rstrip("/") != value.rstrip("/"):
            faults.append(f"nuspec {tag} is {field(tag)!r}, expected {value!r}")
    if not field("description"):
        faults.append("nuspec description is empty")
    if not re.search(r'<repository [^>]*url="https://[^"]+"', nuspec):
        faults.append("nuspec repository url is missing")
    if "<dependency " in nuspec:
        faults.append("the package must have no dependency")
    for needed in ("README.md", "lib/net10.0/RiceMath.HtConv.dll", "lib/net10.0/RiceMath.HtConv.xml",
                   f"runtimes/{rid}/native/{native}"):
        if needed not in names:
            faults.append(f"package file missing: {needed}")
    return report(faults)


sys.exit(main(sys.argv))
