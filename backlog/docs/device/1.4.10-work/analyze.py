import re, sys, statistics as st
from collections import Counter

FIELDS = ["prepaint_ms","paint_ms","shape_ms","text_ms","bg_ms","frame_ms"]
pat = re.compile(r"perf: " + r" ".join(f+r"=([0-9.]+)" for f in FIELDS) +
                 r" panes=(\d+) cols=(\d+) rows=(\d+) painted=(\d+) rebuilt=(\d+) all=(\w+) draws=(\d+) tex=(\d+) bytes=(\d+)")

def pct(v, q):
    v = sorted(v)
    if not v: return float('nan')
    k = (len(v)-1)*q
    lo, hi = int(k), min(int(k)+1, len(v)-1)
    return v[lo] + (v[hi]-v[lo])*(k-lo)

def load(paths):
    rows=[]
    for p in paths:
        for line in open(p, errors='replace'):
            m = pat.search(line)
            if not m: continue
            g = m.groups()
            d = {f: float(g[i]) for i,f in enumerate(FIELDS)}
            d["panes"],d["cols"],d["rows"],d["painted"],d["rebuilt"] = map(int, g[6:11])
            d["all"] = g[11]=="true"; d["draws"],d["tex"],d["bytes"] = map(int, g[12:15])
            d["ts"] = line.split()[1]
            rows.append(d)
    return rows

def report(name, rows, sel=None):
    sub = [r for r in rows if (sel is None or sel(r))]
    print(f"\n== {name}: {len(sub)} frames" + (f" (of {len(rows)})" if len(sub)!=len(rows) else ""))
    if not sub: return
    print(f"{'field':12} {'p50':>7} {'p95':>7} {'p99':>7} {'max':>7} {'mean':>7}")
    for f in FIELDS:
        v=[r[f] for r in sub]
        print(f"{f:12} {pct(v,.5):7.2f} {pct(v,.95):7.2f} {pct(v,.99):7.2f} {max(v):7.2f} {st.mean(v):7.2f}")
    fr=[r["frame_ms"] for r in sub]
    over=sum(1 for x in fr if x>16.7)
    print(f"frame_ms >16.7 ms: {over}/{len(fr)} = {100*over/len(fr):.1f}%   >20: {sum(1 for x in fr if x>20)}   >25: {sum(1 for x in fr if x>25)}")
    print("frame_ms histogram:", dict(sorted(Counter(min(int(x//5)*5,45) for x in fr).items())))
    rb=Counter(r["rebuilt"] for r in sub)
    tot=len(sub)
    top=", ".join(f"{k}:{100*v/tot:.1f}%" for k,v in rb.most_common(6))
    print(f"rebuilt: {top}   all=true:{sum(1 for r in sub if r['all'])}  draws:{Counter(r['draws'] for r in sub).most_common(3)}")
    print(f"tex: {min(r['tex'] for r in sub)}..{max(r['tex'] for r in sub)}  bytes: {min(r['bytes'] for r in sub)}..{max(r['bytes'] for r in sub)}  cols,rows: {Counter((r['cols'],r['rows']) for r in sub).most_common(2)}")
    span = (sub[-1]["ts"], sub[0]["ts"])
    print(f"first..last ts: {span[1]} .. {span[0]}")

if __name__=="__main__":
    rows = load(sys.argv[1:])
    report(sys.argv[1:][0], rows)
    report("scrolling only (rebuilt>0)", rows, lambda r: r["rebuilt"]>0)
    report("idle (rebuilt=0)", rows, lambda r: r["rebuilt"]==0)
