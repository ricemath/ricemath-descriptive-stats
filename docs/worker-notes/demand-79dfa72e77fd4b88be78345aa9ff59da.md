Plan: resolve 18 merge-conflicted files by keeping both sides' intent; remove all conflict markers; check tests/doc_examples.rs and tests/docs_rustdoc.rs and tools/check_fixtures.py; commit on this branch.
Why: the task asks for a clean merge of base 05f6260 into the task branch with no markers left.
- resolved 18 files; counts set to measured merged values 59 and 120; next: run doc tests and fixture check
- final: doc tests pass, check_fixtures 17 match; committing
