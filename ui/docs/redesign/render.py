#!/usr/bin/env python3
"""Render each layout pass to renders/passN.png and tick features.csv from the data-f tags.

Needs WebKitWebDriver and a display (Debian/Ubuntu: webkit2gtk-driver, xvfb):
    xvfb-run -a python3 render.py 0 1 2 3
"""
import base64, csv, json, pathlib, subprocess, sys, time, urllib.request

HERE = pathlib.Path(__file__).resolve().parent
PORT = 4455


def call(method, path, body=None):
    data = None if body is None else json.dumps(body).encode()
    req = urllib.request.Request(f"http://127.0.0.1:{PORT}{path}", data, {"Content-Type": "application/json"}, method=method)
    with urllib.request.urlopen(req, timeout=60) as res:
        return json.load(res)["value"]


def main(passes):
    driver = subprocess.Popen(["WebKitWebDriver", f"--port={PORT}"])
    try:
        time.sleep(1)
        s = "/session/" + call("POST", "/session", {"capabilities": {}})["sessionId"]
        js = lambda code: call("POST", s + "/execute/sync", {"script": code, "args": []})
        rows = list(csv.DictReader((HERE / "features.csv").open()))
        for n in passes:
            call("POST", s + "/window/rect", {"width": 1100, "height": 800})
            call("POST", s + "/url", {"url": f"{(HERE / 'layouts.html').as_uri()}?pass={n}"})
            call("POST", s + "/window/rect", {"width": 1100, "height": js("return document.documentElement.scrollHeight") + 90})
            js("document.querySelector('nav').remove()")  # keeps renders stable as passes are added
            time.sleep(1)
            (HERE / "renders" / f"pass{n}.png").write_bytes(base64.b64decode(call("GET", s + "/screenshot")))
            seen = set(js("return [...document.querySelectorAll('[data-f]')].flatMap(e => e.dataset.f.split(' '))"))
            # "F47~" on an element: the feature's job is done another way there
            state = {r["id"]: "yes" if r["id"] in seen else "replaced" if r["id"] + "~" in seen else "no" for r in rows}
            if n:
                for r in rows:
                    r[f"pass{n}"] = state[r["id"]]
            missing = [i for i, v in state.items() if v == "no"]
            print(f"pass {n}: {len(rows) - len(missing)}/{len(rows)} features, missing {missing}")
        with (HERE / "features.csv").open("w", newline="") as f:
            w = csv.DictWriter(f, rows[0].keys(), lineterminator="\n")
            w.writeheader()
            w.writerows(rows)
        call("DELETE", s)
    finally:
        driver.terminate()


main([int(a) for a in sys.argv[1:]] or [0])
