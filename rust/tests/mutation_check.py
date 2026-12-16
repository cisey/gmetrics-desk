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
subprocess.run(cmd, cwd=root, env=env, check=True)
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
