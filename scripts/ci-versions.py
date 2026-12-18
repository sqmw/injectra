"""Emit the project tool versions for CI and local contract checks."""
from pathlib import Path
import re
import tomllib

tools = tomllib.loads((Path(__file__).resolve().parents[1] / "mise.toml").read_text("utf-8"))["tools"]
for name in ("rust", "node"):
    version = tools[name]
    if not re.fullmatch(r"[0-9]+\.[0-9]+\.[0-9]+", version):
        raise ValueError(f"Expected an exact {name} version in mise.toml")
    print(f"{name}={version}")
