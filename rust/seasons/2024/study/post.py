"""Everything after the main runs, as fixed in PROTOCOL.md. Written before any main run was read.

python post.py EXE RUNS STEP...   steps: choose main removal worlds read
RUNS holds H1..H5 and F1..F5 (search folders); output goes to RUNS/post. A step whose output exists is not played again.
"""
import hashlib, json, math, os, subprocess, sys
from itertools import combinations
from pathlib import Path

EXE, RUNS = sys.argv[1], Path(sys.argv[2])
OUT = RUNS / 'post'
OUT.mkdir(exist_ok=True)
WORLDS = Path(__file__).resolve().parent.parent / 'worlds'
NAMES = [f'{a}{s}' for a in 'HF' for s in range(1, 6)]
REFS = ['loops', 'cycle', 'guard', 'dedicated']
T4, Z997 = 2.776, 2.968
# Only for trying the script: divides all numbers of pairs.
TEST = int(os.environ.get('POST_TEST', 1))


def world(name):
    """The TRIAL_ settings of a world file."""
    bash = os.environ.get('BASH_EXE', 'bash')
    text = subprocess.run([bash, '-c', f'. "{(WORLDS / name).as_posix()}"; env'], capture_output=True, text=True, check=True,
                          env={k: v for k, v in os.environ.items() if not k.startswith('TRIAL_')}).stdout
    return dict(l.split('=', 1) for l in text.splitlines() if l.startswith('TRIAL_'))


def league(name, a, b, seed, pairs, env='likely.env', more={}):
    """{(a, b): margins} for lists of (name, side)."""
    pairs = max(2, pairs // TEST)
    out = OUT / f'{name}.json'
    if not out.exists():
        for k, x in (('a', a), ('b', b)):
            (OUT / f'{name}.{k}.txt').write_text(''.join(f'{n} {c}\n' for n, c in x), newline='\n')
        e = {k: v for k, v in os.environ.items() if not k.startswith('TRIAL_')} | world(env) | more
        subprocess.run([EXE, 'league', str(OUT / f'{name}.a.txt'), str(OUT / f'{name}.b.txt'), str(seed), str(pairs), str(out)],
                       env=e, check=True, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
    return {(r['a'], r['b']): r['margins'] for r in json.loads(out.read_text())['rows']}


mean = lambda x: sum(x) / len(x)
def var(x):
    m = mean(x)
    return sum((v - m) ** 2 for v in x) / (len(x) - 1)
def two_way(m, rows, cols):
    """Mean over a table and its interval when the search seeds of both sides are the sample."""
    r = [mean([m[a, b] for b in cols]) for a in rows]
    c = [mean([m[a, b] for a in rows]) for b in cols]
    return mean(r), T4 * math.sqrt(var(r) / len(r) + var(c) / len(c))
entry = lambda n: f'prog:{(OUT / "entries" / f"{n}.json").as_posix()}'
other = lambda n: [x for x in NAMES if x[0] != n[0]]


def choose():
    final = [(f'{n}.{k}', f'prog:{(RUNS / n / "finalists.json").as_posix()}@{k}') for n in NAMES for k in range(12)]
    pool = [f for f in final if int(f[0].split('.')[1]) < 4]
    run = lambda x: x.split('.')[0]
    def rank(t):
        names = {a for a, _ in t}
        return {n: sorted(((mean([mean(m) for (a, b), m in t.items() if a == x and run(b) != n]), x) for x in names if run(x) == n), reverse=True) for n in NAMES}
    one = rank(league('round1', final, pool, 690000, 32))
    left = [x for n in NAMES for _, x in one[n][:4]]
    two = rank(league('round2', [f for f in final if f[0] in left], pool, 693000, 100))
    (OUT / 'entries').mkdir(exist_ok=True)
    rows = {}
    for n in NAMES:
        score, x = two[n][0]
        plan = json.loads((RUNS / n / 'finalists.json').read_text())[int(x.split('.')[1])]
        f = OUT / 'entries' / f'{n}.json'
        text = json.dumps(plan, indent=1)
        assert not f.exists() or f.read_text() == text, 'entries are frozen'
        f.write_text(text, newline='\n')
        rows[n] = {'finalist': x, 'id': plan['id'], 'round2': score, 'all': two[n], 'sha256': hashlib.sha256(f.read_bytes()).hexdigest()}
        print(n, x, 'plan', plan['id'], f'{score:+.1f}', rows[n]['sha256'])
    (OUT / 'entries.json').write_text(json.dumps(rows, indent=1))


def table(t, rows, cols):
    print(' ' * 10 + ''.join(f'{c:>8}' for c in cols))
    for r in rows:
        print(f'{r:<10}' + ''.join(f'{mean(t[r, c]):8.1f}' for c in cols) + f'   mean {mean([mean(t[r, c]) for c in cols]):6.1f}')


H, F = NAMES[:5], NAMES[5:]
def result():
    t = league('main', [(n, entry(n)) for n in NAMES] + [(r, r) for r in REFS], [(n, entry(n)) for n in NAMES], 695000, 200)
    table(t, NAMES + REFS, NAMES)
    m = {k: mean(v) for k, v in t.items()}
    print('H against F: %+.2f +- %.2f (two-way, 95%%)' % two_way(m, H, F))
    print('won by H:', sum(m[a, b] > 0 for a in H for b in F), 'of 25')


def removal():
    for arm in (H, F):
        side = [(f'{n}:{"".join(map(str, s))}', entry(n) + ''.join(f'!loop={k}' for k in range(3) if k not in s))
                for n in arm for r in range(4) for s in combinations(range(3), r)]
        side += [(f'{n}:idle{k}', entry(n) + f'!idle={k}') for n in arm for k in range(3)]
        t = league(f'removal-{arm[0][0]}', side, [(n, entry(n)) for n in other(arm[0])], 696000, 200)
        for n in arm:
            # One number per fixture: the mean over the five opponents.
            v = lambda s: [mean(x) for x in zip(*(t[f'{n}:{s}', b] for b in other(n)))]
            full = v('012')
            print(f'{n}: {mean(full):+.1f}')
            for k in range(3):
                rest = ''.join(str(j) for j in range(3) if j != k)
                print(f'   robot {k}: parked {mean(v(f"idle{k}")) - mean(full):+.1f}, plain loop {mean(v(rest)) - mean(full):+.1f}')
            for a, b in combinations(range(3), 2):
                c = 3 - a - b
                s = lambda *x: v(''.join(map(str, sorted(x))))
                d = [p - q - r + z for p, q, r, z in zip(full, s(a, c), s(b, c), s(c))]
                ci = Z997 * math.sqrt(var(d) / len(d))
                print(f'   robots {a} and {b} together: {mean(d):+.1f} +- {ci:.1f} (99.7%){"  TEAMWORK" if mean(d) > ci else "  in the way of each other" if -mean(d) > ci else ""}')


def worlds():
    both = [(n, entry(n)) for n in NAMES]
    files = ['likely.env'] + sorted(f.name for f in WORLDS.glob('q*.env')) + ['all-low.env', 'all-high.env', 'blocker']
    for f in files:
        x = ('likely.env', {'TRIAL_BLOCKER': '1'}) if f == 'blocker' else (f, {})
        t = league(f'world-{f.removesuffix(".env")}', both + [('loops', 'loops'), ('cycle', 'cycle')], both, 697000, 100, *x)
        m = {k: mean(v) for k, v in t.items()}
        d, ci = two_way(m, H, F)
        per = [mean([m[a, b] for b in other(a)]) for a in NAMES]
        print(f'{f.removesuffix(".env"):<9} H-F {d:+6.1f} +- {ci:4.1f} | each v other arm ' + ' '.join(f'{x:+6.1f}' for x in per) + f' | loops v H {mean([m["loops", b] for b in H]):+6.1f} v F {mean([m["loops", b] for b in F]):+6.1f}', flush=True)


def refits():
    """RUNS/refit/{a,b,c}{1..5}: see PROTOCOL.md, measure 6."""
    last = lambda n: f'prog:{(RUNS / "refit" / n / "last.json").as_posix()}'
    for k in 'abc':
        for s in range(1, 6):
            d = RUNS / 'refit' / f'{k}{s}'
            (d / 'last.json').write_text(json.dumps(json.loads((d / 'state.json').read_text())['hall'][-1]))
    g = {k: [f'{k}{s}' for s in range(1, 6)] for k in 'abc'}
    t = league('refits', [(n, last(n)) for n in g['a'] + g['b']] + [(n, entry(n)) for n in H], [(n, last(n)) for n in g['c']] + [(n, entry(n)) for n in F], 698000, 200)
    table(t, g['a'] + g['b'] + H, g['c'] + F)
    m = {k: mean(v) for k, v in t.items()}
    print('a against c: %+.2f +- %.2f' % two_way(m, g['a'], g['c']))
    for name, cols in (('the refitted F plans', g['c']), ('the F entries', F)):
        d = [mean([m[f'a{s}', c] - m[f'b{s}', c] for c in cols]) for s in range(1, 6)]
        print(f'a - b against {name}:', ' '.join(f'{x:+.1f}' for x in d), f'mean {mean(d):+.2f} +- {T4 * math.sqrt(var(d) / 5):.2f}')


for s in sys.argv[3:]:
    print(f'== {s}', flush=True)
    {'choose': choose, 'main': result, 'removal': removal, 'worlds': worlds, 'refits': refits}[s]()
