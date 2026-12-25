*> RmStatsTestResult, RmStatsInterval and their single-precision twins.
       01 RM-TEST-RESULT.
          05 RM-STATISTIC             COMP-2.
          05 RM-P-VALUE               COMP-2.
       01 RM-TEST-RESULT-F32.
          05 RM-STATISTIC-F32         COMP-1.
          05 RM-P-VALUE-F32           COMP-1.
       01 RM-INTERVAL.
          05 RM-LOWER                 COMP-2.
          05 RM-UPPER                 COMP-2.
       01 RM-INTERVAL-F32.
          05 RM-LOWER-F32             COMP-1.
          05 RM-UPPER-F32             COMP-1.
*> RmStatsAdK, RmStatsKaplanMeier, RmStatsKaplanMeierMean, RmStatsLogrank and RmStatsCensoredKendall.
*> A flag array (uint8_t) is BINARY-CHAR UNSIGNED, one byte for each value: 0 is a limit, 1 a detected value.
       01 RM-AD-K.
          05 RM-ADK-STATISTIC         COMP-2.
          05 RM-ADK-MEAN              COMP-2.
          05 RM-ADK-VARIANCE          COMP-2.
          05 RM-ADK-P-VALUE           COMP-2.
       01 RM-KM-FIT.
          05 RM-KM-STEPS              BINARY-DOUBLE UNSIGNED.
          05 RM-KM-BELOW-FIRST        COMP-2.
          05 RM-KM-BELOW-VARIANCE     COMP-2.
       01 RM-KM-MEAN-FIT.
          05 RM-KMM-MEAN              COMP-2.
          05 RM-KMM-VARIANCE          COMP-2.
          05 RM-KMM-RESTRICTED        BINARY-LONG.
          05 FILLER                   BINARY-LONG.
       01 RM-LOGRANK.
          05 RM-LR-SCORE              COMP-2.
          05 RM-LR-VARIANCE           COMP-2.
          05 RM-LR-STATISTIC          COMP-2.
          05 RM-LR-P-VALUE            COMP-2.
       01 RM-CENSORED-KENDALL.
          05 RM-GK-TAU                COMP-2.
          05 RM-GK-SCORE              COMP-2.
          05 RM-GK-VARIANCE           COMP-2.
          05 RM-GK-STATISTIC          COMP-2.
          05 RM-GK-P-VALUE            COMP-2.
