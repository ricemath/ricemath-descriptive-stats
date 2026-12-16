import json
j = json.load(open('docs/sources/mutants-fisher/mutants.out/outcomes.json'))
for o in j['outcomes'][:400]:
    sc = o['scenario']
    if sc != 'Baseline' and sc['Mutant']['span']['start']['line'] in (96, 285):
        print(sc['Mutant']['name'], o['summary'])
