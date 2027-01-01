set -eu

# Builds in both modes and new-family tests already run in tools/gate.sh:
# "cargo test", "cargo test --no-default-features (no_std mode on the host)",
# and "cargo check --no-default-features for an embedded no_std target".
python3 -I - <<'PY'
import pathlib
import tomllib

manifest = tomllib.loads(pathlib.Path("Cargo.toml").read_text(encoding="utf-8"))
allowed = {"libm", "num_core"}
sections = [manifest, *manifest.get("target", {}).values()]
for section in sections:
    assert not section.get("dev-dependencies"), "core dev-dependencies are forbidden"
    assert not section.get("build-dependencies"), "core build-dependencies are forbidden"
    dependencies = section.get("dependencies", {})
    assert set(dependencies) <= allowed, f"unapproved core dependency: {set(dependencies) - allowed}"
    if "num_core" in dependencies:
        dependency = dependencies["num_core"]
        assert dependency.get("package") == "ricemath-core", "unexpected num_core package"
        assert dependency.get("version") == "0.1.3", "unexpected num_core version"
patch = manifest.get("patch", {}).get("crates-io", {})
assert set(patch) <= {"ricemath-core"}, "unapproved core patch"
if "ricemath-core" in patch:
    assert patch["ricemath-core"] == {"path": "vendor/generated/num-core"}, "unapproved core source"
print("core dependency policy: libm and owner-approved num_core only; no dev/build dependencies")
PY
python3 -I tools/oracle/gen_document_audit.py --check
