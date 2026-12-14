I will reproduce the README Excel link failure and make the smallest documentation correction.
I will inspect the reported version mismatch against the repository rules and existing checks.
I will run focused checks followed by tools/gate.sh, keeping fixtures and gate rules unchanged.
The focused README link test passes and the real manifests agree; the version error in the supplied output is expected from a negative regression test. Next I will run the full gate to find any remaining failure.
