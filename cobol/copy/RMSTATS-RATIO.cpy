*> RmStatsRatio of ricemath_descriptive_stats.h (ratio of two sample means with Fieller limits).
*> A limit that does not exist is NaN and RM-RATIO-KIND says which limits exist; read the kind before a limit.
       78 RM-RATIO-BOUNDED               VALUE 0.
       78 RM-RATIO-OUTSIDE               VALUE 1.
       78 RM-RATIO-AT-MOST               VALUE 2.
       78 RM-RATIO-AT-LEAST              VALUE 3.
       78 RM-RATIO-UNLIMITED             VALUE 4.
*> Variances argument: 0 pooled, 1 Welch.
       01 RM-RATIO.
          05 RM-RATIO-VALUE           COMP-2.
          05 RM-RATIO-DF              COMP-2.
          05 RM-RATIO-T-QUANTILE      COMP-2.
          05 RM-RATIO-LOWER           COMP-2.
          05 RM-RATIO-UPPER           COMP-2.
          05 RM-RATIO-UP-TO           COMP-2.
          05 RM-RATIO-FROM            COMP-2.
          05 RM-RATIO-KIND            BINARY-LONG.
          05 FILLER                   BINARY-LONG.
