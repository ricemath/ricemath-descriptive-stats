# Descriptions for assistants: an entry for each function, true examples, a word search that finds them.
step "assistant: tools/check_assistant.py --self-test and check"
PYTHONPATH=python PYTHONDONTWRITEBYTECODE=1 RICEMATH_STATS_LIB="$PWD/target/release/libricemath_descriptive_stats_capi.so" python3 tools/check_assistant.py pyrmathstats --self-test
PYTHONPATH=python PYTHONDONTWRITEBYTECODE=1 RICEMATH_STATS_LIB="$PWD/target/release/libricemath_descriptive_stats_capi.so" python3 tools/check_assistant.py pyrmathstats
