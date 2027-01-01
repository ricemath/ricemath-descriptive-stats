# Gate step: the Kotlin, PHP, Swift and Visual Basic gate scripts stop when their tool is missing.
# Plain POSIX sh: the gate may read this file with dash. Each script must print MISSING TOOL and exit 1.
# The search text is written S[K]IPPED so that this file does not match its own search.
lang_tools_red=0
lang_bin="$PWD/target/language-gate-tools/bin"
mkdir -p "$lang_bin"
for name in bash dirname readlink; do
  ln -sf "$(command -v "$name")" "$lang_bin/$name"
done
for entry in "kotlin/gate.sh:kotlinc" "php/gate.sh:php" "swift/gate.sh:swift" "vb/gate.sh:dotnet"; do
  file=${entry%%:*}
  tool=${entry#*:}
  status=0
  output=$(PATH="$lang_bin" "$lang_bin/bash" "$file" 2>&1) || status=$?
  if [ "$status" -ne 1 ]; then
    echo "64-language-gate-tools.sh: $file with no $tool exits $status, want 1" >&2
    lang_tools_red=1
  fi
  if ! printf '%s\n' "$output" | grep -qx "MISSING TOOL: $tool"; then
    echo "64-language-gate-tools.sh: $file does not print MISSING TOOL: $tool" >&2
    lang_tools_red=1
  fi
done
for file in kotlin/gate.sh php/gate.sh swift/gate.sh vb/gate.sh; do
  if grep -n 'S[K]IPPED' "$file" >/dev/null; then
    echo "64-language-gate-tools.sh: $file has a skipped-check line" >&2
    lang_tools_red=1
  fi
done
if [ "$lang_tools_red" -ne 0 ]; then
  exit 1
fi
echo "language gate scripts stop on a missing tool: ok"
