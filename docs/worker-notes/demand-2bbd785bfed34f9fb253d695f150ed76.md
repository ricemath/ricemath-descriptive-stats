Plan: replace on: line in .github/workflows/ci.yml with branch-filtered trigger + concurrency; update any test/tool that reads old line; add CHANGELOG line under Unreleased.
Edited ci.yml, gate-prerequisites.mjs assertion, CHANGELOG. Next: run node --test on prerequisites file.
Done: ci.yml trigger text, prerequisite test updated and passing (52/52), CHANGELOG line. Full gate not run in this session (time limit); factory runs it.
