"""Try panels on your other devices: a program on device A whose panel
shows (and works) on device B too. Run local-sync.ps1 first (it starts
a local server and two windows) and sign both windows in to one identity.
In window A only: Preferences > Integrations, turn the API on, add a
program called "Across devices", copy its token, and tick Read, Show a
panel and Show on my other devices (the last column).

    python panel-devices.py st_yourtoken

Its panel has a textbox, a Send button and a list of what came in. Every
event is printed here with the device it came from ("here" when it was
window A). Try it in both windows:
  - Type in B and press Enter (or click Send): the line lands in the list in
    both windows, saying B's device name, and the box empties in both.
  - Click a row's Clear action in either window: the list empties in both.
  - Switch tabs in one window: shown/hidden come from that device alone.
  - Ctrl+C here: the panel greys at once in both windows. Start it again and
    it comes back in both.
Only the Python standard library is used.
"""

import json
import sys
import urllib.request

BASE = "http://127.0.0.1:7340"
TOKEN = sys.argv[1] if len(sys.argv) > 1 else input("Token: ").strip()
HEADERS = {"Authorization": f"Bearer {TOKEN}"}

lines = []


def call(method, path, body=None):
    data = None if body is None else json.dumps(body).encode()
    request = urllib.request.Request(BASE + path, data=data, method=method, headers={**HEADERS, "Content-Type": "application/json"})
    with urllib.request.urlopen(request) as response:
        return response.read()


def items():
    return [{"id": str(i), "text": text, "subtitle": f"from {where}", "actions": ["Clear"]} for i, (text, where) in enumerate(lines)]


def send_panel():
    call("PUT", "/v1/panel", {"title": "Across devices", "elements": [
        {"id": "intro", "type": "label", "text": "Send a line from any of your devices.", "weak": True},
        {"id": "row", "type": "row", "elements": [
            {"id": "box", "type": "textbox", "hint": "A line to send"},
            {"id": "send", "type": "button", "text": "Send"},
        ]},
        {"id": "lines", "type": "list", "items": items()},
    ]})


def main():
    send_panel()
    print("Panel sent. Open View > Apps in both windows. Ctrl+C to stop.")
    typed = {}
    events = urllib.request.urlopen(urllib.request.Request(BASE + "/v1/events?events=panel", headers=HEADERS))
    try:
        for raw in events:
            line = raw.decode().strip()
            if not line.startswith("data:"):
                continue
            event = json.loads(line[5:])
            device = event.get("device")
            where = device["name"] if device else "here"
            print(f"[{where}] {event}")
            key = device["id"] if device else ""
            if event["kind"] == "changed":
                typed[key] = event.get("value", "")
            elif event["kind"] in ("submitted", "clicked") and event.get("element") in ("box", "send"):
                text = event.get("value", typed.get(key, "")).strip()
                if text:
                    lines.append((text, where))
                    typed[key] = ""
                    call("PATCH", "/v1/panel/elements/lines", {"items": items()})
                    call("PATCH", "/v1/panel/elements/box", {"value": ""})
            elif event["kind"] == "picked" and event.get("action") == "Clear":
                lines.clear()
                call("PATCH", "/v1/panel/elements/lines", {"items": []})
    except KeyboardInterrupt:
        pass
    except urllib.error.HTTPError as e:
        print(f"{e.code}: {e.read().decode()}")
    finally:
        try:
            call("DELETE", "/v1/events")
        except Exception:
            pass
        print("Said goodbye.")


if __name__ == "__main__":
    main()
