#!/usr/bin/env python3
"""Cut NOAA's recording down to what the book needs: the GPS satellites' C1 distances, still in RINEX 2.11.
    python3 data/cut.py gode3000.26o gode-cut.26o        (the original: see data/README.md)"""
import sys
src, dst = sys.argv[1:3]
L = open(src).read().split("\n")
end = next(i for i, l in enumerate(L) if l[60:].startswith("END OF HEADER"))
kinds = []
for l in L[:end]:
    if l[60:].startswith("# / TYPES OF OBSERV"):
        kinds += l[6:60].split()
c1, rows = kinds.index("C1"), -(-len(kinds) // 5)
h = lambda text, label: f"{text:<60}{label}\n"
keep = ("MARKER NAME", "OBSERVER / AGENCY", "REC # / TYPE / VERS", "ANT # / TYPE", "ANTENNA: DELTA H/E/N", "INTERVAL", "TIME OF FIRST OBS")
out = [h("     2.11           OBSERVATION DATA    G (GPS)", "RINEX VERSION / TYPE"),
       h("Cut from NOAA CORS file gode3000.26o for a book.", "COMMENT"),
       h("Only the GPS satellites' C1 distances are kept.", "COMMENT"),
       h("This is NOT the original, unaltered NOAA data.", "COMMENT")]
out += [l.rstrip() + "\n" for l in L[:end] if l[60:].strip() in keep]
out += [h("     1    C1", "# / TYPES OF OBSERV"), h("", "END OF HEADER")]
i = end + 1
while i < len(L) and L[i].strip():
    first = L[i]; n = int(first[29:32]); flag = int(first[26:29])
    if flag > 1:
        i += 1 + n; continue
    names = []
    while len(names) < n:
        names += [L[i][32 + 3 * k:35 + 3 * k] for k in range(12) if L[i][32 + 3 * k:35 + 3 * k].strip()]
        i += 1
    seen = []
    for s in names:
        v = L[i + c1 // 5][c1 % 5 * 16:c1 % 5 * 16 + 14]
        i += rows
        if s[0] == "G" and v.strip() and float(v) > 0:
            seen.append((s, v))
    for k in range(0, len(seen), 12):
        head = f"{first[:29]}{len(seen):3d}" if k == 0 else " " * 32
        out.append(head + "".join(s for s, _ in seen[k:k + 12]) + "\n")
    out += [v + "\n" for _, v in seen]
open(dst, "w").write("".join(out))
