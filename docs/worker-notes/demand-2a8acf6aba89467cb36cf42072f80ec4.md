Start: check state of matlab/ and wasm/ vs missing list; continue prior work.
Impl exists; gate fails on clippy redundant_closure in wasm/src/lib.rs; fixing
clippy fixes in wasm/src/lib.rs; rerunning gate
gate run 2
Fixing lint std: remove allow attrs in wasm tests; ruff baseline mismatch (tools/matlab/gen_mex.py E501)
