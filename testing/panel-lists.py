"""Try panel lists (step 2) against a running synththing.

Setup: Preferences > Integrations > add a program "Panel lists", copy its
token, tick Read, Control and Show a panel.

    python panel-lists.py st_yourtoken

Then open View > Apps (or Apps in the mobile layout's menu):
- Type in the search box: the Songs list refills (PATCH) with your songs,
  each with its art. Click one to play it, right-click for Play next / Add
  to queue, or click its "Queue" button (sent back as a picked event; the
  script queues it via /v1/queue).
- The Wishes list shows your wishlist; clicking one opens the Wishlist.
- Switch to another tab and back: this window prints hidden/shown.
Ctrl+C says goodbye and the panel greys. Python standard library only.
"""

import json
import sys
import urllib.error
import urllib.parse
import urllib.request

BASE = "http://127.0.0.1:7340"
TOKEN = sys.argv[1] if len(sys.argv) > 1 else input("Token: ").strip()
HEADERS = {"Authorization": f"Bearer {TOKEN}"}


def call(method, path, body=None):
    data = json.dumps(body).encode() if body is not None else None
    request = urllib.request.Request(f"{BASE}{path}", data=data, method=method, headers={**HEADERS, "Content-Type": "application/json"})
    with urllib.request.urlopen(request) as response:
        raw = response.read()
        return json.loads(raw) if raw else None


def song_items(query):
    found = call("GET", "/v1/songs?" + urllib.parse.urlencode({"q": query, "limit": 50}))
    return [
        {
            "id": song["key"],
            "text": song.get("title") or song["file_name"],
            "subtitle": " · ".join(x for x in [song.get("artist"), song.get("album")] if x),
            "link": {"song": song["key"]},
            "actions": ["Queue"],
        }
        for song in found["songs"]
    ], found["total"]


def wish_items():
    return [
        {"id": wish["id"], "text": wish.get("title") or "?", "subtitle": f"{wish.get('artist') or ''} · got: {wish['got']}", "link": {"wish": wish["id"]}}
        for wish in call("GET", "/v1/wishlist")
    ]


def put_panel():
    songs, total = song_items("")
    call("PUT", "/v1/panel", {"title": "Panel lists", "elements": [
        {"id": "q", "type": "textbox", "hint": "Search your songs"},
        {"id": "count", "type": "label", "text": f"{total} songs", "weak": True},
        {"id": "songs", "type": "list", "items": songs},
        {"id": "wishes_label", "type": "label", "text": "Wishes"},
        {"id": "wishes", "type": "list", "items": wish_items()},
    ]})


def handle(event):
    print("panel event:", event)
    if event.get("element") == "q" and event["kind"] == "changed":
        songs, total = song_items(event.get("value", ""))
        call("PATCH", "/v1/panel/elements/songs", {"items": songs})
        call("PATCH", "/v1/panel/elements/count", {"text": f"{total} songs (showing {len(songs)})"})
    elif event.get("element") == "songs" and event.get("action") == "Queue":
        call("POST", "/v1/queue?" + urllib.parse.urlencode({"song": event["item"]}))
        call("PATCH", "/v1/panel/elements/count", {"text": "Queued it: see Up next"})


def listen():
    request = urllib.request.Request(f"{BASE}/v1/events?events=panel,wishlist_changed", headers=HEADERS)
    with urllib.request.urlopen(request) as stream:
        print("Listening. Open View > Apps in synththing; Ctrl+C to stop.")
        name = None
        for raw in stream:
            line = raw.decode().rstrip("\r\n")
            if line.startswith("event:"):
                name = line[6:].strip()
            elif line.startswith("data:") and name == "panel":
                try:
                    handle(json.loads(line[5:]))
                except urllib.error.HTTPError as e:
                    print("  synththing said:", e.code, e.read().decode())
            elif line.startswith("data:") and name == "wishlist_changed":
                call("PATCH", "/v1/panel/elements/wishes", {"items": wish_items()})
            elif not line:
                name = None


if __name__ == "__main__":
    put_panel()
    try:
        listen()
    except KeyboardInterrupt:
        call("DELETE", "/v1/events")
        print("Said goodbye: the panel should be greyed now.")
