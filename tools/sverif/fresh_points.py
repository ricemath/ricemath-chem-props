"""Generate fresh equation checks; never load prohibited upstream property code."""

from __future__ import annotations

import argparse
import datetime
import importlib
import math
from pathlib import Path
import sys

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "tools/oracle"))


def main() -> None:
    """Perturb invented inputs and check freshness in both number types."""
    ap = argparse.ArgumentParser(description=__doc__)
    ap.add_argument("--upstream-src", type=Path)
    args = ap.parse_args()
    if args.upstream_src:
        ap.error("route X is forbidden by current PROVENANCE.md; no upstream code loaded")
    try:
        mp = importlib.import_module("mpmath")
        gf = importlib.import_module("gen_fixtures")
    except ModuleNotFoundError as error:
        raise SystemExit(f"SKIPPED: {error}; use target/sverif-venv with local packages") from error
    for name in ("vapor", "group", "vapor_cs", "dippr", "nasa", "density", "transport",
                 "vaporization", "joback", "group_method", "loader"):
        getattr(gf, name + "_cases")()
    points = []
    for fn in sorted({s[0] for s in gf.SPECS}):
        specs = [s for s in gf.SPECS if s[0] == fn and s[4] is None]
        selected = [specs[0], specs[len(specs) // 2], specs[-1]]
        for number, (key, cid, t, x, _) in enumerate(selected):
            c = {k: list(v) for k, v in gf.CASES[cid].items()}
            if fn == "parse_record":
                # Fresh text and coefficient inputs, retaining the invented form.
                rec = gf.RECORDS[cid].split(";")
                rec[0] = "fresh" + str(number)
                rec[5] = str(float(rec[5]) + 0.125)
                gf.RECORDS[cid] = ";".join(rec)
            elif t is not None:
                t = gf.f32(t * (1 - (number + 1) / 4096))
                if fn == "costald_volume":
                    t = gf.f32(max(t, c["tc"][0] * 0.2501))
            elif x:
                x = [gf.f32(v * (1 + (number + 1) / 4096)) for v in x]
            else:
                c["values"] = [gf.f32(v + (number + 1) / 4096) for v in c["values"]]
            gf.CASES[cid] = c
            result = gf.one_spec((key, cid, t, x, None))["o"]
            for i, value in enumerate(result):
                if not math.isfinite(value):
                    continue
                points.append((key, cid, t, x, i, value))
    date = datetime.date.today().isoformat()
    lines = [f"# generator: tools/sverif/fresh_points.py {date} mpmath {mp.__version__} upstream none",
             "function\tcase\tt\tx\ti\toracle\tupstream"]
    for key, cid, t, x, i, value in points:
        lines.append("\t".join((key, str(cid), gf.fmt(t), ",".join(map(gf.fmt, x)) or "-",
                                str(i), format(value, ".17g"), "-")))
    (ROOT / "tests/sverif/generated/fresh_points.tsv").write_text("\n".join(lines) + "\n")


if __name__ == "__main__":
    main()
