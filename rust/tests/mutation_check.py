"""CI only: inject one known regression in a temporary copy; never weaken tests."""
import os
import pathlib
import re
import shutil
import subprocess
import tempfile

root = pathlib.Path(__file__).resolve().parents[1]
target = root / "target"
name = "engine::audit_regressions::split_uses_each_distinct_metric_and_missing_side"
cmd = ["cargo", "test", "--locked", "--lib", name, "--", "--exact"]
env = dict(os.environ, CARGO_TARGET_DIR=str(target))
baseline = subprocess.run(cmd, cwd=root, env=env, check=True, text=True, stdout=subprocess.PIPE, stderr=subprocess.STDOUT)
print(baseline.stdout)
if f"{name} ... ok" not in baseline.stdout or "1 passed; 0 failed" not in baseline.stdout:
    raise SystemExit("Exact original metric test did not run")
with tempfile.TemporaryDirectory(prefix="gmetrics-audit-") as tmp:
    path = pathlib.Path(tmp)
    for filename in ("Cargo.toml", "Cargo.lock"):
        shutil.copy2(root / filename, path / filename)
    shutil.copytree(root / "src", path / "src")
    engine = path / "src" / "engine.rs"
    text = engine.read_text(encoding="utf-8")
    # Match the same exact expression regardless of rustfmt whitespace.
    old = r"core::metric_cell\(\s*clean\s*,\s*&k\s*,\s*1\s*,\s*Kind::Int\s*,?\s*\)"
    new = "core::metric_cell(clean, &k, 0, Kind::Int)"
    changed, count = re.subn(old, new, text)
    if count != 1:
        raise SystemExit("Mutation location changed: update mutation harness without weakening the test")
    engine.write_text(changed, encoding="utf-8")
    run = subprocess.run(cmd, cwd=path, env=env, text=True, stdout=subprocess.PIPE, stderr=subprocess.STDOUT)
    print(run.stdout)
    if run.returncode == 0 or f"{name} ... FAILED" not in run.stdout or "assertion" not in run.stdout or "1 failed" not in run.stdout:
        raise SystemExit("Mutation was not caught by the specified assertion (compile failure is not a pass)")
print("Known incorrect metric binding rejected by unchanged regression test.")

# Second independent audit: a same-length but shifted AdSense range is NOT equivalent.
name = "quality::tests::reject_shifted_ads_range"
cmd = ["cargo", "test", "--locked", "--lib", name, "--", "--exact"]
baseline = subprocess.run(cmd, cwd=root, env=env, check=True, text=True, stdout=subprocess.PIPE, stderr=subprocess.STDOUT)
print(baseline.stdout)
if f"{name} ... ok" not in baseline.stdout or "1 passed; 0 failed" not in baseline.stdout:
    raise SystemExit("Exact original date-range test did not run")
with tempfile.TemporaryDirectory(prefix="gmetrics-date-audit-") as tmp:
    path = pathlib.Path(tmp)
    for filename in ("Cargo.toml", "Cargo.lock"):
        shutil.copy2(root / filename, path / filename)
    shutil.copytree(root / "src", path / "src")
    quality = path / "src" / "quality.rs"
    original = quality.read_text(encoding="utf-8")
    changed, count = re.subn(r"a\.actual\s*==\s*Some\(range\)", "a.actual.is_some()", original)
    if count != 1:
        raise SystemExit("Date-range mutation location changed")
    quality.write_text(changed, encoding="utf-8")
    result = subprocess.run(cmd, cwd=path, env=env, text=True, stdout=subprocess.PIPE, stderr=subprocess.STDOUT)
    print(result.stdout)
    if result.returncode == 0 or f"{name} ... FAILED" not in result.stdout or "shifted range must reject RPM" not in result.stdout or "1 failed" not in result.stdout:
        raise SystemExit("Shifted-range mutation was not caught by the required assertion")
print("Shifted AdSense range mutation rejected.")

# Third audit: independently removing either comparison gate must fail the exact regression.
for test, pattern, replacement, assertion in [
    ("reject_partial_previous_period", r"&&\s*!p\.partial\s*", "", "partial previous period must reject comparison"),
    ("reject_different_period_zones", r"&&\s*c\.zone\s*==\s*p\.zone\s*", "", "different period zones must reject comparison"),
]:
    name = f"quality::third_audit_period_tests::{test}"
    cmd = ["cargo", "test", "--locked", "--lib", name, "--", "--exact"]
    baseline = subprocess.run(cmd, cwd=root, env=env, check=True, text=True, stdout=subprocess.PIPE, stderr=subprocess.STDOUT)
    print(baseline.stdout)
    if f"{name} ... ok" not in baseline.stdout or "1 passed; 0 failed" not in baseline.stdout:
        raise SystemExit("Exact comparison baseline did not run")
    with tempfile.TemporaryDirectory(prefix="gmetrics-period-audit-") as tmp:
        path = pathlib.Path(tmp)
        for filename in ("Cargo.toml", "Cargo.lock"):
            shutil.copy2(root / filename, path / filename)
        shutil.copytree(root / "src", path / "src")
        quality = path / "src" / "quality.rs"
        changed, count = re.subn(pattern, replacement, quality.read_text(encoding="utf-8"))
        if count != 1:
            raise SystemExit("Comparison mutation location changed")
        quality.write_text(changed, encoding="utf-8")
        result = subprocess.run(cmd, cwd=path, env=env, text=True, stdout=subprocess.PIPE, stderr=subprocess.STDOUT)
        print(result.stdout)
        if result.returncode == 0 or f"{name} ... FAILED" not in result.stdout or assertion not in result.stdout or "1 failed" not in result.stdout:
            raise SystemExit("Comparison mutation not caught by required assertion")
    print(f"Comparison mutation rejected: {test}")
