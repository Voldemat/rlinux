import sys, tarfile
root, labels = sys.argv[1], sys.argv[2]
xattrs = {}
for line in open(labels):
    if line.strip() and not line.startswith("#"):
        path, ctx = line.split()
        xattrs["." + path] = {"SCHILY.xattr.security.selinux": ctx}

def fix(ti):
    ti.uid = ti.gid = 0
    ti.uname = ti.gname = "root"
    ti.mtime = 0
    ti.pax_headers.update(xattrs.pop(ti.name, {}))
    return ti

with tarfile.open(fileobj=sys.stdout.buffer, mode="w|", format=tarfile.PAX_FORMAT) as t:
    t.add(root, arcname=".", filter=fix)
if xattrs:
    sys.exit(f"labels for missing paths: {list(xattrs)}")
