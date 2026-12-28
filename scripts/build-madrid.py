#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""Build a Skyward vendor_boot image for the Xiaomi 18 Pro Max (madrid).

madrid has no recovery partition: Skyward runs from the recovery ramdisk
fragment inside vendor_boot.  This script takes the stock vendor_boot.img of
the matching system build, injects the built Skyward programs, the device
configuration and the fonts into that fragment, and rebuilds the AVB footer.

It is based on the packing work of Skyward (GPL-3.0-or-later, Kirk Lin) and
this fork's madrid bring-up.  It needs Python 3 and the lz4 package:
    pip install lz4
"""

import argparse
import hashlib
import struct
import sys
from pathlib import Path

try:
    import lz4.block
except ImportError:  # pragma: no cover
    sys.exit("build-madrid.py needs the Python lz4 package: pip install lz4")

BLK = 8 << 20
PAGE = 4096
FOOTER_LEN, HEADER_LEN, TAG_HASH = 64, 256, 2
RELEASE = b"skyward-pack"
AL = lambda n: (n + PAGE - 1) // PAGE * PAGE


def parse(d):
    """Parse a newc cpio archive into [header, name, body] entries."""
    i, out = 0, []
    while i + 110 <= len(d) and d[i:i + 6] == b"070701":
        f = lambda o: int(d[i + o:i + o + 8], 16)
        h = dict(
            ino=f(6), mode=f(14), uid=f(22), gid=f(30), nlink=f(38), mtime=f(46),
            size=f(54), devmaj=f(62), devmin=f(70), rdevmaj=f(78), rdevmin=f(86),
            namesize=f(94), check=f(102),
        )
        name = d[i + 110:i + 110 + h["namesize"] - 1]
        s = i + 110 + h["namesize"]
        s += (4 - s % 4) % 4
        body = d[s:s + h["size"]]
        i = s + h["size"]
        i += (4 - i % 4) % 4
        out.append([h, name, body])
        if name == b"TRAILER!!!":
            break
    return out


def build_cpio(ents):
    o = bytearray()
    for h, name, body in ents:
        h["size"] = len(body)
        h["namesize"] = len(name) + 1
        o += b"070701" + (
            "%08x%08x%08x%08x%08x%08x%08x%08x%08x%08x%08x%08x%08x" % (
                h["ino"], h["mode"], h["uid"], h["gid"], h["nlink"], h["mtime"],
                h["size"], h["devmaj"], h["devmin"], h["rdevmaj"], h["rdevmin"],
                h["namesize"], h["check"],
            )
        ).encode()
        o += name + b"\0"
        o += b"\0" * ((4 - len(o) % 4) % 4)
        o += body
        o += b"\0" * ((4 - len(o) % 4) % 4)
    return bytes(o)


def lz4_legacy(data):
    out = bytearray(struct.pack("<I", 0x184C2102))
    for i in range(0, len(data), BLK):
        c = lz4.block.compress(data[i:i + BLK], store_size=False, mode="high_compression", compression=12)
        out += struct.pack("<I", len(c)) + c
    return bytes(out)


def unframe(d, pos):
    if struct.unpack("<I", d[pos:pos + 4])[0] != 0x184C2102:
        raise SystemExit("the recovery ramdisk is not LZ4 legacy framed at %d" % pos)
    p, parts = pos + 4, []
    while True:
        n = struct.unpack("<I", d[p:p + 4])[0]
        p += 4
        if n == 0 or n > BLK:
            break
        parts.append(lz4.block.decompress(d[p:p + n], uncompressed_size=BLK))
        p += n
    return b"".join(parts)


def ent(name, mode, body, ino):
    return [
        dict(
            ino=ino, mode=mode, uid=0, gid=0, nlink=1, mtime=0, size=len(body),
            devmaj=0, devmin=0, rdevmaj=0, rdevmin=0, namesize=len(name) + 1, check=0,
        ),
        name.encode(),
        body,
    ]


def main():
    root = Path(__file__).resolve().parent.parent
    ap = argparse.ArgumentParser(
        description="Build a Skyward vendor_boot image for Xiaomi 18 Pro Max (madrid).",
        formatter_class=argparse.RawDescriptionHelpFormatter,
    )
    ap.add_argument("--stock", required=True, type=Path,
                    help="stock vendor_boot.img from the matching OS4.0.37.0.XEOCNXM package")
    ap.add_argument("--binary", type=Path,
                    default=root / "target/aarch64-linux-android/release/skyward",
                    help="built skyward recovery binary")
    ap.add_argument("--system-init", type=Path,
                    default=root / "target/system-init/aarch64-linux-android/release/system-init",
                    help="built static system-init binary")
    ap.add_argument("--config", type=Path, default=root / "devices/madrid.toml",
                    help="device configuration")
    ap.add_argument("--font-dir", type=Path, default=root / "resources/fonts",
                    help="directory with MiSansVF.ttf, KirkMono-Regular.ttf and KirkMono-OFL.txt")
    ap.add_argument("--out", type=Path, default=root / "target/skyward-madrid.img",
                    help="output image")
    args = ap.parse_args()

    for label, path in (
        ("stock vendor_boot", args.stock),
        ("skyward binary", args.binary),
        ("system-init binary", args.system_init),
        ("device configuration", args.config),
    ):
        if not path.is_file():
            sys.exit("missing %s: %s" % (label, path))

    img = args.stock.read_bytes()
    if img[:8] != b"VNDRBOOT":
        sys.exit("%s is not a vendor_boot image" % args.stock)
    part = len(img)

    rsize, = struct.unpack("<I", img[24:28])
    hsize, dsize = struct.unpack("<II", img[2096:2104])
    tsize, tnum, tes, bcfg = struct.unpack("<IIII", img[2112:2128])
    r = AL(hsize)
    d = AL(r + rsize)
    t = AL(d + dsize)
    b = AL(t + tsize)

    offs, lens, types, names = [], [], [], []
    for i in range(tnum):
        sz, off, typ = struct.unpack_from("<III", img, t + i * tes)
        nm = img[t + i * tes + 12:t + i * tes + 44].split(b"\0")[0].decode("latin-1")
        names.append(nm)
        lens.append(sz)
        offs.append(off)
        types.append(typ)
    print("stock fragments:", list(zip(names, types, lens, offs)))
    if 2 not in types:
        sys.exit("this vendor_boot has no recovery fragment (type 2)")
    rec = types.index(2)
    rec_cpio = unframe(img, r + offs[rec])
    print("recovery ramdisk: %d bytes compressed, %d bytes cpio" % (lens[rec], len(rec_cpio)))

    # Rollback index, as the AVB footer of the stock image records it.
    fo = len(img) - FOOTER_LEN
    if img[fo:fo + 4] != b"AVBf":
        sys.exit("no AVB footer in the stock vendor_boot")
    vbm = struct.unpack(">Q", img[fo + 20:fo + 28])[0]
    if img[vbm:vbm + 4] != b"AVB0":
        sys.exit("the AVB footer does not point at a vbmeta header")
    rollback = struct.unpack(">Q", img[vbm + 112:vbm + 120])[0]
    print("stock vbmeta at %d, rollback_index=%d" % (vbm, rollback))

    ents = parse(rec_cpio)
    byname = {e[1]: e for e in ents}
    for needed in (b"system/bin/recovery", b"prop.default"):
        if needed not in byname:
            sys.exit("the stock recovery ramdisk has no %s" % needed.decode())

    sky = args.binary.read_bytes()
    sysinit = args.system_init.read_bytes()
    fonts = {
        "skyward/" + f: (args.font_dir / f).read_bytes()
        for f in ("MiSansVF.ttf", "KirkMono-Regular.ttf", "KirkMono-OFL.txt")
    }
    cfg = args.config.read_bytes()
    tprof = (root / "crates/skyward-pack/src/task_profiles.json").read_bytes()
    mtprc = (root / "crates/skyward-pack/src/mtp.rc").read_bytes()

    byname[b"system/bin/recovery"][2] = sky
    byname[b"system/bin/recovery"][0]["mode"] = 0o100755
    props = byname[b"prop.default"][2]
    drop = (b"ro.build.version.release", b"ro.build.version.security_patch", b"ro.vendor.build.security_patch")
    byname[b"prop.default"][2] = b"\n".join(
        line for line in props.split(b"\n") if not line.strip().startswith(drop)
    ) + b"\nro.secure=0\nro.adb.secure=0\nro.debuggable=1\nro.ota.allow_downgrade=true\n"

    new, ino = [ent("skyward", 0o40755, b"", 900000)], 900001
    for nm, mode, body in (
        ("skyward/system-init", 0o100755, sysinit),
        ("skyward/device.toml", 0o100644, cfg),
    ):
        new.append(ent(nm, mode, body, ino))
        ino += 1
    for nm, body in fonts.items():
        new.append(ent(nm, 0o100644, body, ino))
        ino += 1
    if b"system/etc/task_profiles.json" not in byname:
        new.append(ent("system/etc/task_profiles.json", 0o100644, tprof, ino))
        ino += 1
    new.append(ent("system/etc/init/skyward-mtp.rc", 0o100644, mtprc, ino))
    ino += 1
    for cmd in ("7za", "avbctl", "resetprop", "unzip", "zstd"):
        p = ("system/bin/" + cmd).encode()
        if p in byname:
            byname[p][2] = b"recovery"
            byname[p][0]["mode"] = 0o120777
        else:
            new.append(ent("system/bin/" + cmd, 0o120777, b"recovery", ino))
            ino += 1

    out_ents, done = [], False
    for e in ents:
        if e[1] == b"TRAILER!!!" and not done:
            out_ents.extend(new)
            done = True
        out_ents.append(e)

    frames = [img[r + offs[i]:r + offs[i] + lens[i]] for i in range(tnum)]
    frames[rec] = lz4_legacy(build_cpio(out_ents))
    newlens = [len(f) for f in frames]
    newoffs, acc = [], 0
    for length in newlens:
        newoffs.append(acc)
        acc += length
    table = bytearray(img[t:t + tsize])
    for i in range(tnum):
        struct.pack_into("<II", table, i * tes, newlens[i], newoffs[i])

    hdr = bytearray(img[:hsize])
    struct.pack_into("<I", hdr, 24, acc)
    image = bytearray(hdr)
    for blob in (b"".join(frames), img[d:d + dsize], bytes(table), img[b:b + bcfg]):
        image += b"\0" * (AL(len(image)) - len(image))
        image += blob
    image = bytes(image)
    print("new image body: %d bytes, recovery ramdisk %d" % (len(image), acc))

    # AVB vbmeta: SHA-256 hash descriptor over the image, with the stock
    # rollback index.
    salt = hashlib.sha256(image).digest()
    digest = hashlib.sha256(salt + image).digest()
    nm = b"vendor_boot"
    alg = bytearray(32)
    alg[:6] = b"sha256"
    desc = bytearray()
    desc += struct.pack(">Q", TAG_HASH) + struct.pack(">Q", 0)
    desc += struct.pack(">Q", len(image)) + alg
    desc += struct.pack(">I", len(nm)) + struct.pack(">I", len(salt)) + struct.pack(">I", len(digest)) + struct.pack(">I", 0)
    desc += b"\0" * 60 + nm + salt + digest
    desc += b"\0" * ((8 - len(desc) % 8) % 8)
    struct.pack_into(">Q", desc, 8, len(desc) - 16)

    aux = (len(desc) + 63) // 64 * 64
    v = bytearray(b"AVB0") + struct.pack(">II", 1, 0) + struct.pack(">Q", 0) + struct.pack(">Q", aux) + struct.pack(">I", 0)
    n = len(desc)
    for f in (0, 0, 0, 0, n, 0, n, 0, 0, n, rollback):
        v += struct.pack(">Q", f)
    v += struct.pack(">II", 0, 0) + RELEASE
    v += b"\0" * (HEADER_LEN - len(v)) + bytes(desc)
    v += b"\0" * (aux - len(desc))
    vbmeta = bytes(v)

    voff = AL(len(image))
    if voff + AL(len(vbmeta)) + PAGE > part:
        sys.exit("the patched vendor_boot does not fit in %d bytes" % part)
    final = bytearray(image)
    final += b"\0" * (voff - len(final)) + vbmeta
    final += b"\0" * (part - FOOTER_LEN - len(final))
    final += b"AVBf" + struct.pack(">II", 1, 0) + struct.pack(">QQQ", len(image), voff, len(vbmeta))
    final += b"\0" * (part - len(final))
    if len(final) != part:
        sys.exit("internal size error")

    args.out.parent.mkdir(parents=True, exist_ok=True)
    args.out.write_bytes(final)
    print("vbmeta %d bytes at %d" % (len(vbmeta), voff))
    print("wrote", args.out)
    print("sha256:", hashlib.sha256(final).hexdigest())


if __name__ == "__main__":
    main()
