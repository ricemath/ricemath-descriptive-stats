Plan: add C ABI for streaming moments (plain struct, init/push/push_array/merge/getters) in capi, regenerate header, then wrap in languages one by one, committing after each. Start with capi + C test, then Python/others as time permits.
capi exports added (rm_stats_running_*, rm_stats_exponential_moments_*), header regenerated; next: C test, then wrappers
C test capi/tests/streaming.rs passes; next python ctypes/others
python ctypes class + tests done (3 pass); next: gate-level checks, docs, other languages as time allows
docs, changelog done; remaining languages not done; running gate pieces
