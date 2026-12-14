import subprocess, os, glob, sys
sys.path.insert(0, ".scratch")
import stage_a
from examples import EX

runner = ".scratch/runner"
for n in EX:
    open(f"{runner}/src/bin/{n}.rs", "w").write(stage_a.prog(n))
subprocess.run(["rustfmt", "--edition", "2024"] + glob.glob(f"{runner}/src/bin/*.rs"), check=True)
r = subprocess.run(["cargo", "build", "--offline", "-q"], cwd=runner, capture_output=True, text=True)
print(r.stderr[-3000:])
for n in EX:
    r = subprocess.run([f"{runner}/target/debug/{n}"], capture_output=True, text=True)
    if r.returncode != 0:
        print("FAIL", n, r.stderr)
    open(f".scratch/out/{n}.txt", "w").write(r.stdout)
    print(n, repr(r.stdout))
