"""Try app panels (the Apps tab) against a running synththing.

Setup: Preferences > Integrations > turn the API on, add a program called
"Panel demo", copy its token, and tick Read and Show a panel.

    python panel-demo.py st_yourtoken

Then open View > Apps. Type in the box (the label echoes it, uppercased),
press Enter or click Count (the counter goes up), click Clear (the box
empties). Ctrl+C here: the script says goodbye (DELETE /v1/events) and the panel
greys out at once ("isn't running"); start it again and it comes back.
Closing the window instead (no goodbye) should grey it within a few
seconds. Only the Python standard library is used.
"""

import json
import sys
import urllib.request

BASE = "http://127.0.0.1:7340"
TOKEN = sys.argv[1] if len(sys.argv) > 1 else input("Token: ").strip()
HEADERS = {"Authorization": f"Bearer {TOKEN}"}

state = {"typed": "", "count": 0, "clear": False}


def panel():
    typed = state["typed"]
    elements = [
        {"id": "intro", "type": "label", "text": "Type something, press Enter, or click a button.", "weak": True},
        {"id": "box", "type": "textbox", "hint": "Type here"},
        {"id": "echo", "type": "label", "text": f"You typed: {typed.upper()}" if typed else "You typed: (nothing yet)"},
        {"id": "buttons", "type": "row", "elements": [
            {"id": "count", "type": "button", "text": f"Count ({state['count']})"},
            {"id": "clear", "type": "button", "text": "Clear", "enabled": bool(typed)},
            {"id": "status", "type": "label", "text": f"{len(typed)} characters", "weak": True},
        ]},
    ]
    if state["clear"]:
        elements[1]["value"] = ""
        state["clear"] = False
    return {"title": "Panel demo", "elements": elements}


def put_panel():
    body = json.dumps(panel()).encode()
    request = urllib.request.Request(f"{BASE}/v1/panel", data=body, method="PUT", headers={**HEADERS, "Content-Type": "application/json"})
    urllib.request.urlopen(request).read()


def handle(event):
    print("panel event:", event)
    element, kind = event.get("element"), event.get("kind")
    if element == "box" and kind == "changed":
        state["typed"] = event.get("value", "")
    elif (element == "box" and kind == "submitted") or (element == "count" and kind == "clicked"):
        state["count"] += 1
    elif element == "clear" and kind == "clicked":
        state["typed"] = ""
        state["clear"] = True
    put_panel()


def listen():
    request = urllib.request.Request(f"{BASE}/v1/events?events=panel", headers=HEADERS)
    with urllib.request.urlopen(request) as stream:
        print("Listening. Open View > Apps in synththing; Ctrl+C to stop.")
        name = None
        for raw in stream:
            line = raw.decode().rstrip("\r\n")
            if line.startswith("event:"):
                name = line[6:].strip()
            elif line.startswith("data:") and name == "panel":
                handle(json.loads(line[5:]))
            elif not line:
                name = None


if __name__ == "__main__":
    put_panel()
    try:
        listen()
    except KeyboardInterrupt:
        goodbye = urllib.request.Request(f"{BASE}/v1/events", method="DELETE", headers=HEADERS)
        urllib.request.urlopen(goodbye).read()
        print("Said goodbye: the panel should be greyed now.")
