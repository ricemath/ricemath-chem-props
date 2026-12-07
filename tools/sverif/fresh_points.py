"""Generate fresh equation checks from the permitted oracle, with explicit missing-tool status."""

from __future__ import annotations

import argparse
import datetime as dt
import importlib
import platform
import sys
from pathlib import Path
from typing import TYPE_CHECKING

if TYPE_CHECKING:
    from types import ModuleType

ROOT = Path(__file__).resolve().parents[2]
DEST = ROOT / "tests/sverif/generated/fresh_points.tsv"
sys.path.insert(0, str(ROOT / "tools/oracle"))


Spec = tuple[str, int, float | None, list[float], str | None]


def fresh_result(gf: ModuleType, fresh: Spec, record: str) -> dict[str, list[float]] | None:
    """Evaluate O/S with temporary inputs, restoring the base oracle cases afterwards."""
    fn, cid, _, x, _ = fresh
    old_values = gf.CASES[cid].get("values")
    old_record = gf.RECORDS.get(cid)
    try:
        if fn == "group_sum":
            gf.CASES[cid]["values"] = x
        if fn == "parse_record":
            gf.RECORDS[cid] = record
        result = gf.one_spec(fresh)
        inner = gf.inner_key(fn, gf.CASES[cid])
        # Success points must be representable in both replay types.
        if any(gf.check_mirror(fresh, result, ty, inner) for ty in ("64", "32")):
            return None
        return result
    finally:
        if old_values is not None:
            gf.CASES[cid]["values"] = old_values
        if old_record is not None:
            gf.RECORDS[cid] = old_record


def perturb(gf: ModuleType, spec: Spec, number: int) -> tuple[Spec, str]:
    """Perturb exactly representable inputs while respecting temperature domains."""
    key, cid, old_t, old_x, _ = spec
    delta = number / 4096
    t = None if old_t is None else gf.f32(old_t * (1 - delta))
    x = [gf.f32(v * (1 + delta) if v else delta) for v in old_x]
    if key == "costald_volume":
        assert t is not None, "COSTALD requires a temperature"
        t = gf.f32(max(t, gf.CASES[cid]["tc"][0] * 0.2501))
    if key == "record_eval":
        assert t is not None, "record evaluation requires a temperature"
        fields = gf.RECORDS[cid].split(";")
        lo, hi = float(fields[5]), float(fields[6])
        t = gf.f32(max(t, lo + delta * (hi - lo)))
    record = "-"
    if key == "group_sum":
        x = [gf.f32(v + delta) for v in gf.CASES[cid]["values"]]
    if key == "parse_record":
        fields = gf.RECORDS[cid].split(";")
        fields[0] = "fresh" + str(number)
        fields[5] = str(float(fields[5]) + 0.125 * number)
        record = ";".join(fields)
    fresh = (key, cid, t, x, None)
    return fresh, record


def generate(gf: ModuleType) -> list[str]:
    """Generate three distinct admissible perturbations per key with O/S agreement."""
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
        points = set()
        for spec in (s for s in gf.SPECS if s[0] == fn and s[4] is None for _ in range(3)):
            fresh, record = perturb(gf, spec, len(points) + 1)
            key, cid, t, x, _ = fresh
            point = (cid, t, tuple(x), record)
            assert fn in {"group_sum", "parse_record"} or fresh not in gf.SPECS, fresh
            result = fresh_result(gf, fresh, record)
            if result is None or point in points:
                continue
            points.add(point)
            for i, value in enumerate(result["o"]):
                inputs = [key, str(cid), gf.fmt(t), ",".join(map(gf.fmt, x)) or "-"]
                outputs = [str(i), format(value, ".17g"), "-", record]
                rows.append("\t".join([*inputs, *outputs]))
            if len(points) == 3:
                break
        assert len(points) == 3, f"{fn}: insufficient distinct fresh points"
    return rows


def main() -> None:
    """Write fresh O/S values; preserve the existing table if dependencies are missing."""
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
        msg = f"fresh oracle requires mpmath and numpy: {error}; existing table preserved"
        raise SystemExit(msg) from error
    rows = generate(gf)
    header = (
        f"# generator: tools/sverif/fresh_points.py v1.1 {date} "
        f"Python {platform.python_version()} mpmath {mp.__version__} "
        f"numpy {gf.np.__version__} O=60 S=120 agreement=1e-40*scale "
        "inputs=f32 invented upstream none"
    )
    columns = "function\tcase\tt\tx\ti\toracle\tupstream\trecord"
    DEST.parent.mkdir(parents=True, exist_ok=True)
    DEST.write_text("\n".join([header, columns, *rows]) + "\n")


if __name__ == "__main__":
    main()
