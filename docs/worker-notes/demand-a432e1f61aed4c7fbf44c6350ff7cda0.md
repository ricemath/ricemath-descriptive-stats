Removed every `have` call in tools/gate.sh; mh_style, mh_lint, mh_metric, mkoctfile and octave are now in the fail-early prerequisite list and their steps run unconditionally.
Added the same tools to the list in .github/workflows/gate-prerequisites.mjs.
The node test and the full gate were not run: the sandbox refused the command.
