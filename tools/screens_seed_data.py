"""The Screens check's made-up person for Little Joey (made-up data only): one made-up child, Sam, about five months
old, with a made-up morning of feeds, nappies and a nap, and a growth check. Printed as the seed that
crates/logic/examples/screens_seed.rs writes the way the app keeps it (tools/screens_seed.sh puts it on the emulator)."""
import json, time
now = int(time.time() * 1000)
m, h, d = 60_000, 3_600_000, 86_400_000
C = "seed-child-1"
def entry(n, kind, start, **kw):
    return {"collection": "littlejoey", "id": f"seed-entry-{n}",
            "data": dict(kind="entry", childId=C, type=kind, start=start, by="seed-me", **kw)}
records = [
    {"collection": "littlejoey", "id": C,
     "data": dict(kind="child", name="Sam", status="born", born=now - 152 * d, birthWeightG=3350,
                  birthLengthMm=500, chartSex="girl", fed="both", order=0)},
    entry(1, "breast", now - 7 * h, end=now - 7 * h + 22 * m,
          segments=[dict(side="left", start=now - 7 * h, end=now - 7 * h + 12 * m),
                    dict(side="right", start=now - 7 * h + 12 * m, end=now - 7 * h + 22 * m)]),
    entry(2, "nappy", now - 6 * h, wet="normal", dirty=False),
    entry(3, "sleep", now - 5 * h, end=now - 3 * h - 40 * m, sleepKind="nap", where="cot"),
    entry(4, "bottle", now - 3 * h, end=now - 3 * h + 15 * m, ml=150, milk="formula"),
    entry(5, "nappy", now - 2 * h, wet="bit", dirty=True, colour="yellow"),
    entry(6, "tummy", now - 90 * m, end=now - 80 * m),
    entry(7, "growth", now - 9 * d, weightG=6400, lengthMm=630, headMm=410),
    entry(8, "breast", now - 40 * m, end=now - 25 * m,
          segments=[dict(side="left", start=now - 40 * m, end=now - 25 * m)]),
]
state = {"welcomed": False, "child": C, "shared": {
    "plenty_theme_mode": 3, "plenty_screenshots_asked": True, "plenty_secure_screen": False}}
print(json.dumps({"files": {"littlejoey-app.json": state}, "records": records}))
