"""Refreshes src-tauri/data/public.json from OpenDota public ranked All Pick matches.

    python -I tools/update_matchups.py
"""
import json
import pathlib
import time
import urllib.parse
import urllib.request

# Match ids back from the newest one; larger ranges hit the explorer's time limit.
RANGE = 2_500_000
OUT = pathlib.Path(__file__).resolve().parent.parent / "src-tauri" / "data" / "public.json"


def query(sql):
    url = "https://api.opendota.com/api/explorer?sql=" + urllib.parse.quote(sql)
    request = urllib.request.Request(url, headers={"User-Agent": "draft-assistant"})
    with urllib.request.urlopen(request, timeout=200) as response:
        data = json.load(response)
    if data.get("err"):
        raise SystemExit(data["err"])
    return data["rows"]


def table(rows):
    out = {}
    for row in rows:
        out.setdefault(str(row["h"]), []).append([row["e"], int(row["g"]), int(row["w"])])
    return out


def main():
    top = int(query("SELECT max(match_id) m FROM public_matches")[0]["m"])
    matches = (
        "WITH m AS (SELECT radiant_team r, dire_team d, radiant_win w FROM public_matches "
        f"WHERE lobby_type=7 AND game_mode=22 AND match_id > {top - RANGE})"
    )
    group = " SELECT h, e, count(*) g, sum(won::int) w FROM p GROUP BY h, e"
    vs = query(
        matches + ", p AS (SELECT a h, b e, w won FROM m, unnest(r) a, unnest(d) b "
        "UNION ALL SELECT b, a, NOT w FROM m, unnest(r) a, unnest(d) b)" + group
    )
    time.sleep(2)
    together = query(
        matches + ", p AS (SELECT a h, b e, w won FROM m, unnest(r) a, unnest(r) b WHERE a<>b "
        "UNION ALL SELECT a, b, NOT w FROM m, unnest(d) a, unnest(d) b WHERE a<>b)" + group
    )
    count = sum(int(row["g"]) for row in vs) // 50
    data = {
        "collected": time.strftime("%Y-%m-%d"),
        "matches": count,
        "vs": table(vs),
        "with": table(together),
    }
    OUT.write_text(json.dumps(data, separators=(",", ":")), encoding="utf-8")
    print(f"{count} matches -> {OUT}")


if __name__ == "__main__":
    main()
