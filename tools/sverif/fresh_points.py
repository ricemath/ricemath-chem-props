"""Generate fresh equation checks from the permitted oracle, with explicit missing-tool status."""

from __future__ import annotations

import argparse
import datetime as dt
import importlib
import sys
from pathlib import Path
from typing import TYPE_CHECKING

if TYPE_CHECKING:
    from types import ModuleType

ROOT = Path(__file__).resolve().parents[2]
DEST = ROOT / "tests/sverif/generated/fresh_points.tsv"
sys.path.insert(0, str(ROOT / "tools/oracle"))


def generate(gf: ModuleType) -> list[str]:
    """Perturb temperatures or extra inputs of existing invented cases."""
    # Dynamic imports retain the oracle's exact representation and second route.
    rows = []
    for name in (
        "vapor",
        "group",
        "vapor_cs",
        "dippr",
        "nasa",
        "density",
        "transport",
        "vaporization",
        "joback",
        "group_method",
        "loader",
    ):
        getattr(gf, name + "_cases")()
    for fn in sorted({s[0] for s in gf.SPECS}):
        specs = [s for s in gf.SPECS if s[0] == fn and s[4] is None]
        for number, spec in enumerate([specs[0], specs[len(specs) // 2], specs[-1]]):
            key, cid, old_t, old_x, _ = spec
            t = None if old_t is None else gf.f32(old_t * (1 - (number + 1) / 4096))
            x = [gf.f32(v * (1 + (number + 1) / 4096)) for v in old_x]
            if fn == "costald_volume":
                assert t is not None, "COSTALD requires a temperature"
                t = gf.f32(max(t, gf.CASES[cid]["tc"][0] * 0.2501))
            record = "-"
            if fn == "group_sum":
                x = [gf.f32(v + (number + 1) / 4096) for v in gf.CASES[cid]["values"]]
                gf.CASES[cid]["values"] = x
            if fn == "parse_record":
                fields = gf.RECORDS[cid].split(";")
                fields[0] = "fresh" + str(number)
                fields[5] = str(float(fields[5]) + 0.125)
                record = ";".join(fields)
                gf.RECORDS[cid] = record
            fresh = (key, cid, t, x, None)
            assert fn in {"group_sum", "parse_record"} or fresh not in gf.SPECS, fresh
            for i, value in enumerate(gf.one_spec(fresh)["o"]):
                inputs = [key, str(cid), gf.fmt(t), ",".join(map(gf.fmt, x)) or "-"]
                outputs = [str(i), format(value, ".17g"), "-", record]
                rows.append("\t".join([*inputs, *outputs]))
    return rows


def main() -> None:
    """Write generated values or an explicit unavailable header without invented references."""
    ap = argparse.ArgumentParser(description=__doc__)
    ap.add_argument("--upstream-src", type=Path)
    args = ap.parse_args()
    if args.upstream_src:
        ap.error("route X is forbidden by current PROVENANCE.md; no upstream code loaded")
    date = dt.datetime.now(dt.UTC).date().isoformat()
    try:
        mp = importlib.import_module("mpmath")
        gf = importlib.import_module("gen_fixtures")
    except ModuleNotFoundError as error:
        version, rows = "unavailable", ["# SKIPPED: fresh O/S unavailable; missing local oracle package"]
        print(f"SKIPPED: {error}; no network permitted; no fresh oracle values generated")
    else:
        version, rows = mp.__version__, generate(gf)
    header = f"# generator: tools/sverif/fresh_points.py {date} mpmath {version} upstream none"
    columns = "function\tcase\tt\tx\ti\toracle\tupstream\trecord"
    DEST.parent.mkdir(parents=True, exist_ok=True)
    DEST.write_text("\n".join([header, columns, *rows]) + "\n")


if __name__ == "__main__":
    main()
