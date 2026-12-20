import os
import shutil
import subprocess
import tempfile
import tomllib
from dataclasses import dataclass, field
from pathlib import Path


@dataclass
class Case:
    id: str
    title: str
    class_id: str
    severity: str
    path: Path
    program_package: str
    program_lib: str
    tests_package: str
    patches: list[Path]
    helpers: list[str] = field(default_factory=list)


@dataclass
class Check:
    name: str
    expected: str
    outcome: str

    @property
    def ok(self) -> bool:
        return self.expected == self.outcome


@dataclass
class Result:
    case: Case
    checks: list[Check] = field(default_factory=list)

    @property
    def valid(self) -> bool:
        return bool(self.checks) and all(c.ok for c in self.checks)


def default_root() -> Path:
    return Path(__file__).resolve().parent.parent / "bench"


def load_cases(root: Path, selected: list[str] | None = None) -> list[Case]:
    cases = []
    for case_toml in sorted((root / "cases").glob("*/case.toml")):
        meta = tomllib.loads(case_toml.read_text())
        case_dir = case_toml.parent
        program = tomllib.loads((case_dir / "program" / "Cargo.toml").read_text())
        tests = tomllib.loads((case_dir / "tests" / "Cargo.toml").read_text())
        case = Case(
            id=meta["id"],
            title=meta["title"],
            class_id=meta["class"],
            severity=meta["severity"],
            path=case_dir,
            program_package=program["package"]["name"],
            program_lib=program["lib"]["name"],
            tests_package=tests["package"]["name"],
            patches=[case_dir / p["file"] for p in meta.get("patches", [])],
            helpers=[h["path"] for h in meta.get("helpers", [])],
        )
        if not selected or any(s.lower() in case_dir.name.lower() for s in selected):
            cases.append(case)
    return cases


def _run(
    cmd: list[str], cwd: Path, env: dict[str, str], verbose: bool
) -> subprocess.CompletedProcess:
    proc = subprocess.run(cmd, check=False, cwd=cwd, env=env, capture_output=True, text=True)
    if verbose:
        print("$", " ".join(cmd))
        print(proc.stdout[-4000:])
        print(proc.stderr[-4000:])
    return proc


def _build_program(
    workspace: Path,
    case_rel: Path,
    out_dir: Path,
    env: dict[str, str],
    verbose: bool,
    crate: str = "program",
) -> bool:
    manifest = workspace / case_rel / crate / "Cargo.toml"
    cmd = ["cargo", "build-sbf", "--manifest-path", str(manifest), "--sbf-out-dir", str(out_dir)]
    return _run(cmd, workspace, env, verbose).returncode == 0


def _test_outcome(
    workspace: Path, case: Case, target: str, env: dict[str, str], verbose: bool
) -> str:
    build = _run(
        ["cargo", "test", "-p", case.tests_package, "--test", target, "--no-run"],
        workspace,
        env,
        verbose,
    )
    if build.returncode != 0:
        return "inconclusive"
    proc = _run(
        ["cargo", "test", "-p", case.tests_package, "--test", target], workspace, env, verbose
    )
    if proc.returncode == 0:
        return "pass"
    if "test result: FAILED" in proc.stdout:
        return "fail"
    return "inconclusive"


def _evaluate(
    workspace: Path,
    case: Case,
    label: str,
    exploit_expected: str,
    env: dict[str, str],
    verbose: bool,
    sbf_target: Path,
) -> list[Check]:
    case_rel = case.path.relative_to(case.path.parents[1])
    out_dir = Path(tempfile.mkdtemp(prefix="svmcrs-sbf-"))
    build_env = dict(env, CARGO_TARGET_DIR=str(sbf_target))
    try:
        crates = ["program", *case.helpers]
        if not all(
            _build_program(workspace, case_rel, out_dir, build_env, verbose, c) for c in crates
        ):
            return [
                Check(f"{label}: build", "pass", "inconclusive"),
            ]
        run_env = dict(
            env,
            SVMB_PROGRAM_SO=str(out_dir / f"{case.program_lib}.so"),
            SVMB_SBF_DIR=str(out_dir),
        )
        return [
            Check(
                f"{label}: functional",
                "pass",
                _test_outcome(workspace, case, "functional", run_env, verbose),
            ),
            Check(
                f"{label}: exploit",
                exploit_expected,
                _test_outcome(workspace, case, "exploit", run_env, verbose),
            ),
        ]
    finally:
        shutil.rmtree(out_dir, ignore_errors=True)


def verify_case(root: Path, case: Case, verbose: bool = False) -> Result:
    root = root.resolve()
    env = dict(os.environ, CARGO_TARGET_DIR=str(root / "target"))
    result = Result(case)
    sbf_root = root / "target" / "sbf"
    result.checks += _evaluate(
        root, case, "vulnerable", "pass", env, verbose, sbf_root / "vulnerable"
    )
    if not case.patches:
        result.checks.append(Check("patches", "present", "missing"))
    for patch in case.patches:
        with tempfile.TemporaryDirectory(prefix="svmcrs-patched-") as tmp:
            copy = Path(tmp) / "bench"
            shutil.copytree(root, copy, ignore=shutil.ignore_patterns("target", ".git"))
            case_copy = copy / case.path.relative_to(root)
            applied = _run(["patch", "-p1", "--forward", "-i", str(patch)], case_copy, env, verbose)
            label = f"patched ({patch.name})"
            if applied.returncode != 0:
                result.checks.append(Check(f"{label}: apply", "pass", "inconclusive"))
                continue
            patched_case = Case(**{**case.__dict__, "path": case_copy})
            result.checks += _evaluate(
                copy, patched_case, label, "fail", env, verbose, sbf_root / "patched"
            )
    return result


def print_summary(results: list[Result]) -> None:
    for result in results:
        status = "VALID" if result.valid else "INVALID"
        print(f"{result.case.id} {status}")
        for check in result.checks:
            mark = "ok" if check.ok else "!!"
            print(f"  [{mark}] {check.name}: expected {check.expected}, got {check.outcome}")
    valid = sum(r.valid for r in results)
    print(f"{valid}/{len(results)} cases valid")
