# Language coverage

Each language folder of this library aims to have the same functions as the C header. When a language
does not have a function, and cannot have it, this page says why. A function that is not written yet
is not listed here. The files `tools/language_gaps/LANGUAGE.txt` list those functions, one file per language,
and each list only becomes shorter. A language with no gap has no file.

| language | function | reason |
| --- | --- | --- |
| java | running_histogram_init | the name is RunningHistogram(double[] edges) |
| java | running_histogram_merge | the name is RunningHistogram.merge |
| java | running_histogram_push_array | the name is RunningHistogram.pushArray |
| java | running_histogram_push_array_skipping | the name is RunningHistogram.pushArraySkipping |
| java | running_histogram_quantile_bins | the name is RunningHistogram.quantileBins |
| java | running_sketch_init | the name is QuantileSketch(double relativeError, double minAbs, int length) |
| java | running_sketch_merge | the name is QuantileSketch.merge |
| java | running_sketch_push_array | the name is QuantileSketch.pushArray |
| java | running_sketch_push_array_skipping | the name is QuantileSketch.pushArraySkipping |
| java | running_sketch_quantile | the name is QuantileSketch.quantile |

`tools/language_gaps/LANGUAGE.txt`: change only the file of your language, with
`python3 -I tools/check_language_functions.py --write`. After a merge conflict in
`tools/language_gaps.txt` or in this folder: take the version of the base (when the base does not
have the file, `git rm` it), then run the same command. Never join both sides: this brings back
lines of finished functions.
