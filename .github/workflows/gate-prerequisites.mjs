import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import {
  chmodSync,
  copyFileSync,
  mkdirSync,
  mkdtempSync,
  readFileSync,
  rmSync,
  symlinkSync,
  writeFileSync,
} from "node:fs";
import { tmpdir } from "node:os";
import { basename, dirname, join, resolve } from "node:path";
import test from "node:test";
import { fileURLToPath } from "node:url";

const repo = fileURLToPath(new URL("../..", import.meta.url));
const gate = readFileSync(new URL("../../tools/gate.sh", import.meta.url), "utf8");
const tools =
  "c++ cargo cc clang-tidy cppcheck g++ gcc go gofumpt goimports golangci-lint mh_lint mh_metric mh_style mkoctfile node octave perl perlcritic perltidy prove python3 R Rscript ruff rustup staticcheck tsc wine x86_64-w64-mingw32-gcc".split(
    " ",
  );
const targets = [
  "thumbv7em-none-eabihf",
  "wasm32-unknown-unknown",
  "x86_64-pc-windows-gnu",
  "aarch64-unknown-linux-gnu",
];
const officeTools = ["eslint", "prettier"];
const officePackages = ["@types/node", "typescript-eslint"];

function sandbox(run) {
  const root = mkdtempSync(join(tmpdir(), "gate-prerequisites-"));
  try {
    run(root);
  } finally {
    rmSync(root, { recursive: true, force: true });
  }
}

function runGate(options = {}) {
  const {
    missingTool,
    missingTarget,
    rustupFails,
    missingModule,
    missingPytest,
    missingComponent,
    missingJs,
  } = options;
  let result;
  sandbox((root) => {
    const bin = join(root, "bin");
    mkdirSync(bin);
    mkdirSync(join(root, "work", "tools"), { recursive: true });
    copyFileSync(
      new URL("../../tools/gate.sh", import.meta.url),
      join(root, "work", "tools", "gate.sh"),
    );
    symlinkSync("/usr/bin/dirname", join(bin, "dirname"));
    symlinkSync("/usr/bin/rm", join(bin, "rm")); // the package step clears target/package before its first cargo call
    for (const name of officePackages) {
      if (name === missingJs) continue;
      mkdirSync(join(bin, ".local/share/ricemath-js-tools/node_modules", name), {
        recursive: true,
      });
    }
    for (const tool of [...tools, ...officeTools]) {
      if (tool === missingTool || tool === missingJs) continue;
      let body = "exit 0";
      if (tool === "cargo") {
        const blocked = missingComponent ?? "";
        body = `if [[ "$2" == --version ]]; then
  [[ "$1" != '${blocked}' ]]; exit $?
fi
echo 'unexpected cargo invocation' >&2
exit 73`;
      }
      if (tool === "rustup") {
        const present = targets.filter((name) => name !== missingTarget);
        body = rustupFails
          ? "exit 9"
          : `printf '%s\\n' ${present.map((name) => `'${name}'`).join(" ")}`;
      }
      if (tool === "perl") body = `[[ "$1" != '-M${missingModule ?? ""}' ]]`;
      if (tool === "python3" && missingPytest) body = `[[ "$1" != -c || "$2" != 'import pytest' ]]`;
      writeFileSync(join(bin, tool), `#!/bin/bash\n${body}\n`);
      chmodSync(join(bin, tool), 0o755);
    }
    result = spawnSync("/bin/bash", ["tools/gate.sh"], {
      cwd: join(root, "work"),
      encoding: "utf8",
      timeout: 5000,
      env: { HOME: bin, PATH: bin },
    });
  });
  return result;
}

function failsEarly(options, message) {
  const result = runGate(options);
  assert.equal(result.error, undefined, String(result.error));
  assert.equal(result.status, 1, result.stdout + result.stderr);
  assert.ok((result.stderr || "").includes(`gate: ERROR: ${message}`), result.stderr);
  assert.doesNotMatch(
    `${result.stdout}${result.stderr}`,
    /SKIPPED|GATE GREEN|unexpected cargo invocation/,
  );
}

for (const tool of tools) {
  test(`missing tool ${tool}`, () => {
    failsEarly({ missingTool: tool }, `required tool ${tool} is not installed`);
  });
}
for (const target of targets) {
  test(`missing target ${target}`, () => {
    failsEarly(
      { missingTarget: target },
      `required Rust target ${target} is not installed (rustup target add ${target})`,
    );
  });
}
test("rustup failure", () =>
  failsEarly({ rustupFails: true }, "cannot list installed Rust targets"));
for (const name of ["FFI::Platypus", "Test2::V0"]) {
  test(`missing Perl module ${name}`, () => {
    failsEarly({ missingModule: name }, `required Perl module ${name} is missing`);
  });
}
test("missing Python module pytest", () => {
  failsEarly({ missingPytest: true }, "required Python module pytest is missing");
});
for (const [command, component] of [
  ["fmt", "rustfmt"],
  ["clippy", "clippy"],
]) {
  test(`missing ${component}`, () => {
    failsEarly(
      { missingComponent: command },
      `required Rust component ${component} is not installed`,
    );
  });
}
for (const name of [...officePackages, ...officeTools]) {
  test(`missing Office.js prerequisite ${name}`, () => {
    const message = officeTools.includes(name)
      ? `required tool ${name} is not installed`
      : `required Office.js package ${name} is missing`;
    failsEarly({ missingJs: name }, message);
  });
}
test("complete prerequisites reach cargo", () => {
  const result = runGate();
  assert.equal(result.status, 73, result.stdout + result.stderr);
  assert.match(result.stderr, /unexpected cargo invocation/);
});

function pinBlock() {
  const start = gate.indexOf('step "workflow actions are pinned by full commit hash"');
  assert.notEqual(start, -1);
  const end = gate.indexOf("\nstep ", start + 1);
  return gate.slice(start, end === -1 ? undefined : end);
}

function checkPins(lines) {
  let result;
  sandbox((root) => {
    if (lines !== null) {
      mkdirSync(join(root, ".github/workflows"), { recursive: true });
      writeFileSync(join(root, ".github/workflows/test.yml"), lines);
    }
    result = spawnSync("/bin/bash", ["-c", `set -euo pipefail\nstep() { :; }\n${pinBlock()}`], {
      cwd: root,
      encoding: "utf8",
      timeout: 5000,
      env: { ...process.env, PATH: `${dirname(process.execPath)}:${process.env.PATH}` },
    });
  });
  return result;
}

const hash = "a".repeat(40);
for (const [name, lines, status] of [
  ["unpinned action", "      - uses: actions/checkout@v4\n", 1],
  ["pinned action", `      - uses: actions/checkout@${hash} # v4.2.2\n`, 0],
  ["pinned action subpath", `        uses: owner/repo/path@${hash} # v1\n`, 0],
  ["short hash", `      - uses: actions/checkout@${"a".repeat(7)} # v4.2.2\n`, 1],
  ["missing tag comment", `      - uses: actions/checkout@${hash}\n`, 1],
  ["no workflows", null, 0],
]) {
  test(name, () => {
    const result = checkPins(lines);
    assert.equal(result.status, status, result.stdout + result.stderr);
  });
}

test("repository workflow folder passes the pin check", () => {
  const result = spawnSync("/bin/bash", ["-c", `set -euo pipefail\nstep() { :; }\n${pinBlock()}`], {
    cwd: repo,
    encoding: "utf8",
    timeout: 5000,
    env: { ...process.env, PATH: `${dirname(process.execPath)}:${process.env.PATH}` },
  });
  assert.equal(result.status, 0, result.stderr);
});

test("tool loop matches the prerequisite list", () => {
  const match = gate.match(/for tool in([\s\S]*?);\s*do\s*\n\s*require_tool/);
  assert.ok(match);
  const listed = match[1].replace(/\\/g, " ").split(/\s+/).filter(Boolean);
  assert.deepEqual(listed, tools);
});

test("skipped lines name only a missing repository file or an optional emulator", () => {
  const skipped = gate.split("\n").filter((line) => line.includes("SKIPPED"));
  assert.deepEqual(
    skipped.map((line) => line.trim()),
    [
      'if [ -z "$C_FILES" ]; then echo "SKIPPED: no C files"',
      'echo "SKIPPED: qemu-aarch64 or aarch64-linux-gnu-gcc is not installed; aarch64 batch tests"',
      'echo "SKIPPED: excel/tools/addin.mjs is not present; functions.json check"',
      'echo "SKIPPED: excel/manifest.xml is not present; manifest check"',
      'echo "SKIPPED: excel/tools/addin.mjs is not present; add-in build"',
    ],
  );
  assert.doesNotMatch(gate, /\bhave(_go|_xll)?\b/);
});

test("XLL harness resolves its library beside the executable and reads repository documents", () => {
  const start = gate.indexOf('step "XLL: UDF harness under wine"');
  assert.notEqual(start, -1);
  const block = gate.slice(start, gate.indexOf(`\nstep "R:`, start));
  sandbox((root) => {
    const bin = join(root, "bin");
    const output = join(root, "target/xll");
    mkdirSync(bin);
    mkdirSync(output, { recursive: true });
    mkdirSync(join(root, "tests/fixtures"), { recursive: true });
    mkdirSync(join(root, "docs"));
    writeFileSync(join(root, "docs/excel-xll.md"), "document check\n");
    for (const name of ["harness.exe", "ricemath_htconv.xll"]) {
      writeFileSync(join(output, name), "");
    }
    writeFileSync(join(bin, "cargo"), "#!/bin/bash\nprintf 'fixture replay\\n'\n");
    writeFileSync(
      join(bin, "wine"),
      `#!${process.execPath}
const fs = require('node:fs');
const args = process.argv.slice(2);
const path = require('node:path');
fs.accessSync(args[0]);
fs.accessSync(path.join(path.dirname(args[0]), args[1]));
fs.accessSync(args[2]);
fs.accessSync(args[3]);
fs.accessSync('docs/excel-xll.md');
process.stdout.write(JSON.stringify({ cwd: process.cwd(), args, prefix: process.env.WINEPREFIX }));
`,
    );
    for (const name of ["cargo", "wine"]) chmodSync(join(bin, name), 0o755);
    const result = spawnSync(
      "/bin/bash",
      ["-c", `set -euo pipefail\nstep() { :; }\nJ='-j 2'\n${block}`],
      {
        cwd: root,
        encoding: "utf8",
        timeout: 5000,
        env: { ...process.env, PATH: `${bin}:${process.env.PATH}` },
      },
    );
    assert.equal(result.status, 0, result.stderr);
    const invocation = JSON.parse(result.stdout);
    assert.equal(invocation.cwd, root);
    assert.equal(invocation.args[1], basename(invocation.args[1]));
    assert.equal(resolve(invocation.cwd, invocation.args[0]), join(output, "harness.exe"));
    assert.equal(
      resolve(dirname(resolve(invocation.cwd, invocation.args[0])), invocation.args[1]),
      join(output, "ricemath_htconv.xll"),
    );
    assert.equal(resolve(invocation.cwd, invocation.args[2]), join(output, "fixture_results.tsv"));
    assert.equal(resolve(invocation.cwd, invocation.args[3]), join(root, "tests/fixtures"));
    assert.equal(invocation.prefix, join(output, "wine"));
  });
});

test("XLL and harness link the GCC runtime statically", () => {
  const start = gate.indexOf("XLL_CC=x86_64-w64-mingw32-gcc");
  const end = gate.indexOf('step "XLL: clang-tidy and cppcheck"', start);
  assert.ok(start >= 0 && end > start);
  sandbox((root) => {
    const bin = join(root, "bin");
    mkdirSync(bin);
    writeFileSync(join(bin, "cargo"), "#!/bin/bash\nexit 0\n");
    writeFileSync(
      join(bin, "x86_64-w64-mingw32-gcc"),
      `#!${process.execPath}
process.stdout.write(JSON.stringify(process.argv.slice(2)) + '\\n');
`,
    );
    for (const name of ["cargo", "x86_64-w64-mingw32-gcc"]) chmodSync(join(bin, name), 0o755);
    const result = spawnSync(
      "/bin/bash",
      ["-c", `set -euo pipefail\nstep() { :; }\nJ='-j 2'\n${gate.slice(start, end)}`],
      {
        cwd: root,
        encoding: "utf8",
        timeout: 5000,
        env: { ...process.env, PATH: `${bin}:${process.env.PATH}` },
      },
    );
    assert.equal(result.status, 0, result.stderr);
    const commands = result.stdout
      .trim()
      .split("\n")
      .map((line) => JSON.parse(line));
    assert.equal(commands.length, 2);
    for (const args of commands) assert.ok(args.includes("-static-libgcc"), JSON.stringify(args));
    assert.ok(commands[0].includes("excel-xll/src/xll.c"));
    assert.ok(commands[1].includes("excel-xll/tests/harness.c"));
  });
});

function releaseBlock() {
  const start = gate.indexOf('step "release files: CITATION.cff and .zenodo.json"');
  assert.notEqual(start, -1);
  const end = gate.indexOf("\nstep ", start + 1);
  return gate.slice(start, end === -1 ? undefined : end);
}

function checkRelease(citation, zenodo) {
  let result;
  sandbox((root) => {
    writeFileSync(join(root, "CITATION.cff"), citation);
    writeFileSync(join(root, ".zenodo.json"), zenodo);
    result = spawnSync("/bin/bash", ["-c", `set -euo pipefail\nstep() { :; }\n${releaseBlock()}`], {
      cwd: root,
      encoding: "utf8",
      timeout: 5000,
    });
  });
  return result;
}

const citation = readFileSync(join(repo, "CITATION.cff"), "utf8");
for (const [name, mutateCitation, mutateZenodo, status] of [
  ["real release files pass", (text) => text, (data) => data, 0],
  ["CITATION filled doi fails", (text) => `${text}\ndoi: "10.1234/example"\n`, (data) => data, 1],
  ["Zenodo filled doi fails", (text) => text, (data) => ({ ...data, doi: "10.1234/example" }), 1],
  [
    "CITATION filled author orcid fails",
    (text) =>
      text.replace('given-names: "Kevin J."', 'given-names: "Kevin J."\n    orcid: "filled"'),
    (data) => data,
    1,
  ],
  [
    "CITATION filled release date fails",
    (text) => `${text}\ndate-released: "2026-12-04"\n`,
    (data) => data,
    1,
  ],
  [
    "Zenodo filled publication date fails",
    (text) => text,
    (data) => ({ ...data, publication_date: "2026-12-04" }),
    1,
  ],
  [
    "Zenodo filled creator orcid fails",
    (text) => text,
    (data) => ({ ...data, creators: [{ name: "Rice, Kevin J.", orcid: "filled" }] }),
    1,
  ],
  ["mismatched titles fail", (text) => text, (data) => ({ ...data, title: "other" }), 1],
  ["wrong Zenodo license fails", (text) => text, (data) => ({ ...data, license: "MIT" }), 1],
  [
    "wrong CFF version fails",
    (text) => text.replace("cff-version: 1.2.0", "cff-version: 1.1.0"),
    (data) => data,
    1,
  ],
  [
    "explicit empty CFF owner fields pass",
    (text) => `${text}\norcid: ""\ndoi: ""\ndate-released: ""\n`,
    (data) => data,
    0,
  ],
]) {
  test(name, () => {
    const zenodo = JSON.parse(readFileSync(join(repo, ".zenodo.json"), "utf8"));
    const result = checkRelease(mutateCitation(citation), JSON.stringify(mutateZenodo(zenodo)));
    assert.equal(result.status, status, result.stdout + result.stderr);
  });
}

test("invalid release JSON fails", () => {
  const result = checkRelease(citation, "{");
  assert.equal(result.status, 1, result.stdout + result.stderr);
});

function packageBlock() {
  const start = gate.indexOf('step "crates.io package: file list and size"');
  assert.notEqual(start, -1);
  const end = gate.indexOf("\nstep ", start + 1);
  return gate.slice(start, end === -1 ? undefined : end);
}

function checkPackage(list, status = 0) {
  let result;
  sandbox((root) => {
    const bin = join(root, "bin");
    mkdirSync(bin);
    writeFileSync(join(root, "list.txt"), list);
    writeFileSync(
      join(bin, "cargo"),
      `#!/bin/sh\ncat "${join(root, "list.txt")}"\nexit ${status}\n`,
    );
    chmodSync(join(bin, "cargo"), 0o755);
    result = spawnSync("/bin/bash", ["-c", `set -euo pipefail\nstep() { :; }\n${packageBlock()}`], {
      cwd: root,
      encoding: "utf8",
      timeout: 5000,
      env: { ...process.env, PATH: `${bin}:${process.env.PATH}` },
    });
  });
  return result;
}

function repositoryList() {
  const home = process.env.HOME ?? "";
  const listed = spawnSync("cargo", ["package", "--list", "--allow-dirty", "--offline"], {
    cwd: repo,
    encoding: "utf8",
    timeout: 30000,
    env: { ...process.env, PATH: `${process.env.PATH}:${home}/.cargo/bin` },
  });
  assert.equal(listed.status, 0, listed.stderr);
  return listed.stdout;
}

test("crates.io package list of this repository passes", () => {
  const result = checkPackage(repositoryList());
  assert.equal(result.status, 0, result.stdout + result.stderr);
  assert.match(result.stdout, /^crates\.io package: \d+ files, archive \d+ bytes$/m);
});

test("crates.io package with an extra path fails and names it", () => {
  const result = checkPackage(`${repositoryList()}tools/gate.sh\n`);
  assert.equal(result.status, 1, result.stdout + result.stderr);
  assert.match(result.stderr, /tools\/gate\.sh/);
});

test("crates.io package without LICENSE-MIT fails", () => {
  const list = repositoryList()
    .split("\n")
    .filter((line) => line !== "LICENSE-MIT")
    .join("\n");
  const result = checkPackage(list);
  assert.equal(result.status, 1, result.stdout + result.stderr);
  assert.match(result.stderr, /LICENSE-MIT/);
});

test("crates.io package fails when cargo fails", () => {
  const result = checkPackage("", 1);
  assert.equal(result.status, 1, result.stdout + result.stderr);
  assert.match(result.stderr, /cargo package --list failed/);
});

function releaseWorkflowProblems(workflow) {
  const problems = [];
  if (/secrets\./.test(workflow)) problems.push("secrets");
  if (/CARGO_REGISTRY_TOKEN/.test(workflow) && (workflow.match(/CARGO_REGISTRY_TOKEN:/g) ?? []).length !== 1)
    problems.push("token count");
  const publish = workflow.indexOf("\n  publish-crate:\n");
  if (publish === -1) return [...problems, "no publish-crate"];
  const check = workflow.slice(0, publish);
  const job = workflow.slice(publish);
  if (/id-token/.test(check)) problems.push("id-token outside publish-crate");
  if (!job.includes("    permissions:\n      contents: read\n      id-token: write\n")) problems.push("id-token");
  if (!job.includes("\n    environment: crates-io\n")) problems.push("environment");
  if (!job.includes("\n    needs: check\n")) problems.push("needs");
  if (!job.includes("\n    if: startsWith(github.ref, 'refs/tags/v')\n")) problems.push("tag condition");
  const step =
    "      - run: cargo publish --locked\n" +
    "        if: steps.exists.outputs.found == 'false'\n" +
    "        env:\n" +
    "          CARGO_REGISTRY_TOKEN: ${{ steps.auth.outputs.token }}\n";
  if (!job.includes(step)) problems.push("publish step form");
  if (!job.includes("        uses: rust-lang/crates-io-auth-action@")) problems.push("auth step");
  return problems;
}

test("release workflow publishes on a v tag with trusted publishing and no stored token", () => {
  const workflow = readFileSync(join(repo, ".github/workflows/release.yml"), "utf8");
  assert.match(workflow, /^name: release$/m);
  assert.match(workflow, /^on:\n  push:\n    tags: \["v\*"\]\n  workflow_dispatch:\n\npermissions:/m);
  assert.doesNotMatch(workflow, /pull_request|schedule|branches/);
  assert.match(workflow, /^permissions:\n  contents: read$/m);
  assert.deepEqual(releaseWorkflowProblems(workflow), []);
  const publish = workflow.indexOf("\n  publish-crate:\n");
  const check = workflow.slice(0, publish);
  const job = workflow.slice(publish);
  assert.match(job, /^    needs: check$/m);
  assert.match(job, /^    environment: crates-io$/m);
  assert.match(job, /^    permissions:\n      contents: read\n      id-token: write\n    steps:/m);
  assert.doesNotMatch(check, /tools\/gate\.sh/);
  assert.match(check, /cargo test --workspace --locked --release/);
  assert.match(check, /test "\$\{GITHUB_REF_NAME\}" = "v\$\{v\}"/);
  assert.match(check, /cargo package --locked/);
  assert.equal(job.match(/if: steps\.exists\.outputs\.found == 'false'/g)?.length, 2);
  const uses = workflow.split("\n").filter((line) => /^\s*(?:-\s*)?uses:/.test(line));
  assert.ok(uses.length >= 4);
  for (const line of uses) {
    assert.match(line, /@[0-9a-f]{40} # v?\S+$/, line);
  }
});

test("release workflow check fails when a stored token, id-token or the environment is misplaced", () => {
  const workflow = readFileSync(join(repo, ".github/workflows/release.yml"), "utf8");
  const token = "CARGO_REGISTRY_TOKEN: ${{ secrets.CARGO_REGISTRY_TOKEN }}";
  const jobLevel = workflow.replace(
    "    environment: crates-io\n",
    `    environment: crates-io\n    env:\n      ${token}\n`,
  );
  assert.notEqual(jobLevel, workflow);
  assert.notDeepEqual(releaseWorkflowProblems(jobLevel), []);
  const secondStep = `${workflow}      - run: echo\n        env:\n          ${token}\n`;
  assert.notDeepEqual(releaseWorkflowProblems(secondStep), []);
  const idInCheck = workflow.replace(
    "  check:\n    runs-on: ubuntu-24.04\n",
    "  check:\n    runs-on: ubuntu-24.04\n    permissions:\n      id-token: write\n",
  );
  assert.notEqual(idInCheck, workflow);
  assert.notDeepEqual(releaseWorkflowProblems(idInCheck), []);
  const noEnvironment = workflow.replace("    environment: crates-io\n", "");
  assert.notEqual(noEnvironment, workflow);
  assert.notDeepEqual(releaseWorkflowProblems(noEnvironment), []);
});

test("CI runs setup, prerequisite tests and the gate on push and pull request", () => {
  const workflow = readFileSync(join(repo, ".github/workflows/ci.yml"), "utf8");
  assert.match(workflow, /^name: gate$/m);
  assert.match(workflow, /^on:\n  push:\n    branches: \[main, 'dev-\*', 'release\/\*\*'\]\n    tags: \['\*\*'\]\n  pull_request:\nconcurrency:$/m);
  assert.match(workflow, /permissions:\n  contents: read/);
  assert.match(workflow, /runs-on: ubuntu-24.04/);
  const commands = [
    "rustup toolchain install 1.100.1 --profile minimal --component clippy,rustfmt",
    "rustup default 1.100.1",
    "bash .github/workflows/gate-setup.sh",
    "node --test .github/workflows/gate-prerequisites.mjs",
    "nice -n 10 tools/gate.sh",
  ];
  let previous = -1;
  for (const command of commands) {
    const index = workflow.indexOf(command);
    assert.ok(index > previous, `missing or unordered command: ${command}`);
    previous = index;
  }
  assert.doesNotMatch(workflow, /dtolnay\/rust-toolchain/);
});

test("CI setup prepares gate tools, targets and locked manifests without running the gate", () => {
  sandbox((root) => {
    const bin = join(root, "bin");
    mkdirSync(bin);
    symlinkSync("/usr/bin/dirname", join(bin, "dirname"));
    symlinkSync("/usr/bin/rm", join(bin, "rm")); // the package step clears target/package before its first cargo call
    for (const name of ["sudo", "rustup", "python3", "npm", "go", "cargo"]) {
      writeFileSync(
        join(bin, name),
        `#!${process.execPath}
process.stdout.write(JSON.stringify([${JSON.stringify(name)}, ...process.argv.slice(2)]) + '\\n');
`,
      );
      chmodSync(join(bin, name), 0o755);
    }
    const result = spawnSync("/bin/bash", [join(repo, ".github/workflows/gate-setup.sh")], {
      encoding: "utf8",
      timeout: 5000,
      env: { ...process.env, PATH: bin },
    });
    assert.equal(result.status, 0, result.stderr);
    const commands = result.stdout
      .trim()
      .split("\n")
      .map((line) => JSON.parse(line));
    assert.deepEqual(commands, [
      ["sudo", "apt-get", "update"],
      [
        "sudo",
        "apt-get",
        "install",
        "-y",
        "build-essential",
        "clang-tidy",
        "cppcheck",
        "gcc-mingw-w64-x86-64",
        "libffi-platypus-perl",
        "octave-dev",
        "libperl-critic-perl",
        "libtest2-suite-perl",
        "octave",
        "perltidy",
        "wine",
        "wine64",
        "r-base",
        "r-cran-testthat",
      ],
      ["rustup", "target", "add", ...targets],
      ["sudo", "npm", "install", "--global", "typescript@5.9.3"],
      [
        "python3",
        "-m",
        "pip",
        "install",
        "--user",
        "--break-system-packages",
        "ruff==0.17.6",
        "pytest==9.2.0",
        "miss_hit==0.9.44",
        "maturin==1.9.6",
      ],
      [
        "npm",
        "install",
        "--prefix",
        process.env.RICEMATH_JS_TOOLS ?? join(process.env.HOME, ".local/share/ricemath-js-tools"),
        "typescript@5.9.3",
        "eslint@9",
        "typescript-eslint@8",
        "prettier@3",
        "@types/node@22",
      ],
      ["go", "install", "mvdan.cc/gofumpt@v0.8.0"],
      ["go", "install", "golang.org/x/tools/cmd/goimports@v0.31.0"],
      ["go", "install", "honnef.co/go/tools/cmd/staticcheck@v0.8.2"],
      ["go", "install", "github.com/golangci/golangci-lint/v2/cmd/golangci-lint@v2.15.0"],
      ["cargo", "fetch", "--locked"],
      ["cargo", "fetch", "--locked", "--manifest-path", "capi/Cargo.toml"],
      ["cargo", "fetch", "--locked", "--manifest-path", "python/pyo3/Cargo.toml"],
    ]);
  });
});

// Programs that the runner image ubuntu-24.04 has already.
const imageTools = new Set("c++ cargo cc dotnet g++ gcc go node perl prove python3 rustup".split(" "));
// Setup text that installs each program that the image lacks.
const installedBy = {
  "clang-tidy": "clang-tidy",
  cppcheck: "cppcheck",
  gofumpt: "mvdan.cc/gofumpt@v",
  goimports: "cmd/goimports@v",
  "golangci-lint": "golangci-lint@v",
  mh_lint: "miss_hit==",
  mh_metric: "miss_hit==",
  mh_style: "miss_hit==",
  mkoctfile: "octave-dev",
  octave: "octave",
  perlcritic: "libperl-critic-perl",
  perltidy: "perltidy",
  R: "r-base",
  Rscript: "r-base",
  ruff: "ruff==",
  staticcheck: "staticcheck@v",
  tsc: "typescript@",
  wine: "wine",
  "x86_64-w64-mingw32-gcc": "gcc-mingw-w64-x86-64",
  eslint: "eslint@",
  prettier: "prettier@",
  maturin: "maturin==",
};

test("every tool that the gate needs is installed by the setup", () => {
  const setup = readFileSync(new URL("./gate-setup.sh", import.meta.url), "utf8");
  const used = new Set([...tools, ...officeTools]);
  for (const match of gate.matchAll(/^\s*require_tool\s+([a-z][\w-]*)\s*$/gm)) used.add(match[1]);
  for (const tool of used) {
    if (imageTools.has(tool)) continue;
    const needle = installedBy[tool];
    assert.ok(needle, `no setup rule for tool ${tool}`);
    assert.ok(setup.includes(needle), `setup does not install tool ${tool}`);
  }
});

test("setup fetches every Cargo.lock of the repository", () => {
  const setup = readFileSync(new URL("./gate-setup.sh", import.meta.url), "utf8");
  const listed = spawnSync("git", ["ls-files", "--", "Cargo.lock", "*/Cargo.lock"], {
    cwd: repo,
    encoding: "utf8",
  });
  assert.equal(listed.status, 0, listed.stderr);
  for (const lock of listed.stdout.split("\n").filter(Boolean)) {
    const manifest = lock.replace(/Cargo\.lock$/, "Cargo.toml");
    const expected =
      manifest === "Cargo.toml"
        ? "cargo fetch --locked\n"
        : `cargo fetch --locked --manifest-path ${manifest}`;
    assert.ok(setup.includes(expected), `setup does not fetch ${lock}`);
  }
});

test("Maven jar workflow publishes only pushed v tags after every native replay", () => {
  const workflow = readFileSync(join(repo, ".github/workflows/maven.yml"), "utf8");
  assert.match(workflow, /on:\n  push:\n    tags: \['v\*'\]\n  workflow_dispatch:/);
  const publish = workflow.slice(workflow.indexOf("\n  publish:\n"));
  assert.match(publish, /needs: replay/);
  assert.match(publish, /if: github.event_name == 'push' && startsWith\(github.ref, 'refs\/tags\/v'\)/);
  assert.match(publish, /environment: maven-central/);
  assert.match(publish, /Missing required Maven Central secret/);
  assert.match(publish, /Version already on Maven Central; skipping publish/);
  assert.match(publish, /if error.code != 404:\n\s+raise/);
  assert.match(publish, /mvn .* -Pcentral -DskipTests deploy/);
  assert.equal((workflow.match(/\bdeploy\b/g) ?? []).length, 1);
  assert.match(publish, /if: steps.version.outputs.needed == 'true'/);
  assert.doesNotMatch(workflow, /uses:.*\.github\/workflows\/|uses: ricemath\//);
  const c = readFileSync(join(repo, ".github/workflows/c-release.yml"), "utf8");
  const pairs = (text) => [...text.matchAll(/- target: (\S+)\n\s+os: (\S+)/g)].map((m) => [m[1], m[2]]);
  // The C archives add level builds (same target and runner) and Windows on ARM64; the Java jar has neither.
  const javaPairs = (text) => pairs(text).filter(([target], i, all) => target !== "aarch64-pc-windows-msvc" && all.findIndex((p) => p[0] === target) === i);
  assert.deepEqual(javaPairs(workflow), javaPairs(c));
  const replay = workflow.slice(workflow.indexOf("\n  replay:\n"), workflow.indexOf("\n  publish:\n"));
  for (const [, runner] of javaPairs(c)) assert.ok(replay.includes(runner), runner);
  assert.match(replay, /name: java-jar/);
  assert.match(replay, /-Djava.library.path=/);
  assert.match(replay, /env -u RICEMATH_HT_CONV_LIB/);
  assert.match(replay, /com.ricemath.htconv.BindingTest/);
  const assembly = workflow.slice(workflow.indexOf("\n  assemble:\n"), workflow.indexOf("\n  replay:\n"));
  assert.match(assembly, /pattern: java-native-\*/);
  assert.match(assembly, /merge-multiple: true/);
  assert.match(assembly, /bash java\/package.sh/);
});

test("Maven Central preflight skips existing versions and rejects server failures", () => {
  const workflow = readFileSync(join(repo, ".github/workflows/maven.yml"), "utf8");
  const script = workflow.match(/          python - <<'PY'\n([\s\S]*?)          PY/)[1].replace(/^          /gm, "");
  const version = readFileSync(join(repo, "Cargo.toml"), "utf8").match(/^version = "([^"]+)"/m)[1];
  for (const [status, tag, success, needed] of [[200, `v${version}`, true, "false"], [404, `v${version}`, true, "true"], [500, `v${version}`, false], [200, "v999", false]]) {
    const fake = `
import io, os, urllib.request, urllib.error
os.environ['TAG'] = '${tag}'
class Output(io.StringIO):
    def close(self):
        print('OUTPUT:' + self.getvalue())
output = Output()
import builtins
original_open = builtins.open
builtins.open = lambda path, *args, **kwargs: output if path == '__output__' else original_open(path, *args, **kwargs)
os.environ['GITHUB_OUTPUT'] = '__output__'
def response(url, **kwargs):
    if ${status} != 200:
        raise urllib.error.HTTPError(url, ${status}, 'test', {}, None)
    return io.BytesIO(b'')
urllib.request.urlopen = response
`;
    const result = spawnSync("python3", ["-c", fake + script], { cwd: repo, encoding: "utf8", timeout: 2000 });
    assert.equal(result.status === 0, success, result.stderr);
    if (success) assert.ok(result.stdout.includes(`needed=${needed}`), result.stdout);
  }
});

test("Maven publishing stops with the missing secret name without exposing values", () => {
  const workflow = readFileSync(join(repo, ".github/workflows/maven.yml"), "utf8");
  const script = workflow.match(/          for key in CENTRAL_USERNAME[\s\S]*?          done/)[0].replace(/^          /gm, "");
  const keys = ["CENTRAL_USERNAME", "CENTRAL_PASSWORD", "MAVEN_GPG_KEY", "MAVEN_GPG_PASSPHRASE"];
  for (const missing of [...keys, null]) {
    const env = Object.fromEntries(keys.map((key) => [key, key === missing ? "" : "test-placeholder"]));
    const result = spawnSync("bash", ["-c", script], { env, encoding: "utf8", timeout: 2000 });
    assert.equal(result.status, missing === null ? 0 : 1, result.stderr);
    if (missing !== null) assert.ok(result.stdout.includes(`Missing required Maven Central secret: ${missing}`));
    assert.ok(!result.stdout.includes("test-placeholder"));
  }
});

test("CI JDK installer selects all runner platforms and verifies the download checksum offline", () => {
  const source = readFileSync(join(repo, "java/ci-jdk.py"), "utf8");
  for (const [system, machine, expectedOS, expectedArch] of [
    ["Linux", "x86_64", "linux", "x64"],
    ["Linux", "aarch64", "linux", "aarch64"],
    ["Darwin", "x86_64", "mac", "x64"],
    ["Darwin", "arm64", "mac", "aarch64"],
    ["Windows", "AMD64", "windows", "x64"],
  ]) {
    const stub = `
import hashlib, io, json, os, pathlib, platform, tempfile, urllib.request, zipfile, tarfile
platform.system = lambda: '${system}'
platform.machine = lambda: '${machine}'
temporary_context = tempfile.TemporaryDirectory()
os.environ['RUNNER_TEMP'] = temporary_context.name
os.environ['GITHUB_ENV'] = temporary_context.name + '/env'
os.environ['GITHUB_PATH'] = temporary_context.name + '/path'
def response(url, **kwargs):
    if 'assets/latest' in url:
        assert 'os=${expectedOS}' in url and 'architecture=${expectedArch}' in url
        return io.BytesIO(json.dumps([{'binary': {'package': {'name': 'jdk-22.zip', 'link': 'https://example.invalid/jdk', 'checksum': hashlib.sha256(b'archive').hexdigest()}}}]).encode())
    return io.BytesIO(b'archive')
urllib.request.urlopen = response
class Archive:
    def __enter__(self): return self
    def __exit__(self, *args): pass
    def extractall(self, path, **kwargs):
        home = pathlib.Path(path) / 'jdk-22'
        if '${system}' == 'Darwin': home = home / 'Contents' / 'Home'
        (home / 'bin').mkdir(parents=True)
zipfile.ZipFile = lambda *args, **kwargs: Archive()
tarfile.open = lambda *args, **kwargs: Archive()
`;
    const check = `
assert 'JAVA_HOME=' in pathlib.Path(os.environ['GITHUB_ENV']).read_text()
assert pathlib.Path(os.environ['GITHUB_PATH']).read_text().strip().endswith('/bin')
`;
    const result = spawnSync("python3", ["-c", stub + "\n" + source + check], { cwd: repo, encoding: "utf8", timeout: 2000 });
    assert.equal(result.status, 0, result.stderr);
    const broken = stub.replace("hashlib.sha256(b'archive').hexdigest()", "'0' * 64");
    const mismatch = spawnSync("python3", ["-c", broken + "\n" + source], { cwd: repo, encoding: "utf8", timeout: 2000 });
    assert.notEqual(mismatch.status, 0);
    assert.match(mismatch.stderr, /JDK archive checksum mismatch/);
  }
});

// Names the jobs that run tools/gate.sh or a cargo or cross test, but whose checkout lacks fetch-depth: 0.
export function jobsWithoutFullHistory(text) {
  const bad = [];
  const jobsAt = text.search(/^jobs:/m);
  if (jobsAt < 0) return bad;
  const parts = text
    .slice(jobsAt)
    .split(/\n(?=  [A-Za-z0-9_-]+:\s*$)/m)
    .slice(1);
  for (const part of parts) {
    const name = part.match(/^ {2}([A-Za-z0-9_-]+):/)[1];
    if (!/tools\/gate\.sh|cargo test|cross test/.test(part)) continue;
    const checkouts = part.split(/\n(?=      - )/).filter((s) => /uses:\s*actions\/checkout@/.test(s));
    if (checkouts.length === 0 || checkouts.some((s) => !/fetch-depth:\s*0\s*$/m.test(s))) bad.push(name);
  }
  return bad;
}

test("test jobs check out the full history", () => {
  for (const file of ["ci.yml", "release-ci.yml"]) {
    const text = readFileSync(new URL(file, import.meta.url), "utf8");
    assert.deepEqual(jobsWithoutFullHistory(text), [], file);
  }
});

test("a test job whose checkout has no fetch-depth is reported", () => {
  const checkout = "      - uses: actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1 # v7.0.1";
  const text = ["jobs:", "  unit:", "    steps:", checkout, "      - run: cargo test", "  other:", "    steps:", checkout, "      - run: echo hi", ""].join("\n");
  assert.deepEqual(jobsWithoutFullHistory(text), ["unit"]);
});
