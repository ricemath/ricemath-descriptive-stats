import sys, os
sys.path.insert(0, os.path.join(os.path.dirname(__file__)))
from examples import EX


def prog(name):
    imp, body, fall = EX[name]
    items = sorted([i.strip() for i in imp.split(',')], key=lambda n: (n[0].islower(), n))
    if len(items) == 1:
        names = items[0]
    else:
        names = chr(123) + ", ".join(items) + chr(125)
    use = "use ricemath_descriptive_stats::" + names + ";"
    head = "fn main() -> Result<(), ricemath_descriptive_stats::Error> " + chr(123) if fall else "fn main() " + chr(123)
    lines = [use, "", head] + ["    " + b for b in body] + (["    Ok(())"] if fall else []) + [chr(125)]
    return "\n".join(lines) + "\n"


if __name__ == "__main__":
    for n in EX:
        open(".scratch/runner/src/bin/%s.rs" % n, "w").write(prog(n))
