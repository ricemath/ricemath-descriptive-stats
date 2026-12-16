import json, collections
for d in ['correlation', 'mw-wilcoxon', 'fisher']:
    j = json.load(open('docs/sources/mutants-' + d + '/mutants.out/outcomes.json'))
    c = collections.Counter()
    miss = []
    for o in j['outcomes']:
        s = o['summary']
        sc = o['scenario']
        if sc == 'Baseline':
            print(d, 'baseline', s)
            continue
        m = sc['Mutant']
        c[(m['file'], s)] += 1
        if s in ('MissedMutant', 'Timeout'):
            miss.append((m['file'], m['span']['start']['line'], m['span']['start']['column'], m['function']['function_name'], m['replacement'], s))
    print(d, j.get('total_mutants'), sorted(c.items()))
    for x in miss:
        print(' ', x)
