"""Compare the compiled Rust report inventory with the actual Python definitions.

The split-daily Python method overrides its configuration's metric list. Read that
literal from the method's AST rather than importing the Google/Tkinter application.
This tests report definitions, not live API results or every execution branch.
"""
import ast
import importlib.util
import json
import pathlib
import subprocess

ROOT = pathlib.Path(__file__).resolve().parents[2]


def python_inventory():
    path = ROOT / "analytics_tool" / "config.py"
    spec = importlib.util.spec_from_file_location("python_reference_config", path)
    config = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(config)
    source = ast.parse((ROOT / "analytics_tool" / "google_api.py").read_text(encoding="utf-8"))
    functions = [
        n for n in ast.walk(source)
        if isinstance(n, ast.FunctionDef) and n.name == "ga_split_daily"
    ]
    if len(functions) != 1:
        raise AssertionError("Python split daily implementation changed")
    definitions = [
        ast.literal_eval(n.value)
        for n in functions[0].body
        if isinstance(n, ast.Assign)
        and any(isinstance(t, ast.Name) and t.id == "rep" for t in n.targets)
    ]
    if len(definitions) != 1:
        raise AssertionError("Python effective split daily definition changed")
    split_daily = definitions[0]
    result = []
    for source, reports in [
        ("ga", config.GA_REPORTS),
        ("sc", config.SC_REPORTS),
        ("ad", config.AD_REPORTS),
    ]:
        for report in reports:
            special = report.get("special")
            effective = dict(report)
            if special == "split_daily":
                effective.update(split_daily)
            if source == "ga":
                metrics = effective["mets"]
            elif source == "sc":
                metrics = ["clicks", "impressions", "ctr", "position"]
            else:
                metrics = [m[0] for m in effective.get("mets", config.AD_METS)]
            result.append({
                "source": source,
                "name": effective["name"],
                "dims": effective["dims"],
                "metrics": metrics,
                "compare": effective.get("compare", True),
                "order_dim": effective.get("order_dim", False),
                "special": special,
            })
    # Combined is an application-level computed report, not a standalone request.
    result.append({
        "source": "combo", "name": config.COMBO_NAME, "dims": ["date"],
        "metrics": [], "compare": False, "order_dim": True, "special": "combined",
    })
    return result


def main():
    expected = python_inventory()
    actual = json.loads(subprocess.check_output(
        ["cargo", "run", "--quiet", "--locked", "--example", "report_inventory"],
        cwd=ROOT / "rust", encoding="utf-8",
    ))
    if len(expected) != 33 or len(actual) != 33:
        raise AssertionError(f"Report count mismatch: Python {len(expected)}, Rust {len(actual)}")
    for i, (python, rust) in enumerate(zip(expected, actual), 1):
        if python != rust:
            raise AssertionError(
                f"Report {i} mismatch:\nPython {python!r}\nRust {rust!r}"
            )
    print("33/33 compiled Rust report definitions match the Python reference "
          "(names, sources, dimensions, metric order, comparison, ordering, special handlers).")


if __name__ == "__main__":
    main()
