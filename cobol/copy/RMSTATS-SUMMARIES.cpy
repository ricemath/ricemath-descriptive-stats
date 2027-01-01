*> Sample and comparison records matching the C ABI.
*> FILLER fields preserve C alignment after the f64 presence flags.
       01 RM-SAMPLE-SUMMARY.
          05 RM-SS-COUNT                       BINARY-DOUBLE UNSIGNED.
          05 RM-SS-MEAN                        COMP-2.
          05 RM-SS-VARIANCE                    COMP-2.
          05 RM-SS-STD-DEV                     COMP-2.
          05 RM-SS-STD-ERROR                   COMP-2.
          05 RM-SS-MEAN-LOW                    COMP-2.
          05 RM-SS-MEAN-HIGH                   COMP-2.
          05 RM-SS-SMALLEST                    COMP-2.
          05 RM-SS-Q1                          COMP-2.
          05 RM-SS-MEDIAN                      COMP-2.
          05 RM-SS-Q3                          COMP-2.
          05 RM-SS-LARGEST                     COMP-2.
          05 RM-SS-IQR                         COMP-2.
          05 RM-SS-SKEWNESS                    COMP-2.
          05 RM-SS-HAS-SKEWNESS                BINARY-LONG.
          05 FILLER                           BINARY-LONG.
          05 RM-SS-KURTOSIS                    COMP-2.
          05 RM-SS-HAS-KURTOSIS                BINARY-LONG.
          05 FILLER                           BINARY-LONG.
       01 RM-SAMPLE-SUMMARY-F32.
          05 RM-SS-COUNT-F32                   BINARY-DOUBLE UNSIGNED.
          05 RM-SS-MEAN-F32                    COMP-1.
          05 RM-SS-VARIANCE-F32                COMP-1.
          05 RM-SS-STD-DEV-F32                 COMP-1.
          05 RM-SS-STD-ERROR-F32               COMP-1.
          05 RM-SS-MEAN-LOW-F32                COMP-1.
          05 RM-SS-MEAN-HIGH-F32               COMP-1.
          05 RM-SS-SMALLEST-F32                COMP-1.
          05 RM-SS-Q1-F32                      COMP-1.
          05 RM-SS-MEDIAN-F32                  COMP-1.
          05 RM-SS-Q3-F32                      COMP-1.
          05 RM-SS-LARGEST-F32                 COMP-1.
          05 RM-SS-IQR-F32                     COMP-1.
          05 RM-SS-SKEWNESS-F32                COMP-1.
          05 RM-SS-HAS-SKEWNESS-F32            BINARY-LONG.
          05 RM-SS-KURTOSIS-F32                COMP-1.
          05 RM-SS-HAS-KURTOSIS-F32            BINARY-LONG.
       01 RM-GROUP-COMPARISON.
          05 RM-GC-COUNT-X                     BINARY-DOUBLE UNSIGNED.
          05 RM-GC-COUNT-Y                     BINARY-DOUBLE UNSIGNED.
          05 RM-GC-MEAN-X                      COMP-2.
          05 RM-GC-MEAN-Y                      COMP-2.
          05 RM-GC-DIFFERENCE                  COMP-2.
          05 RM-GC-T                           COMP-2.
          05 RM-GC-DF                          COMP-2.
          05 RM-GC-P-TWO-SIDED                 COMP-2.
          05 RM-GC-DIFFERENCE-LOW              COMP-2.
          05 RM-GC-DIFFERENCE-HIGH             COMP-2.
          05 RM-GC-COHEN-D                     COMP-2.
          05 RM-GC-HEDGES-G                    COMP-2.
          05 RM-GC-G-LOW                       COMP-2.
          05 RM-GC-G-HIGH                      COMP-2.
       01 RM-GROUP-COMPARISON-F32.
          05 RM-GC-COUNT-X-F32                 BINARY-DOUBLE UNSIGNED.
          05 RM-GC-COUNT-Y-F32                 BINARY-DOUBLE UNSIGNED.
          05 RM-GC-MEAN-X-F32                  COMP-1.
          05 RM-GC-MEAN-Y-F32                  COMP-1.
          05 RM-GC-DIFFERENCE-F32              COMP-1.
          05 RM-GC-T-F32                       COMP-1.
          05 RM-GC-DF-F32                      COMP-1.
          05 RM-GC-P-TWO-SIDED-F32             COMP-1.
          05 RM-GC-DIFFERENCE-LOW-F32          COMP-1.
          05 RM-GC-DIFFERENCE-HIGH-F32         COMP-1.
          05 RM-GC-COHEN-D-F32                 COMP-1.
          05 RM-GC-HEDGES-G-F32                COMP-1.
          05 RM-GC-G-LOW-F32                   COMP-1.
          05 RM-GC-G-HIGH-F32                  COMP-1.
       01 RM-PAIRED-COMPARISON.
          05 RM-PC-COUNT                       BINARY-DOUBLE UNSIGNED.
          05 RM-PC-MEAN-DIFFERENCE             COMP-2.
          05 RM-PC-SD-DIFFERENCE               COMP-2.
          05 RM-PC-T                           COMP-2.
          05 RM-PC-DF                          COMP-2.
          05 RM-PC-P-TWO-SIDED                 COMP-2.
          05 RM-PC-DIFFERENCE-LOW              COMP-2.
          05 RM-PC-DIFFERENCE-HIGH             COMP-2.
          05 RM-PC-EFFECT-DZ                   COMP-2.
          05 RM-PC-DZ-LOW                      COMP-2.
          05 RM-PC-DZ-HIGH                     COMP-2.
       01 RM-PAIRED-COMPARISON-F32.
          05 RM-PC-COUNT-F32                   BINARY-DOUBLE UNSIGNED.
          05 RM-PC-MEAN-DIFFERENCE-F32         COMP-1.
          05 RM-PC-SD-DIFFERENCE-F32           COMP-1.
          05 RM-PC-T-F32                       COMP-1.
          05 RM-PC-DF-F32                      COMP-1.
          05 RM-PC-P-TWO-SIDED-F32             COMP-1.
          05 RM-PC-DIFFERENCE-LOW-F32          COMP-1.
          05 RM-PC-DIFFERENCE-HIGH-F32         COMP-1.
          05 RM-PC-EFFECT-DZ-F32               COMP-1.
          05 RM-PC-DZ-LOW-F32                  COMP-1.
          05 RM-PC-DZ-HIGH-F32                 COMP-1.
