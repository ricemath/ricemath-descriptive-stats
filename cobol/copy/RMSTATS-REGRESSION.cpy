*> Result records of the fit functions: RmStatsLineFit, RmStatsOriginFit, RmStatsBand,
*> RmStatsFitSummary and RmStatsTheilSen. Single-precision twins end in -F32 and use COMP-1.
       01 RM-LINE-FIT.
          05 RM-LF-SLOPE              COMP-2.
          05 RM-LF-INTERCEPT          COMP-2.
          05 RM-LF-SLOPE-SE           COMP-2.
          05 RM-LF-INTERCEPT-SE       COMP-2.
          05 RM-LF-COVARIANCE         COMP-2.
          05 RM-LF-R-SQUARED          COMP-2.
          05 RM-LF-RESIDUAL-SD        COMP-2.
          05 RM-LF-T-SLOPE            COMP-2.
          05 RM-LF-P-SLOPE            COMP-2.
          05 RM-LF-DF                 COMP-2.
       01 RM-LINE-FIT-F32.
          05 RM-LF-SLOPE-F32          COMP-1.
          05 RM-LF-INTERCEPT-F32      COMP-1.
          05 RM-LF-SLOPE-SE-F32       COMP-1.
          05 RM-LF-INTERCEPT-SE-F32   COMP-1.
          05 RM-LF-COVARIANCE-F32     COMP-1.
          05 RM-LF-R-SQUARED-F32      COMP-1.
          05 RM-LF-RESIDUAL-SD-F32    COMP-1.
          05 RM-LF-T-SLOPE-F32        COMP-1.
          05 RM-LF-P-SLOPE-F32        COMP-1.
          05 RM-LF-DF-F32             COMP-1.
       01 RM-ORIGIN-FIT.
          05 RM-OF-SLOPE              COMP-2.
          05 RM-OF-SLOPE-SE           COMP-2.
          05 RM-OF-R-SQUARED          COMP-2.
          05 RM-OF-RESIDUAL-SD        COMP-2.
          05 RM-OF-T-SLOPE            COMP-2.
          05 RM-OF-P-SLOPE            COMP-2.
          05 RM-OF-DF                 COMP-2.
       01 RM-ORIGIN-FIT-F32.
          05 RM-OF-SLOPE-F32          COMP-1.
          05 RM-OF-SLOPE-SE-F32       COMP-1.
          05 RM-OF-R-SQUARED-F32      COMP-1.
          05 RM-OF-RESIDUAL-SD-F32    COMP-1.
          05 RM-OF-T-SLOPE-F32        COMP-1.
          05 RM-OF-P-SLOPE-F32        COMP-1.
          05 RM-OF-DF-F32             COMP-1.
       01 RM-BAND.
          05 RM-BAND-ESTIMATE         COMP-2.
          05 RM-BAND-CONF-LOWER       COMP-2.
          05 RM-BAND-CONF-UPPER       COMP-2.
          05 RM-BAND-PRED-LOWER       COMP-2.
          05 RM-BAND-PRED-UPPER       COMP-2.
       01 RM-BAND-F32.
          05 RM-BAND-ESTIMATE-F32     COMP-1.
          05 RM-BAND-CONF-LOWER-F32   COMP-1.
          05 RM-BAND-CONF-UPPER-F32   COMP-1.
          05 RM-BAND-PRED-LOWER-F32   COMP-1.
          05 RM-BAND-PRED-UPPER-F32   COMP-1.
       01 RM-FIT-SUMMARY.
          05 RM-FS-R-SQUARED          COMP-2.
          05 RM-FS-RESIDUAL-SD        COMP-2.
          05 RM-FS-DF                 COMP-2.
       01 RM-FIT-SUMMARY-F32.
          05 RM-FS-R-SQUARED-F32      COMP-1.
          05 RM-FS-RESIDUAL-SD-F32    COMP-1.
          05 RM-FS-DF-F32             COMP-1.
       01 RM-THEIL-SEN.
          05 RM-TS-SLOPE              COMP-2.
          05 RM-TS-INTERCEPT          COMP-2.
          05 RM-TS-SLOPE-LOWER        COMP-2.
          05 RM-TS-SLOPE-UPPER        COMP-2.
       01 RM-THEIL-SEN-F32.
          05 RM-TS-SLOPE-F32          COMP-1.
          05 RM-TS-INTERCEPT-F32      COMP-1.
          05 RM-TS-SLOPE-LOWER-F32    COMP-1.
          05 RM-TS-SLOPE-UPPER-F32    COMP-1.
