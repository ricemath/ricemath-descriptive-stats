      * Status kinds, detail flags and argument codes of ricemath_descriptive_stats.h.
      * A status is a BINARY-LONG. The kind is FUNCTION MOD (status, 256).
       78 RM-STATS-OK                    VALUE 0.
       78 RM-STATS-INVALID-INPUT         VALUE 1.
       78 RM-STATS-NO-VALUE              VALUE 2.
       78 RM-STATS-NULL-POINTER          VALUE 3.
       78 RM-STATS-PANIC                 VALUE 4.
       78 RM-STATS-UNKNOWN-ERROR         VALUE 5.
      * Bits of RM-DETAIL-SET.
       78 RM-STATS-DETAIL-EXPECTED       VALUE 1.
       78 RM-STATS-DETAIL-FOUND          VALUE 2.
       78 RM-STATS-DETAIL-INDEX          VALUE 4.
       78 RM-STATS-DETAIL-EXPECTED-VALUE VALUE 8.
       78 RM-STATS-DETAIL-FOUND-VALUE    VALUE 16.
