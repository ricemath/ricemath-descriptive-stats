Plan: write capi/tests/smoke.c (C99 checks of layouts, values, codes, detail), add gate step after the C99/C++11 header step.
Values: exact arithmetic values (mean, variance, median) that need no rounding; no fixture value typed.
Then run tools/gate.sh, try the swapped-field experiment, commit.
