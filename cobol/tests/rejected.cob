*> Given input the C library rejects, the call returns a status and the program goes on.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. REJECTED.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       COPY RMSTATS-CODES.
       COPY RMSTATS-DETAIL.
       01 DATA-TBL.
          05 DV                        COMP-2 OCCURS 3.
       01 SHORT-TBL.
          05 SV                        COMP-2 OCCURS 2.
       01 NAN-BITS                     BINARY-DOUBLE UNSIGNED
                                        VALUE 9221120237041090560.
       01 NAN-VALUE REDEFINES NAN-BITS COMP-2.
       01 LEN3                         BINARY-DOUBLE UNSIGNED VALUE 3.
       01 LEN2                         BINARY-DOUBLE UNSIGNED VALUE 2.
       01 LEN0                         BINARY-DOUBLE UNSIGNED VALUE 0.
       01 P-VALUE                      COMP-2.
       01 KIND-CODE                    BINARY-LONG VALUE 0.
       01 RES                          COMP-2.
       01 RC                           BINARY-LONG.
       01 KIND                         BINARY-LONG.
       01 NULL-PTR                     POINTER VALUE NULL.
       01 TEXT-PTR                     POINTER.
       LINKAGE SECTION.
       01 FAILURES                     BINARY-LONG.
       01 C-TEXT                       PIC X(64).
       PROCEDURE DIVISION USING FAILURES.
       MAIN-PARA.
           MOVE 1.0 TO DV(1)
           MOVE 2.0 TO DV(2)
           MOVE 3.0 TO DV(3)
           MOVE 1.0 TO SV(1)
           MOVE 2.0 TO SV(2)
*> An empty slice is invalid input, and the detail names the field.
           CALL STATIC "rm_stats_mean" USING
               BY REFERENCE DATA-TBL BY VALUE LEN0
               BY REFERENCE RES RM-ERROR-DETAIL RETURNING RC
           COMPUTE KIND = FUNCTION MOD(RC, 256)
           IF KIND NOT = RM-STATS-INVALID-INPUT
               PERFORM FAIL-IT
               DISPLAY "FAIL: empty mean is rejected"
           END-IF
           IF RM-DETAIL-FIELD(1:4) NOT = "data"
               PERFORM FAIL-IT
               DISPLAY "FAIL: detail field is data"
           END-IF
           IF RM-DETAIL-REASON(1:1) = X"00" OR SPACE
               PERFORM FAIL-IT
               DISPLAY "FAIL: detail reason is not empty"
           END-IF
*> A NaN is invalid input.
           MOVE NAN-VALUE TO DV(2)
           CALL STATIC "rm_stats_median" USING
               BY REFERENCE DATA-TBL BY VALUE LEN3
               BY REFERENCE RES RM-ERROR-DETAIL RETURNING RC
           COMPUTE KIND = FUNCTION MOD(RC, 256)
           IF KIND NOT = RM-STATS-INVALID-INPUT
               PERFORM FAIL-IT
               DISPLAY "FAIL: NaN median is rejected"
           END-IF
           MOVE 2.0 TO DV(2)
*> Two slices of different length.
           CALL STATIC "rm_stats_pearson" USING
               BY REFERENCE SHORT-TBL BY VALUE LEN2
               BY REFERENCE DATA-TBL BY VALUE LEN3
               BY REFERENCE RES RM-ERROR-DETAIL RETURNING RC
           IF RC = RM-STATS-OK
               PERFORM FAIL-IT
               DISPLAY "FAIL: different lengths are rejected"
           END-IF
*> A proportion above one.
           MOVE 2.0 TO P-VALUE
           CALL STATIC "rm_stats_quantile" USING
               BY REFERENCE DATA-TBL BY VALUE LEN3 P-VALUE KIND-CODE
               BY REFERENCE RES RM-ERROR-DETAIL RETURNING RC
           COMPUTE KIND = FUNCTION MOD(RC, 256)
           IF KIND NOT = RM-STATS-INVALID-INPUT
               PERFORM FAIL-IT
               DISPLAY "FAIL: p above one is rejected"
           END-IF
*> A null data pointer.
           CALL STATIC "rm_stats_mean" USING
               BY VALUE NULL-PTR LEN3
               BY REFERENCE RES RM-ERROR-DETAIL RETURNING RC
           COMPUTE KIND = FUNCTION MOD(RC, 256)
           IF KIND NOT = RM-STATS-NULL-POINTER
               PERFORM FAIL-IT
               DISPLAY "FAIL: null pointer is reported"
           END-IF
*> The status helpers.
           CALL STATIC "rm_stats_error_kind" USING BY VALUE RC
               RETURNING KIND
           IF KIND NOT = RM-STATS-NULL-POINTER
               PERFORM FAIL-IT
               DISPLAY "FAIL: rm_stats_error_kind"
           END-IF
           CALL STATIC "rm_stats_error_kind_name" USING BY VALUE RC
               RETURNING TEXT-PTR
           SET ADDRESS OF C-TEXT TO TEXT-PTR
           IF C-TEXT(1:12) NOT = "null_pointer" OR C-TEXT(13:1) NOT = X"00"
               PERFORM FAIL-IT
               DISPLAY "FAIL: rm_stats_error_kind_name"
           END-IF
           CALL STATIC "rm_stats_version" RETURNING TEXT-PTR
           SET ADDRESS OF C-TEXT TO TEXT-PTR
           IF C-TEXT(1:1) = X"00"
               PERFORM FAIL-IT
               DISPLAY "FAIL: version text"
           END-IF
           GOBACK.
       FAIL-IT.
           ADD 1 TO FAILURES.
