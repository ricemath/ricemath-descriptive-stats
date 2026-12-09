# demand-ab4f8278 notes

Task: resolve merge conflict of origin/dev-001 into the branch in docs/python-wheels.md.
Base (dev-001) switched Linux wheels to the manylinux container; the head text said `--compatibility linux`,
which the merged workflow and tools/check_pypi_publish.py now refuse. So the base text is kept.
The head intent (version 0.1.1 in the wheel file name) is kept as one line naming the 0.1.1 file name prefix.
- Resolved the conflict; next: check for markers and run the focused Rust test tests/wheels_manylinux.rs.
- No conflict markers left in docs/python-wheels.md. cargo test --test wheels_manylinux: 6 passed. Full gate not run here. Done.
