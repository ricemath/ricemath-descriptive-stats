STATS-LINT-CLEAR-ALL: check the reasons for baseline exceptions (src/float.rs, src/lib.rs), fix Go findings
(go/scale.go, wilcoxon.go, two tests) with no behaviour change, and untrack the .scratch folder and ignore it.
- turn 4: read baseline, checker, Go files; next run golangci-lint.
- Both exceptions have specific reasons at the site and cannot be removed (f64 to f32 cast; SIMD unsafe).
- The 8 Go findings were already fixed on the base by 3b187d6b. Untracked .scratch (ruff I001). Next: gate.
- strict-golangci.yml was a throwaway probe; moved into ignored .scratch. rtk hides raw linter output.
- 2026-12-17T15:46:50Z launcher: no commit for 60 s; 214 s elapsed. Files changed so far: .gitignore, .scratch/examples.py, .scratch/old_README.md, .scratch/out/abs.txt, .scratch/out/erfc.txt, .scratch/out/exp.txt, .scratch/out/fisher_conditional_odds_ratio.txt, .scratch/out/fisher_exact.txt, .scratch/out/fisher_odds_ratio_interval.txt, .scratch/out/floor.txt, .scratch/out/from_f64.txt, .scratch/out/from_number.txt.
- 2026-12-17T15:47:51Z launcher: no commit for 60 s; 275 s elapsed. Files changed so far: .gitignore, .scratch/examples.py, .scratch/old_README.md, .scratch/out/abs.txt, .scratch/out/erfc.txt, .scratch/out/exp.txt, .scratch/out/fisher_conditional_odds_ratio.txt, .scratch/out/fisher_exact.txt, .scratch/out/fisher_odds_ratio_interval.txt, .scratch/out/floor.txt, .scratch/out/from_f64.txt, .scratch/out/from_number.txt.
