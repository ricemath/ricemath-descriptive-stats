# Each language has each function of the C header, or a reason, or a line in the gap list.
python3 -I tools/check_language_functions.py --self-test
python3 -I tools/check_language_functions.py
python3 -I tools/check_language_functions.py --exports target/release/libricemath_descriptive_stats_capi.so
