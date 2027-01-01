I will inspect the retained Perl implementation and the five reported shared-page mismatches.
I will preserve the task scope and repair the language page using the repository's shared wording.
I will run focused page, language coverage, generator, and Perl checks; the factory will run the full gate.
Reproduced the five check_pages failures and inserted the exact shared In plain words paragraphs into the Perl t-test sections; next run the focused checks.
The page self-test and language coverage self-test/check pass; initial generated-file checks pass without regeneration. Perl test dependencies are available through the gate's PERL5LIB setting; next validate focused documentation and replay tests.
All checked page and binding generators agree with the retained implementation. mw-test does not route Perl .t files (it forwarded them to Cargo); use the gate's prove command for the named Perl tests after building the local C library.
The first prove run passed 31 binding checks but skipped C-backed streaming tests because the library build was still running. The page self-test is green; rerun the Perl tests with RICEMATH_STATS_LIB set when the build completes.
