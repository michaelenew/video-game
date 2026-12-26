# film.py <out dir> <display> <timeout s> -- cmd...: grabs the window once per frame number named in its title (SHOT_FILM)
import ctypes as C, ctypes.util, os, subprocess, sys, time, re
out, disp, limit = sys.argv[1], sys.argv[2], float(sys.argv[3]); cmd = sys.argv[5:]
os.makedirs(out, exist_ok=True)
xv = subprocess.Popen(["Xvfb", ":"+disp, "-screen", "0", "1280x760x24"], stderr=subprocess.DEVNULL); time.sleep(2)
env = dict(os.environ, DISPLAY=":"+disp, WGPU_BACKEND="vulkan"); env.setdefault("DEMO", "1")
g = subprocess.Popen(cmd, env=env, stdout=open(out+"/log", "w"), stderr=subprocess.STDOUT)
X = C.CDLL(ctypes.util.find_library("X11") or "libX11.so.6"); X.XOpenDisplay.restype = C.c_void_p
d = X.XOpenDisplay((":"+disp).encode()); W = C.c_ulong
X.XDefaultRootWindow.argtypes=[C.c_void_p]; X.XDefaultRootWindow.restype=W
X.XQueryTree.argtypes=[C.c_void_p, W, C.POINTER(W), C.POINTER(W), C.POINTER(C.POINTER(W)), C.POINTER(C.c_uint)]
X.XFetchName.argtypes=[C.c_void_p, W, C.POINTER(C.c_char_p)]
def title():
    r,p,k,n = W(),W(),C.POINTER(W)(),C.c_uint()
    X.XQueryTree(d, X.XDefaultRootWindow(d), C.byref(r), C.byref(p), C.byref(k), C.byref(n))
    for i in range(n.value):
        s = C.c_char_p()
        if X.XFetchName(d, k[i], C.byref(s)) and s.value and b"film" in s.value: return s.value.decode()
    return ""
seen, t0 = set(), time.time()
try:
    while g.poll() is None and time.time()-t0 < limit:
        m = re.search(r"film (\d+)", title())
        if m and m[1] not in seen:
            time.sleep(0.5)
            subprocess.run(["import","-window","root",f"{out}/f_{int(m[1]):04d}.png"], env=env); seen.add(m[1])
        time.sleep(0.05)
finally:
    g.kill() if g.poll() is None else None; xv.kill()
print(len(seen), "frames in", int(time.time()-t0), "s")
