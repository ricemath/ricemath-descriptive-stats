Plan: read AGENTS.md, java pkg, gate; write tools/gen_kotlin.py, kotlin/gate.sh, TestMain.kt, README.
- read java pkg + check_pages; writing tools/gen_kotlin.py (wrappers over Java via aliases, C names in KDoc)
- design: generator emits wrappers+typealiases+tsv+page sections (plain words from functions.md via check_pages)
- generator written & runs; next kotlin/gate.sh, TestMain.kt, ruff
- TestMain.kt written; need gate.sh, page rows for tsv funcs, ruff
- 2026-12-27T23:20:20Z launcher: no commit for 60 s; 397 s elapsed. Files changed so far: docs/worker-notes/demand-fecf7c9f774e4ffda7125dc2696e889d.md, kotlin/README.md, kotlin/gate.sh, kotlin/not-in-this-package.tsv, kotlin/src/main/kotlin/com/ricemath/descriptivestats/kotlin/ExponentialMoments.kt, kotlin/src/main/kotlin/com/ricemath/descriptivestats/kotlin/ExponentialMomentsF32.kt, kotlin/src/main/kotlin/com/ricemath/descriptivestats/kotlin/QuantileSketch.kt, kotlin/src/main/kotlin/com/ricemath/descriptivestats/kotlin/QuantileSketchF32.kt, kotlin/src/main/kotlin/com/ricemath/descriptivestats/kotlin/RunningCovariance.kt, kotlin/src/main/kotlin/com/ricemath/descriptivestats/kotlin/RunningCovarianceF32.kt, kotlin/src/main/kotlin/com/ricemath/descriptivestats/kotlin/RunningHistogram.kt, kotlin/src/main/kotlin/com/ricemath/descriptivestats/kotlin/RunningHistogramF32.kt.
- committed; gate ran except page test fix; rerun gate
