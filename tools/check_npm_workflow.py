"""Check the npm publish workflow (.github/workflows/npm.yml) for the release rules.

Fails, with the file and line, when:
  - an `npm publish` line without `--dry-run` is in a job that a manual run (workflow_dispatch)
    can reach (the job needs `github.ref_type == 'tag'` in its `if:`);
  - the job that publishes has no `environment: npm`;
  - the tag trigger is not `npm-v*`;
  - the tag/version check (npm-v + the version of wasm/js/package.json) is missing;
  - an action is not pinned by a 40-character commit sha.

Standard library only. Offline: reads the file, nothing else.

Usage: check_npm_workflow.py [--self-test] [WORKFLOW_FILE]
"""

import pathlib
import re
import sys

USES = re.compile(r"^\s*(?:-\s*)?uses:\s*(\S+)")
SHA_PIN = re.compile(r"@[0-9a-f]{40}$")
JOB_HEADER = re.compile(r"^  ([A-Za-z0-9_-]+):\s*$")
JOB_KEY = re.compile(r"^    (if|environment):(.*)$")
PUBLISH = re.compile(r"\bnpm publish\b")
TAG_CHECK = re.compile(r"npm-v\$\(.*package\.json")


def parse_jobs(lines: list[str]) -> dict[str, dict]:
    """Return each job with its job-level `if`, `environment` and publish line numbers."""
    jobs: dict[str, dict] = {}
    current = None
    in_jobs = False
    for number, line in enumerate(lines, start=1):
        if line.startswith("jobs:"):
            in_jobs = True
            continue
        if in_jobs and line and not line.startswith((" ", "#")):
            in_jobs = False
        if not in_jobs:
            continue
        header = JOB_HEADER.match(line)
        if header:
            current = header.group(1)
            jobs[current] = {"if": "", "environment": "", "publish": []}
            continue
        if current is None:
            continue
        key = JOB_KEY.match(line)
        if key:
            jobs[current][key.group(1)] = key.group(2).strip()
        if PUBLISH.search(line) and "--dry-run" not in line:
            jobs[current]["publish"].append(number)
    return jobs


def _action_problems(name: str, lines: list[str]) -> list[str]:
    """Return one problem per `uses:` line whose action is not pinned by a 40-character sha."""
    problems = []
    for number, line in enumerate(lines, start=1):
        match = USES.match(line)
        if match and not SHA_PIN.search(match.group(1)):
            problems.append(
                f"{name}:{number}: action {match.group(1)} is not pinned by a 40-character sha"
            )
    return problems


def _tag_problems(name: str, lines: list[str]) -> list[str]:
    """Return the problems with the tag trigger and with the tag/version check."""
    problems = []
    tag_lines = [
        (n, ln) for n, ln in enumerate(lines, start=1) if re.match(r"^\s*tags:", ln)
    ]
    if not tag_lines:
        problems.append(f"{name}:1: no tag trigger; the tag pattern must be npm-v*")
    for number, line in tag_lines:
        if "npm-v*" not in line:
            problems.append(f"{name}:{number}: tag pattern is not npm-v*")
    if not any(TAG_CHECK.search(line) for line in lines):
        problems.append(
            f"{name}:1: tag/version check is missing: the tag must equal npm-v + "
            "the version in wasm/js/package.json"
        )
    return problems


def _publish_problems(name: str, lines: list[str]) -> list[str]:
    """Return the problems with each real publish line: its job needs a tag and environment npm."""
    problems = []
    for job_name, job in parse_jobs(lines).items():
        for number in job["publish"]:
            if "github.ref_type == 'tag'" not in job["if"]:
                problems.append(
                    f"{name}:{number}: npm publish without --dry-run can run on "
                    f"workflow_dispatch (job {job_name} needs github.ref_type == 'tag')"
                )
            if job["environment"] != "npm":
                problems.append(
                    f"{name}:{number}: npm publish has no `environment: npm` (job {job_name})"
                )
    return problems


def check_text(name: str, text: str) -> list[str]:
    """Return one problem string, with file and line, for each rule the workflow text breaks."""
    lines = text.split("\n")
    checks = (_action_problems, _tag_problems, _publish_problems)
    return [problem for check in checks for problem in check(name, lines)]


GOOD = """name: npm
on:
  push:
    tags: ["npm-v*"]
  workflow_dispatch:
permissions:
  contents: read
jobs:
  build-npm:
    runs-on: ubuntu-24.04
    steps:
      - uses: actions/checkout@11bd71901bbe5b1630ceea73d27597364c9af683 # v4.2.2
      - name: Check the tag against the package version
        run: |
          expected="npm-v$(node -p "require('./wasm/js/package.json').version")"
          test "$TAG" = "$expected"
      - name: Dry run (manual run only)
        if: github.event_name == 'workflow_dispatch'
        run: npm publish --dry-run --access public
  publish-npm:
    needs: build-npm
    if: github.ref_type == 'tag' && startsWith(github.ref_name, 'npm-v')
    runs-on: ubuntu-24.04
    environment: npm
    permissions:
      contents: read
      id-token: write
    steps:
      - run: npm publish --provenance --access public
"""


def self_test() -> int:
    """Check each failure case and the good file; return 0 when every case gives its answer."""
    cases = [
        ("good file", GOOD, None),
        (
            "publish runs on workflow_dispatch",
            GOOD.replace(
                "    if: github.ref_type == 'tag' && startsWith(github.ref_name, 'npm-v')\n",
                "",
            ),
            "workflow_dispatch",
        ),
        (
            "publish job without environment npm",
            GOOD.replace("    environment: npm\n", ""),
            "environment: npm",
        ),
        (
            "tag pattern not npm-v*",
            GOOD.replace('tags: ["npm-v*"]', 'tags: ["v*"]'),
            "npm-v*",
        ),
        ("tag/version check missing", GOOD.replace("npm-v$(", "x$("), "tag/version"),
        (
            "action not pinned by sha",
            GOOD.replace("@11bd71901bbe5b1630ceea73d27597364c9af683", "@v4"),
            "40-character sha",
        ),
    ]
    failed = False
    for label, text, expect in cases:
        found = check_text("self-test", text)
        if expect is None and found:
            print(f"self-test FAILED: {label}: unexpected problems {found}")
            failed = True
        elif expect is not None and not any(expect in problem for problem in found):
            print(
                f"self-test FAILED: {label}: no problem mentions {expect!r}; got {found}"
            )
            failed = True
    if failed:
        return 1
    print("self-test passed")
    return 0


def main(argv: list[str]) -> int:
    """Run the self-test or check one workflow file; return the process exit status."""
    if argv[:1] == ["--self-test"]:
        return self_test()
    if len(argv) != 1:
        print(__doc__, file=sys.stderr)
        return 2
    path = argv[0]
    text = pathlib.Path(path).read_text(encoding="utf-8")
    problems = check_text(path, text)
    for problem in problems:
        print(problem, file=sys.stderr)
    return 1 if problems else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
