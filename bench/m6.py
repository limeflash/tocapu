"""M6: update while sessions run (docs/DESIGN.md 7.3, 8.1).
  python bench/m6.py <old dist> <new dist> <project dir> <file> <symbol>
Installs the old build with install.ps1 into target/bench/m6/bin, opens three sessions, puts a cross-file
call in flight, runs install.ps1 with the new build, and checks that every session keeps working."""
import json, os, subprocess, sys, threading, time

old, new, project, file, symbol = sys.argv[1:6]
root = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
work = os.path.join(root, "target", "bench", "m6")
bin_dir, home = os.path.join(work, "bin"), os.path.join(work, "home")
exe = os.path.join(bin_dir, "tocapu.exe")
os.makedirs(home, exist_ok=True)
if os.path.exists(exe):
    subprocess.run([exe, "stop", "--home", home], capture_output=True)
for name in os.listdir(bin_dir) if os.path.isdir(bin_dir) else []:
    os.remove(os.path.join(bin_dir, name))


def install(dist):
    env = dict(os.environ, TOCAPU_RELEASE_URL=os.path.abspath(dist), TOCAPU_BIN_DIR=bin_dir, TOCAPU_HOME=home)
    start = time.time()
    r = subprocess.run(["powershell", "-NoProfile", "-ExecutionPolicy", "Bypass", "-File",
                        os.path.join(root, "install.ps1")], env=env, capture_output=True, text=True)
    if r.returncode:
        sys.exit("install failed: " + r.stdout + r.stderr)
    return time.time() - start


def tool(*args):
    return subprocess.run([exe, *args, "--home", home], capture_output=True, text=True).stdout.strip()


class Session:
    def __init__(self):
        self.p = subprocess.Popen([exe, "mcp", "--home", home], cwd=project, stdin=subprocess.PIPE,
                                  stdout=subprocess.PIPE, encoding="utf-8")
        self.n = 0
        self.send("initialize", {"protocolVersion": "2025-06-18", "capabilities": {}})
        self.read()

    def send(self, method, params):
        self.n += 1
        self.p.stdin.write(json.dumps({"jsonrpc": "2.0", "id": self.n, "method": method, "params": params}) + "\n")
        self.p.stdin.flush()

    def read(self):
        return json.loads(self.p.stdout.readline())["result"]

    def call(self, name, args):
        start = time.time()
        self.send("tools/call", {"name": name, "arguments": args})
        r = self.read()
        return not r.get("isError", False), r["content"][0]["text"].splitlines()[0], time.time() - start


print(f"first install: {install(old):.2f} s; {tool('doctor').splitlines()[0]}")
sessions = [Session() for _ in range(3)]
for i, s in enumerate(sessions):
    ok, line, t = s.call("symbols", {"path": file})
    print(f"before: session {i + 1} symbols ok={ok} {t:.3f} s")
print("before:", tool("status").replace("\n", "; ")[:160])

gone, done = [], threading.Event()
def watch():
    while not done.is_set():
        if not os.path.isfile(exe):
            gone.append(time.perf_counter())
threading.Thread(target=watch, daemon=True).start()

flight = {}
def in_flight():
    flight["r"] = sessions[0].call("references", {"name": symbol, "path": file})
t = threading.Thread(target=in_flight)
t.start()
time.sleep(0.5)
took = install(new)
print(f"update with 3 sessions and a call in flight: {took:.2f} s; call still running: {t.is_alive()}")
t.join()
done.set()
ok, line, secs = flight["r"]
print(f"call in flight: ok={ok} {secs:.2f} s: {line}")
print(f"no file at the path of tocapu.exe for {(gone[-1] - gone[0]) * 1000 if gone else 0:.1f} ms (between the two renames)")
failed = not ok
for i, s in enumerate(sessions):
    ok, line, t = s.call("symbols", {"path": file})
    ok2, line2, t2 = s.call("references", {"name": symbol, "path": file})
    failed |= not (ok and ok2)
    print(f"after: session {i + 1} symbols ok={ok} {t:.3f} s; references ok={ok2} {t2:.2f} s: {line2}")
print("after:", tool("status").replace("\n", "; ")[:160])
print("old copies while sessions are open:", [n for n in os.listdir(bin_dir) if ".old-" in n])
for s in sessions:
    s.p.stdin.close()
    s.p.wait(10)
time.sleep(1)
fresh = Session()
ok, line, t = fresh.call("symbols", {"path": file})
print(f"a new session: ok={ok} {t:.3f} s")
fresh.p.stdin.close(); fresh.p.wait(10)
install(new)
print("old copies after the sessions closed and one more run:", [n for n in os.listdir(bin_dir) if ".old-" in n])
tool("stop")
print("M6:", "FAILED" if failed else "passed")
