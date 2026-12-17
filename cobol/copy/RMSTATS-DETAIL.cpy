      * RmStatsErrorDetail (208 bytes). Pass it BY REFERENCE as the last argument.
       01 RM-ERROR-DETAIL.
          05 RM-DETAIL-CODE           BINARY-LONG.
          05 RM-DETAIL-SET            BINARY-LONG UNSIGNED.
          05 RM-DETAIL-EXPECTED       BINARY-DOUBLE UNSIGNED.
          05 RM-DETAIL-FOUND          BINARY-DOUBLE UNSIGNED.
          05 RM-DETAIL-INDEX          BINARY-DOUBLE UNSIGNED.
          05 RM-DETAIL-EXPECTED-VALUE COMP-2.
          05 RM-DETAIL-FOUND-VALUE    COMP-2.
          05 RM-DETAIL-FIELD          PIC X(32).
          05 RM-DETAIL-REASON         PIC X(128).
