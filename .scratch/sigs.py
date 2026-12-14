import re,glob
for f in sorted(glob.glob('src/*.rs')):
    if 'generated' in f: continue
    t=open(f).read().split('#[cfg(test)]')[0]
    for m in re.finditer(r'^\s*(?:pub )?(?:const )?fn (\w+)(<[^{;]*?>)?\(([^)]*)\)\s*(->[^{;]*)?[{;]',t,re.M|re.S):
        print(f, re.sub(r'\s+',' ',m.group(0)).strip()[:240])
