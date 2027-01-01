# Language gate scripts stop on a missing tool

- The Kotlin, PHP, Swift and Visual Basic gate scripts print `MISSING TOOL: name` and exit 1 when their tool is not installed. They no longer print SKIPPED and exit 0.
- New gate step tools/gate.d/64-language-gate-tools.sh checks this with a PATH that has only bash, dirname and readlink.
