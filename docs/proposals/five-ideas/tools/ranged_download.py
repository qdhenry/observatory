"""Download one file over several ranged connections.

Usage: ranged_download.py URL OUT SIZE [CONNECTIONS] [PARTS]
PARTS is an optional comma-separated list of part numbers to fetch again into an existing file.
The 4TU archive answers 429 above roughly 8 connections, so keep CONNECTIONS at 4 or lower.
"""
import os
import sys
import threading
import time
import urllib.request

url, out, size = sys.argv[1], sys.argv[2], int(sys.argv[3])
conns = int(sys.argv[4]) if len(sys.argv) > 4 else 4
UA = {"User-Agent": "research-client/1.0"}
CHUNK = 8 * 1024 * 1024

parts = [(s, min(s + CHUNK, size) - 1) for s in range(0, size, CHUNK)]
lock = threading.Lock()
done_bytes = 0
queue = list(enumerate(parts))
failed = []

only = {int(x) for x in sys.argv[5].split(",")} if len(sys.argv) > 5 else None
if only is not None:
    queue = [(i, p) for i, p in queue if i in only]
else:
    with open(out, "wb") as fh:
        fh.truncate(size)


def worker():
    global done_bytes
    while True:
        with lock:
            if not queue:
                return
            idx, (start, end) = queue.pop(0)
        for attempt in range(8):
            try:
                req = urllib.request.Request(url, headers={**UA, "Range": f"bytes={start}-{end}"})
                with urllib.request.urlopen(req, timeout=120) as r:
                    data = r.read()
                if len(data) != end - start + 1:
                    raise IOError(f"short read {len(data)}")
                with lock:
                    with open(out, "r+b") as fh:
                        fh.seek(start)
                        fh.write(data)
                    done_bytes += len(data)
                break
            except Exception as e:  # noqa: BLE001
                time.sleep(5 + attempt * 10)
                if attempt == 7:
                    with lock:
                        failed.append((idx, str(e)))


t0 = time.time()
threads = [threading.Thread(target=worker, daemon=True) for _ in range(conns)]
for t in threads:
    t.start()
while any(t.is_alive() for t in threads):
    time.sleep(15)
    el = time.time() - t0
    print(f"{done_bytes / 1e6:8.1f} MB of {size / 1e6:.1f} MB  {done_bytes / el / 1e6:.2f} MB/s", flush=True)
print("FAILED PARTS:" if failed else "COMPLETE", failed, os.path.getsize(out), flush=True)
