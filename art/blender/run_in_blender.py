#!/usr/bin/env python3
"""Send a python file (or -c code) to the running Blender MCP addon socket.

Usage:
  python3 run_in_blender.py path/to/script.py
  python3 run_in_blender.py -c 'import bpy; print(bpy.app.version_string)'

The script is exec'd inside Blender's interpreter; stdout is returned.
This is a dev-time driver only — never part of the runtime.
"""

import json
import socket
import sys

HOST, PORT = "127.0.0.1", 9876


def run(code: str) -> dict:
    payload = json.dumps({"type": "execute_code", "params": {"code": code}})
    s = socket.create_connection((HOST, PORT), timeout=600)
    s.sendall(payload.encode())
    chunks = []
    while True:
        try:
            chunk = s.recv(65536)
        except socket.timeout:
            break
        if not chunk:
            break
        chunks.append(chunk)
        try:
            resp = json.loads(b"".join(chunks).decode())
            break
        except json.JSONDecodeError:
            continue
    s.close()
    return json.loads(b"".join(chunks).decode())


def main() -> int:
    if len(sys.argv) >= 3 and sys.argv[1] == "-c":
        code = sys.argv[2]
    elif len(sys.argv) >= 2:
        path = sys.argv[1]
        # exec from disk so the socket payload stays tiny
        code = f"exec(compile(open({path!r}).read(), {path!r}, 'exec'))"
    else:
        print(__doc__)
        return 2

    resp = run(code)
    status = resp.get("status")
    result = resp.get("result", {})
    if isinstance(result, dict):
        out = result.get("result", "")
    else:
        out = result
    if out:
        print(out)
    if status != "success":
        print(f"BLENDER ERROR: {resp.get('message', resp)}", file=sys.stderr)
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main())
