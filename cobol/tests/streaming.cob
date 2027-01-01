*> Replays tests/data/streaming.tsv through the running-statistics states of the C library and
*> checks rejected input. Argument 1: the data folder (default tests/data).
       IDENTIFICATION DIVISION.
       PROGRAM-ID. STREAMING.
       ENVIRONMENT DIVISION.
       INPUT-OUTPUT SECTION.
       FILE-CONTROL.
           SELECT TSV ASSIGN TO DYNAMIC WS-PATH
               ORGANIZATION IS LINE SEQUENTIAL FILE STATUS IS WS-FS.
       DATA DIVISION.
       FILE SECTION.
       FD TSV.
       01 TSV-LINE                     PIC X(60000).
       WORKING-STORAGE SECTION.
       COPY RMSTATS-CODES.
       COPY RMSTATS-DETAIL.
       COPY RMSTATS-STREAMING.
       01 RM-MOMENTS-B.
          05 RM-MOMENTS-B-WORD         BINARY-DOUBLE UNSIGNED OCCURS 8.
       01 RM-MOMENTS-C.
          05 RM-MOMENTS-C-WORD         BINARY-DOUBLE UNSIGNED OCCURS 8.
       01 RM-COVARIANCE-B.
          05 COV-B-WORD BINARY-DOUBLE UNSIGNED OCCURS 8.
       01 RM-COVARIANCE-C.
          05 COV-C-WORD BINARY-DOUBLE UNSIGNED OCCURS 8.
       01 RM-EXPONENTIAL-B.
          05 EXP-B-WORD BINARY-DOUBLE UNSIGNED OCCURS 8.
       01 RM-WEIGHTED-B.
          05 WEIGHTED-B-WORD BINARY-DOUBLE UNSIGNED OCCURS 8.
       01 RM-WEIGHTED-C.
          05 WEIGHTED-C-WORD BINARY-DOUBLE UNSIGNED OCCURS 8.
       01 M3-WANT COMP-2.
       01 M4-WANT COMP-2.
       01 BIAS BINARY-LONG.
       01 SKETCH-B.
          05 SKETCH-B-WORD BINARY-DOUBLE UNSIGNED OCCURS 16.
       01 SKETCH-C.
          05 SKETCH-C-WORD BINARY-DOUBLE UNSIGNED OCCURS 16.
       01 POS-TBL.
          05 POS-N BINARY-DOUBLE UNSIGNED OCCURS 2048.
       01 NEG-TBL.
          05 NEG-N BINARY-DOUBLE UNSIGNED OCCURS 2048.
       01 POS-B-TBL.
          05 POS-B-N BINARY-DOUBLE UNSIGNED OCCURS 2048.
       01 NEG-B-TBL.
          05 NEG-B-N BINARY-DOUBLE UNSIGNED OCCURS 2048.
       01 POS-C-TBL.
          05 POS-C-N BINARY-DOUBLE UNSIGNED OCCURS 2048.
       01 NEG-C-TBL.
          05 NEG-C-N BINARY-DOUBLE UNSIGNED OCCURS 2048.
       01 SORTED-TBL.
          05 SORTED-ROW OCCURS 1 TO 4000 DEPENDING ON A-LEN.
             10 SORTED-V COMP-2.
       01 BIN-COUNT BINARY-DOUBLE UNSIGNED VALUE 2048.
       01 SKIPPED BINARY-DOUBLE UNSIGNED.
       01 ONE-LEN BINARY-DOUBLE UNSIGNED VALUE 1.
       01 RELATIVE-ERROR COMP-2 VALUE 0.01.
       01 MIN-ABS COMP-2 VALUE 1.0E-3.
       01 Q COMP-2.
       01 ONE-PASS-QUANTILE COMP-2.
       01 ONE-PASS-BOUND BINARY-LONG.
       01 Q-INDEX BINARY-LONG.
       01 RANK-INDEX BINARY-LONG.
       01 MY-WANT COMP-2.
       01 MX-WANT COMP-2.
       01 MY2-WANT COMP-2.
       01 WS-PATH                      PIC X(512).
       01 WS-DIR                       PIC X(480) VALUE "tests/data".
       01 WS-FS                        PIC XX.
       01 WS-EOF                       PIC 9 VALUE 0.
       01 FLD.
          05 F                         PIC X(60000) OCCURS 10.
       01 LIST-IN                      PIC X(60000).
       01 TOK                          PIC X(65).
       01 LV-TBL.
          05 LV                        COMP-2 OCCURS 4000.
       01 LN                           BINARY-LONG.
       01 A-TBL.
          05 A-V                       COMP-2 OCCURS 4000.
       01 A-LEN                        BINARY-DOUBLE UNSIGNED.
       01 B-TBL.
          05 B-V                       COMP-2 OCCURS 4000.
       01 B-LEN                        BINARY-DOUBLE UNSIGNED.
       01 HALF                         BINARY-DOUBLE UNSIGNED.
       01 REST                         BINARY-DOUBLE UNSIGNED.
       01 RES                          COMP-2.
       01 WANT                         COMP-2.
       01 N-WANT                       COMP-2.
       01 M2-WANT                      COMP-2.
       01 TOL                          COMP-2.
       01 FLOOR-V                      COMP-2.
       01 GOT                          COMP-2.
       01 DIFF                         COMP-2.
       01 TOL-LIM                        COMP-2.
       01 COUNT-OUT                    BINARY-DOUBLE UNSIGNED.
       01 COUNT-NUM                    COMP-2.
       01 WHAT                         PIC X(40).
       01 ALPHA                        COMP-2.
       01 PARSE-IN                     PIC X(65).
       01 PARSE-OUT                    COMP-2.
       01 PARSE-RC                     BINARY-LONG.
       01 PARSE-FMT                    PIC X(4) VALUE "%lf" & X"00".
       01 PTR                          BINARY-LONG.
       01 I                            BINARY-LONG.
       01 PASS                         BINARY-LONG.
       01 NAN-BITS                     BINARY-DOUBLE UNSIGNED
                                        VALUE 9221120237041090560.
       01 NAN-VALUE REDEFINES NAN-BITS COMP-2.
       01 RC                           BINARY-LONG.
       01 KIND                         BINARY-LONG.
       01 FAILURES                     BINARY-LONG VALUE 0.
       01 REPLAYED                     BINARY-LONG VALUE 0.
       01 SHOW-COUNT                   PIC Z(8)9.
       01 SHOW-FAIL                    PIC Z(8)9.

       PROCEDURE DIVISION.
       MAIN-PARA.
           ACCEPT WS-PATH FROM ARGUMENT-VALUE
           IF WS-PATH NOT = SPACES
               MOVE WS-PATH TO WS-DIR
           END-IF
           MOVE SPACES TO WS-PATH
           STRING FUNCTION TRIM(WS-DIR) "/streaming.tsv" DELIMITED BY SIZE
               INTO WS-PATH
           PERFORM REPLAY-FILE
           PERFORM REJECTED-INPUT
           MOVE REPLAYED TO SHOW-COUNT
           MOVE FAILURES TO SHOW-FAIL
           DISPLAY "streaming: replayed " FUNCTION TRIM(SHOW-COUNT)
               " rows, " FUNCTION TRIM(SHOW-FAIL) " failures"
           IF REPLAYED < 60
               DISPLAY "FAIL: too few reference rows were replayed"
               ADD 1 TO FAILURES
           END-IF
           IF FAILURES > 0
               MOVE 1 TO RETURN-CODE
           END-IF
           STOP RUN.

       PARSE-NUM.
           MOVE LOW-VALUES TO PARSE-IN(65:1)
           INSPECT PARSE-IN REPLACING FIRST SPACE BY X"00"
           CALL "sscanf" USING BY REFERENCE PARSE-IN PARSE-FMT
               BY REFERENCE PARSE-OUT RETURNING PARSE-RC.

       FIELD-NUM.
           MOVE F(I)(1:64) TO PARSE-IN
           PERFORM PARSE-NUM.

       PARSE-LIST.
           MOVE 0 TO LN
           MOVE 1 TO PTR
           PERFORM UNTIL PTR > 60000 OR LIST-IN(PTR:) = SPACES
               MOVE SPACES TO TOK
               UNSTRING LIST-IN DELIMITED BY "," INTO TOK WITH POINTER PTR
               MOVE TOK TO PARSE-IN
               PERFORM PARSE-NUM
               ADD 1 TO LN
               MOVE PARSE-OUT TO LV(LN)
           END-PERFORM.

       LIST-A.
           MOVE F(3) TO LIST-IN
           PERFORM PARSE-LIST
           MOVE LN TO A-LEN
           PERFORM VARYING I FROM 1 BY 1 UNTIL I > LN
               MOVE LV(I) TO A-V(I)
           END-PERFORM.

       LIST-B.
           MOVE F(4) TO LIST-IN
           PERFORM PARSE-LIST
           MOVE LN TO B-LEN
           PERFORM VARYING I FROM 1 BY 1 UNTIL I > LN
               MOVE LV(I) TO B-V(I)
           END-PERFORM.

*> Relative closeness: |GOT - WANT| <= TOL * max(|WANT|, FLOOR-V).
       CHECK-CLOSE.
           COMPUTE DIFF = FUNCTION ABS(GOT - WANT)
           COMPUTE TOL-LIM = TOL * FUNCTION MAX(FUNCTION ABS(WANT) FLOOR-V)
           IF DIFF > TOL-LIM
               ADD 1 TO FAILURES
               DISPLAY "FAIL: " FUNCTION TRIM(WHAT)
           END-IF.

       REPLAY-FILE.
           OPEN INPUT TSV
           IF WS-FS NOT = "00"
               DISPLAY "cannot open " FUNCTION TRIM(WS-PATH)
               MOVE 2 TO RETURN-CODE
               STOP RUN
           END-IF
           MOVE 0 TO WS-EOF
           PERFORM UNTIL WS-EOF = 1
               READ TSV AT END MOVE 1 TO WS-EOF END-READ
               IF WS-EOF = 0 AND TSV-LINE(1:1) NOT = "#"
                   MOVE SPACES TO FLD
                   UNSTRING TSV-LINE DELIMITED BY X"09"
                       INTO F(1) F(2) F(3) F(4) F(5) F(6) F(7) F(8)
                            F(9) F(10)
                   EVALUATE FUNCTION TRIM(F(1))
                   WHEN "moments" PERFORM ROW-MOMENTS
                   WHEN "weighted" PERFORM ROW-WEIGHTED
                   WHEN "cov" PERFORM ROW-COVARIANCE
                   WHEN "ewm" PERFORM ROW-EXPONENTIAL
                   END-EVALUATE
                   ADD 1 TO REPLAYED
               END-IF
           END-PERFORM
           CLOSE TSV.

       ROW-MOMENTS.
           PERFORM LIST-A
           MOVE 4 TO I PERFORM FIELD-NUM MOVE PARSE-OUT TO N-WANT
           MOVE 6 TO I PERFORM FIELD-NUM MOVE PARSE-OUT TO M2-WANT
           CALL STATIC "rm_stats_running_moments_init" USING
               BY REFERENCE RM-MOMENTS RM-ERROR-DETAIL RETURNING RC
           CALL STATIC "rm_stats_running_moments_init" USING
               BY REFERENCE RM-MOMENTS-B RM-ERROR-DETAIL RETURNING RC
           CALL STATIC "rm_stats_running_moments_init" USING
               BY REFERENCE RM-MOMENTS-C RM-ERROR-DETAIL RETURNING RC
*> One at a time into RM-MOMENTS; halves into RM-MOMENTS-B and RM-MOMENTS-C, then merge.
           PERFORM VARYING I FROM 1 BY 1 UNTIL I > A-LEN
               CALL STATIC "rm_stats_running_moments_push" USING
                   BY REFERENCE RM-MOMENTS BY VALUE A-V(I)
                   BY REFERENCE RM-ERROR-DETAIL RETURNING RC
           END-PERFORM
           COMPUTE HALF = A-LEN / 2
           COMPUTE REST = A-LEN - HALF
           CALL STATIC "rm_stats_running_moments_push_array" USING
               BY REFERENCE RM-MOMENTS-B BY REFERENCE A-TBL
               BY VALUE HALF BY REFERENCE RM-ERROR-DETAIL RETURNING RC
           PERFORM VARYING I FROM 1 BY 1 UNTIL I > REST
               COMPUTE PTR = HALF + I
               MOVE A-V(PTR) TO B-V(I)
           END-PERFORM
           CALL STATIC "rm_stats_running_moments_push_array" USING
               BY REFERENCE RM-MOMENTS-C BY REFERENCE B-TBL
               BY VALUE REST BY REFERENCE RM-ERROR-DETAIL RETURNING RC
           CALL STATIC "rm_stats_running_moments_merge" USING
               BY REFERENCE RM-MOMENTS-B BY REFERENCE RM-MOMENTS-C
               BY REFERENCE RM-ERROR-DETAIL RETURNING RC
           MOVE 1.0E-12 TO TOL
           PERFORM CHECK-MOMENTS-ONE
           MOVE 1.0E-13 TO TOL
           PERFORM CHECK-MOMENTS-MERGED
           PERFORM REPLAY-SKETCH.

       CHECK-MOMENTS-ONE.
           CALL STATIC "rm_stats_running_moments_count" USING
               BY REFERENCE RM-MOMENTS COUNT-OUT
               BY REFERENCE RM-ERROR-DETAIL RETURNING RC
           MOVE COUNT-OUT TO COUNT-NUM
           MOVE COUNT-NUM TO GOT
           MOVE N-WANT TO WANT
           MOVE 0 TO FLOOR-V
           MOVE "moments count" TO WHAT
           PERFORM CHECK-CLOSE
           MOVE 5 TO I PERFORM FIELD-NUM MOVE PARSE-OUT TO WANT
           CALL STATIC "rm_stats_running_moments_mean" USING
               BY REFERENCE RM-MOMENTS RES
               BY REFERENCE RM-ERROR-DETAIL RETURNING RC
           MOVE RES TO GOT
           MOVE "moments mean" TO WHAT
           PERFORM CHECK-CLOSE
           CALL STATIC "rm_stats_running_moments_variance_population"
               USING BY REFERENCE RM-MOMENTS RES
               BY REFERENCE RM-ERROR-DETAIL RETURNING RC
           MOVE RES TO GOT
           COMPUTE WANT = M2-WANT / N-WANT
           MOVE "moments variance_population" TO WHAT
           PERFORM CHECK-CLOSE
           IF N-WANT >= 2
               CALL STATIC "rm_stats_running_moments_variance" USING
                   BY REFERENCE RM-MOMENTS RES
                   BY REFERENCE RM-ERROR-DETAIL RETURNING RC
               MOVE RES TO GOT
               COMPUTE WANT = M2-WANT / (N-WANT - 1)
               MOVE "moments variance" TO WHAT
               PERFORM CHECK-CLOSE
           END-IF
           MOVE 9 TO I PERFORM FIELD-NUM MOVE PARSE-OUT TO WANT
           CALL STATIC "rm_stats_running_moments_min" USING
               BY REFERENCE RM-MOMENTS RES
               BY REFERENCE RM-ERROR-DETAIL RETURNING RC
           MOVE RES TO GOT
           MOVE 0 TO TOL
           MOVE "moments min" TO WHAT
           PERFORM CHECK-CLOSE
           MOVE 10 TO I PERFORM FIELD-NUM MOVE PARSE-OUT TO WANT
           CALL STATIC "rm_stats_running_moments_max" USING
               BY REFERENCE RM-MOMENTS RES
               BY REFERENCE RM-ERROR-DETAIL RETURNING RC
           MOVE RES TO GOT
           MOVE "moments max" TO WHAT
           PERFORM CHECK-CLOSE
           MOVE 1.0E-12 TO TOL
           IF N-WANT >= 2
               CALL STATIC "rm_stats_running_moments_standard_deviation"
                   USING BY REFERENCE RM-MOMENTS RES RM-ERROR-DETAIL
                   RETURNING RC
               PERFORM CHECK-STATUS
               MOVE RES TO GOT
               COMPUTE WANT = FUNCTION SQRT(M2-WANT / (N-WANT - 1))
               MOVE "moments standard deviation" TO WHAT
               PERFORM CHECK-CLOSE
               CALL STATIC "rm_stats_running_moments_standard_error"
                   USING BY REFERENCE RM-MOMENTS RES RM-ERROR-DETAIL
                   RETURNING RC
               PERFORM CHECK-STATUS
               MOVE RES TO GOT
               COMPUTE WANT = WANT / FUNCTION SQRT(N-WANT)
               MOVE "moments standard error" TO WHAT
               PERFORM CHECK-CLOSE
           END-IF
           MOVE 7 TO I PERFORM FIELD-NUM MOVE PARSE-OUT TO M3-WANT
           MOVE 8 TO I PERFORM FIELD-NUM MOVE PARSE-OUT TO M4-WANT
           PERFORM VARYING BIAS FROM 0 BY 1 UNTIL BIAS > 1
               CALL STATIC "rm_stats_running_moments_skewness" USING
                   BY REFERENCE RM-MOMENTS BY VALUE BIAS
                   BY REFERENCE RES RM-ERROR-DETAIL RETURNING RC
               IF M2-WANT = 0 OR (BIAS = 1 AND N-WANT < 3)
                   IF RC = 0
                       ADD 1 TO FAILURES
                       DISPLAY "FAIL: undefined skewness accepted"
                   END-IF
               ELSE
                   PERFORM CHECK-STATUS
                   COMPUTE WANT = FUNCTION SQRT(N-WANT) * M3-WANT
                       / (M2-WANT * FUNCTION SQRT(M2-WANT))
                   IF BIAS = 1
                       COMPUTE WANT = WANT * FUNCTION SQRT(
                           N-WANT * (N-WANT - 1)) / (N-WANT - 2)
                   END-IF
                   MOVE RES TO GOT MOVE 1 TO FLOOR-V
                   MOVE "moments skewness" TO WHAT
                   PERFORM CHECK-CLOSE
               END-IF
               CALL STATIC "rm_stats_running_moments_kurtosis" USING
                   BY REFERENCE RM-MOMENTS BY VALUE BIAS
                   BY REFERENCE RES RM-ERROR-DETAIL RETURNING RC
               IF M2-WANT = 0 OR (BIAS = 1 AND N-WANT < 4)
                   IF RC = 0
                       ADD 1 TO FAILURES
                       DISPLAY "FAIL: undefined kurtosis accepted"
                   END-IF
               ELSE
                   PERFORM CHECK-STATUS
                   COMPUTE WANT = N-WANT * M4-WANT
                       / (M2-WANT * M2-WANT) - 3
                   IF BIAS = 1
                       COMPUTE WANT = (N-WANT - 1)
                           / ((N-WANT - 2) * (N-WANT - 3))
                           * ((N-WANT + 1) * WANT + 6)
                   END-IF
                   MOVE RES TO GOT MOVE 1 TO FLOOR-V
                   MOVE "moments kurtosis" TO WHAT
                   PERFORM CHECK-CLOSE
               END-IF
           END-PERFORM.

       CHECK-MOMENTS-MERGED.
           MOVE 5 TO I PERFORM FIELD-NUM MOVE PARSE-OUT TO WANT
           CALL STATIC "rm_stats_running_moments_mean" USING
               BY REFERENCE RM-MOMENTS-B RES
               BY REFERENCE RM-ERROR-DETAIL RETURNING RC
           MOVE RES TO GOT
           MOVE 0 TO FLOOR-V
           MOVE "merged mean" TO WHAT
           PERFORM CHECK-CLOSE
           CALL STATIC "rm_stats_running_moments_variance_population"
               USING BY REFERENCE RM-MOMENTS-B RES
               BY REFERENCE RM-ERROR-DETAIL RETURNING RC
           MOVE RES TO GOT
           COMPUTE WANT = M2-WANT / N-WANT
           MOVE "merged variance_population" TO WHAT
           PERFORM CHECK-CLOSE.

       ROW-WEIGHTED.
           PERFORM LIST-A
           PERFORM LIST-B
           CALL STATIC "rm_stats_running_weighted_init" USING
               BY REFERENCE RM-WEIGHTED RM-ERROR-DETAIL RETURNING RC
           CALL STATIC "rm_stats_running_weighted_push_array" USING
               BY REFERENCE RM-WEIGHTED BY REFERENCE A-TBL
               BY VALUE A-LEN BY REFERENCE B-TBL
               BY VALUE B-LEN BY REFERENCE RM-ERROR-DETAIL RETURNING RC
           PERFORM CHECK-STATUS
*> Given weighted oracle rows, scalar pushes and merged chunks match the array replay.
           CALL STATIC "rm_stats_running_weighted_init" USING
               BY REFERENCE RM-WEIGHTED-B RM-ERROR-DETAIL RETURNING RC
           PERFORM CHECK-STATUS
           CALL STATIC "rm_stats_running_weighted_init" USING
               BY REFERENCE RM-WEIGHTED-C RM-ERROR-DETAIL RETURNING RC
           PERFORM CHECK-STATUS
           COMPUTE HALF = A-LEN / 2
           PERFORM VARYING I FROM 1 BY 1 UNTIL I > A-LEN
               IF I <= HALF
                   CALL STATIC "rm_stats_running_weighted_push" USING
                       BY REFERENCE RM-WEIGHTED-B
                       BY VALUE A-V(I) B-V(I)
                       BY REFERENCE RM-ERROR-DETAIL RETURNING RC
               ELSE
                   CALL STATIC "rm_stats_running_weighted_push" USING
                       BY REFERENCE RM-WEIGHTED-C
                       BY VALUE A-V(I) B-V(I)
                       BY REFERENCE RM-ERROR-DETAIL RETURNING RC
               END-IF
               PERFORM CHECK-STATUS
           END-PERFORM
           CALL STATIC "rm_stats_running_weighted_merge" USING
               BY REFERENCE RM-WEIGHTED-B RM-WEIGHTED-C
               RM-ERROR-DETAIL RETURNING RC
           PERFORM CHECK-STATUS
           CALL STATIC "rm_stats_running_weighted_count" USING
               BY REFERENCE RM-WEIGHTED-B COUNT-OUT RM-ERROR-DETAIL
               RETURNING RC
           PERFORM CHECK-STATUS
           IF COUNT-OUT NOT = A-LEN
               ADD 1 TO FAILURES DISPLAY "FAIL: weighted count"
           END-IF
           MOVE 0 TO FLOOR-V
           MOVE 1.0E-13 TO TOL
           MOVE 5 TO I PERFORM FIELD-NUM MOVE PARSE-OUT TO N-WANT
           CALL STATIC "rm_stats_running_weighted_sum_of_weights" USING
               BY REFERENCE RM-WEIGHTED RES
               BY REFERENCE RM-ERROR-DETAIL RETURNING RC
           MOVE RES TO GOT
           MOVE N-WANT TO WANT
           MOVE "weighted sum" TO WHAT
           PERFORM CHECK-CLOSE
           MOVE 6 TO I PERFORM FIELD-NUM MOVE PARSE-OUT TO WANT
           CALL STATIC "rm_stats_running_weighted_mean" USING
               BY REFERENCE RM-WEIGHTED RES
               BY REFERENCE RM-ERROR-DETAIL RETURNING RC
           MOVE RES TO GOT
           MOVE "weighted mean" TO WHAT
           PERFORM CHECK-CLOSE
           MOVE 7 TO I PERFORM FIELD-NUM
           COMPUTE WANT = PARSE-OUT / N-WANT
           CALL STATIC "rm_stats_running_weighted_variance" USING
               BY REFERENCE RM-WEIGHTED RES
               BY REFERENCE RM-ERROR-DETAIL RETURNING RC
           MOVE RES TO GOT
           MOVE 1.0E-12 TO TOL
           MOVE "weighted variance" TO WHAT
           PERFORM CHECK-CLOSE
           CALL STATIC "rm_stats_running_weighted_variance" USING
               BY REFERENCE RM-WEIGHTED-B RES RM-ERROR-DETAIL
               RETURNING RC
           PERFORM CHECK-STATUS
           MOVE RES TO GOT MOVE "merged weighted variance" TO WHAT
           PERFORM CHECK-CLOSE
           MOVE 6 TO I PERFORM FIELD-NUM MOVE PARSE-OUT TO WANT
           CALL STATIC "rm_stats_running_weighted_mean" USING
               BY REFERENCE RM-WEIGHTED-B RES RM-ERROR-DETAIL
               RETURNING RC
           PERFORM CHECK-STATUS
           MOVE RES TO GOT MOVE "merged weighted mean" TO WHAT
           PERFORM CHECK-CLOSE
           MOVE 5 TO I PERFORM FIELD-NUM MOVE PARSE-OUT TO WANT
           CALL STATIC "rm_stats_running_weighted_sum_of_weights" USING
               BY REFERENCE RM-WEIGHTED-B RES RM-ERROR-DETAIL
               RETURNING RC
           PERFORM CHECK-STATUS
           MOVE RES TO GOT MOVE "merged weighted sum" TO WHAT
           PERFORM CHECK-CLOSE.

       ROW-COVARIANCE.
           PERFORM LIST-A
           PERFORM LIST-B
           CALL STATIC "rm_stats_running_covariance_init" USING
               BY REFERENCE RM-COVARIANCE RM-ERROR-DETAIL RETURNING RC
           CALL STATIC "rm_stats_running_covariance_push_array" USING
               BY REFERENCE RM-COVARIANCE BY REFERENCE A-TBL
               BY VALUE A-LEN BY REFERENCE B-TBL
               BY VALUE B-LEN BY REFERENCE RM-ERROR-DETAIL RETURNING RC
           MOVE 1 TO FLOOR-V
           MOVE 1.0E-12 TO TOL
           MOVE 7 TO I PERFORM FIELD-NUM MOVE PARSE-OUT TO M2-WANT
           MOVE 9 TO I PERFORM FIELD-NUM MOVE PARSE-OUT TO N-WANT
           COMPUTE WANT = N-WANT / M2-WANT
           CALL STATIC "rm_stats_running_covariance_slope" USING
               BY REFERENCE RM-COVARIANCE RES
               BY REFERENCE RM-ERROR-DETAIL RETURNING RC
           MOVE RES TO GOT
           MOVE "covariance slope" TO WHAT
           PERFORM CHECK-CLOSE
           COMPUTE WANT = N-WANT / (A-LEN - 1)
           CALL STATIC "rm_stats_running_covariance_covariance" USING
               BY REFERENCE RM-COVARIANCE RES
               BY REFERENCE RM-ERROR-DETAIL RETURNING RC
           MOVE RES TO GOT
           MOVE "covariance" TO WHAT
           PERFORM CHECK-CLOSE
*> Given oracle pairs, split scalar and array pushes then merge; compare with the oracle.
           CALL STATIC "rm_stats_running_covariance_init" USING
               BY REFERENCE RM-COVARIANCE-B RM-ERROR-DETAIL RETURNING RC
           CALL STATIC "rm_stats_running_covariance_init" USING
               BY REFERENCE RM-COVARIANCE-C RM-ERROR-DETAIL RETURNING RC
           COMPUTE HALF = FUNCTION INTEGER(A-LEN / 2)
           COMPUTE REST = A-LEN - HALF
           PERFORM VARYING I FROM 1 BY 1 UNTIL I > HALF
               CALL STATIC "rm_stats_running_covariance_push" USING
                   BY REFERENCE RM-COVARIANCE-B BY VALUE A-V(I) B-V(I)
                   BY REFERENCE RM-ERROR-DETAIL RETURNING RC
               PERFORM CHECK-STATUS
           END-PERFORM
           COMPUTE PTR = HALF + 1
           CALL STATIC "rm_stats_running_covariance_push_array" USING
               BY REFERENCE RM-COVARIANCE-C A-V(PTR) BY VALUE REST
               BY REFERENCE B-V(PTR) BY VALUE REST
               BY REFERENCE RM-ERROR-DETAIL RETURNING RC
           PERFORM CHECK-STATUS
           CALL STATIC "rm_stats_running_covariance_merge" USING
               BY REFERENCE RM-COVARIANCE-B RM-COVARIANCE-C
               RM-ERROR-DETAIL RETURNING RC
           PERFORM CHECK-STATUS
           CALL STATIC "rm_stats_running_covariance_count" USING
               BY REFERENCE RM-COVARIANCE-B COUNT-OUT RM-ERROR-DETAIL
               RETURNING RC
           PERFORM CHECK-STATUS
           IF COUNT-OUT NOT = A-LEN ADD 1 TO FAILURES END-IF
           MOVE 8 TO I PERFORM FIELD-NUM MOVE PARSE-OUT TO MY2-WANT
           COMPUTE WANT = N-WANT / FUNCTION SQRT(M2-WANT * MY2-WANT)
           CALL STATIC "rm_stats_running_covariance_correlation" USING
               BY REFERENCE RM-COVARIANCE-B RES RM-ERROR-DETAIL
               RETURNING RC
           MOVE RES TO GOT MOVE "correlation" TO WHAT
           PERFORM CHECK-CLOSE
           MOVE 5 TO I PERFORM FIELD-NUM MOVE PARSE-OUT TO MX-WANT
           MOVE 6 TO I PERFORM FIELD-NUM MOVE PARSE-OUT TO MY-WANT
           COMPUTE WANT = MY-WANT - N-WANT / M2-WANT * MX-WANT
           CALL STATIC "rm_stats_running_covariance_intercept" USING
               BY REFERENCE RM-COVARIANCE-B RES RM-ERROR-DETAIL
               RETURNING RC
           MOVE RES TO GOT MOVE "intercept" TO WHAT
           PERFORM CHECK-CLOSE.

       ROW-EXPONENTIAL.
           MOVE 3 TO I PERFORM FIELD-NUM MOVE PARSE-OUT TO ALPHA
           MOVE F(4) TO F(3)
           PERFORM LIST-A
           CALL STATIC "rm_stats_exponential_moments_init" USING
               BY REFERENCE RM-EXPONENTIAL BY VALUE ALPHA
               BY REFERENCE RM-ERROR-DETAIL RETURNING RC
           CALL STATIC "rm_stats_exponential_moments_push_array" USING
               BY REFERENCE RM-EXPONENTIAL BY REFERENCE A-TBL
               BY VALUE A-LEN BY REFERENCE RM-ERROR-DETAIL RETURNING RC
           MOVE 5 TO I PERFORM FIELD-NUM MOVE PARSE-OUT TO WANT
           CALL STATIC "rm_stats_exponential_moments_mean" USING
               BY REFERENCE RM-EXPONENTIAL RES
               BY REFERENCE RM-ERROR-DETAIL RETURNING RC
           MOVE RES TO GOT
           MOVE 1 TO FLOOR-V
           MOVE 1.0E-13 TO TOL
           MOVE "exponential mean" TO WHAT
           PERFORM CHECK-CLOSE
*> Given oracle values, scalar pushes must give the same mean and variance as the ordered array.
           CALL STATIC "rm_stats_exponential_moments_init" USING
               BY REFERENCE RM-EXPONENTIAL-B BY VALUE ALPHA
               BY REFERENCE RM-ERROR-DETAIL RETURNING RC
           PERFORM CHECK-STATUS
           PERFORM VARYING I FROM 1 BY 1 UNTIL I > A-LEN
               CALL STATIC "rm_stats_exponential_moments_push" USING
                   BY REFERENCE RM-EXPONENTIAL-B BY VALUE A-V(I)
                   BY REFERENCE RM-ERROR-DETAIL RETURNING RC
               PERFORM CHECK-STATUS
           END-PERFORM
           CALL STATIC "rm_stats_exponential_moments_mean" USING
               BY REFERENCE RM-EXPONENTIAL-B RES RM-ERROR-DETAIL
               RETURNING RC
           MOVE RES TO GOT PERFORM CHECK-CLOSE
           CALL STATIC "rm_stats_exponential_moments_count" USING
               BY REFERENCE RM-EXPONENTIAL-B COUNT-OUT RM-ERROR-DETAIL
               RETURNING RC
           PERFORM CHECK-STATUS
           IF COUNT-OUT NOT = A-LEN ADD 1 TO FAILURES END-IF
           MOVE 6 TO I PERFORM FIELD-NUM MOVE PARSE-OUT TO WANT
           CALL STATIC "rm_stats_exponential_moments_variance" USING
               BY REFERENCE RM-EXPONENTIAL-B RES RM-ERROR-DETAIL
               RETURNING RC
           MOVE RES TO GOT MOVE "exponential variance" TO WHAT
           PERFORM CHECK-CLOSE
           COMPUTE WANT = FUNCTION SQRT(WANT)
           CALL STATIC "rm_stats_exponential_moments_standard_deviation"
               USING BY REFERENCE RM-EXPONENTIAL-B RES RM-ERROR-DETAIL
               RETURNING RC
           MOVE RES TO GOT MOVE "exponential standard deviation" TO WHAT
           PERFORM CHECK-CLOSE.

       CHECK-STATUS.
           IF RC NOT = 0
               ADD 1 TO FAILURES
               DISPLAY "FAIL: streaming status " RC
           END-IF.

       REJECTED-INPUT.
           CALL STATIC "rm_stats_running_moments_init" USING
               BY REFERENCE RM-MOMENTS RM-ERROR-DETAIL RETURNING RC
*> A NaN value is invalid input and the state stays usable.
           CALL STATIC "rm_stats_running_moments_push" USING
               BY REFERENCE RM-MOMENTS BY VALUE NAN-VALUE
               BY REFERENCE RM-ERROR-DETAIL RETURNING RC
           COMPUTE KIND = FUNCTION MOD(RC, 256)
           IF KIND NOT = RM-STATS-INVALID-INPUT
               ADD 1 TO FAILURES
               DISPLAY "FAIL: NaN push is rejected"
           END-IF
*> The mean of an empty state is an error.
           CALL STATIC "rm_stats_running_moments_mean" USING
               BY REFERENCE RM-MOMENTS RES
               BY REFERENCE RM-ERROR-DETAIL RETURNING RC
           IF RC = RM-STATS-OK
               ADD 1 TO FAILURES
               DISPLAY "FAIL: empty mean is an error"
           END-IF
*> A smoothing factor of zero is invalid input.
           MOVE 0 TO ALPHA
           CALL STATIC "rm_stats_exponential_moments_init" USING
               BY REFERENCE RM-EXPONENTIAL BY VALUE ALPHA
               BY REFERENCE RM-ERROR-DETAIL RETURNING RC
           COMPUTE KIND = FUNCTION MOD(RC, 256)
           IF KIND NOT = RM-STATS-INVALID-INPUT
               ADD 1 TO FAILURES
               DISPLAY "FAIL: alpha zero is rejected"
           END-IF
           ADD 1 TO REPLAYED.

*> Given oracle samples, one-pass and merged sketches meet the sorted-sample bound.
       REPLAY-SKETCH.
           CALL STATIC "rm_stats_running_sketch_init" USING
               BY REFERENCE RM-SKETCH BY VALUE RELATIVE-ERROR MIN-ABS
               BY REFERENCE POS-TBL BY VALUE BIN-COUNT
               BY REFERENCE NEG-TBL BY VALUE BIN-COUNT
               BY REFERENCE RM-ERROR-DETAIL RETURNING RC
           PERFORM CHECK-STATUS
           CALL STATIC "rm_stats_running_sketch_init" USING
               BY REFERENCE SKETCH-B BY VALUE RELATIVE-ERROR MIN-ABS
               BY REFERENCE POS-B-TBL BY VALUE BIN-COUNT
               BY REFERENCE NEG-B-TBL BY VALUE BIN-COUNT
               BY REFERENCE RM-ERROR-DETAIL RETURNING RC
           PERFORM CHECK-STATUS
           CALL STATIC "rm_stats_running_sketch_init" USING
               BY REFERENCE SKETCH-C BY VALUE RELATIVE-ERROR MIN-ABS
               BY REFERENCE POS-C-TBL BY VALUE BIN-COUNT
               BY REFERENCE NEG-C-TBL BY VALUE BIN-COUNT
               BY REFERENCE RM-ERROR-DETAIL RETURNING RC
           PERFORM CHECK-STATUS
*> Empty quantiles report an error and do not write the output record.
           MOVE 17 TO RM-SKETCH-VALUE RM-SKETCH-BOUND-HOLDS
           MOVE 0.5 TO Q
           CALL STATIC "rm_stats_running_sketch_quantile" USING
               BY REFERENCE RM-SKETCH BY VALUE Q
               BY REFERENCE RM-SKETCH-QUANTILE RM-ERROR-DETAIL
               RETURNING RC
           IF RC = 0 OR RM-SKETCH-VALUE NOT = 17
               OR RM-SKETCH-BOUND-HOLDS NOT = 17
               ADD 1 TO FAILURES DISPLAY "FAIL: empty sketch quantile"
           END-IF
           CALL STATIC "rm_stats_running_sketch_push_array" USING
               BY REFERENCE RM-SKETCH A-TBL BY VALUE A-LEN
               BY REFERENCE RM-ERROR-DETAIL RETURNING RC
           PERFORM CHECK-STATUS
           COMPUTE HALF = A-LEN / 2
           COMPUTE REST = A-LEN - HALF
           CALL STATIC "rm_stats_running_sketch_push_array" USING
               BY REFERENCE SKETCH-B A-TBL BY VALUE HALF
               BY REFERENCE RM-ERROR-DETAIL RETURNING RC
           PERFORM CHECK-STATUS
           PERFORM VARYING I FROM 1 BY 1 UNTIL I > REST
               COMPUTE PTR = HALF + I
               MOVE A-V(PTR) TO B-V(I)
           END-PERFORM
           CALL STATIC "rm_stats_running_sketch_push_array_skipping"
               USING BY REFERENCE SKETCH-C B-TBL BY VALUE REST
               BY REFERENCE SKIPPED RM-ERROR-DETAIL RETURNING RC
           PERFORM CHECK-STATUS
           IF SKIPPED NOT = 0
               ADD 1 TO FAILURES DISPLAY "FAIL: finite values skipped"
           END-IF
           CALL STATIC "rm_stats_running_sketch_push_array_skipping"
               USING BY REFERENCE SKETCH-C NAN-VALUE BY VALUE ONE-LEN
               BY REFERENCE SKIPPED RM-ERROR-DETAIL RETURNING RC
           PERFORM CHECK-STATUS
           IF SKIPPED NOT = 1
               ADD 1 TO FAILURES DISPLAY "FAIL: NaN not skipped"
           END-IF
           CALL STATIC "rm_stats_running_sketch_merge" USING
               BY REFERENCE SKETCH-B SKETCH-C RM-ERROR-DETAIL
               RETURNING RC
           PERFORM CHECK-STATUS
*> A rejected array containing a finite value before NaN is atomic.
           MOVE A-V(1) TO B-V(1)
           MOVE NAN-VALUE TO B-V(2)
           MOVE 2 TO REST
           CALL STATIC "rm_stats_running_sketch_push_array" USING
               BY REFERENCE SKETCH-B B-TBL BY VALUE REST
               BY REFERENCE RM-ERROR-DETAIL RETURNING RC
           COMPUTE KIND = FUNCTION MOD(RC, 256)
           IF KIND NOT = RM-STATS-INVALID-INPUT
               ADD 1 TO FAILURES DISPLAY "FAIL: sketch NaN accepted"
           END-IF
           PERFORM VARYING I FROM 1 BY 1 UNTIL I > A-LEN
               MOVE A-V(I) TO SORTED-V(I)
           END-PERFORM
           SORT SORTED-ROW ON ASCENDING KEY SORTED-V
           PERFORM VARYING Q-INDEX FROM 0 BY 1 UNTIL Q-INDEX > 2
               COMPUTE Q = Q-INDEX / 2
               COMPUTE RANK-INDEX = FUNCTION MAX(1,
                   0 - FUNCTION INTEGER(0 - Q * A-LEN))
               MOVE SORTED-V(RANK-INDEX) TO WANT
               CALL STATIC "rm_stats_running_sketch_quantile" USING
                   BY REFERENCE RM-SKETCH BY VALUE Q
                   BY REFERENCE RM-SKETCH-QUANTILE RM-ERROR-DETAIL
                   RETURNING RC
               PERFORM CHECK-STATUS
               MOVE RM-SKETCH-VALUE TO ONE-PASS-QUANTILE GOT
               MOVE RM-SKETCH-BOUND-HOLDS TO ONE-PASS-BOUND
               IF FUNCTION ABS(WANT) >= MIN-ABS
                   IF RM-SKETCH-BOUND-HOLDS NOT = 1
                       ADD 1 TO FAILURES
                       DISPLAY "FAIL: sketch bound flag"
                   END-IF
                   MOVE RELATIVE-ERROR TO TOL
                   MOVE 0 TO FLOOR-V
                   MOVE "sketch sorted-sample quantile" TO WHAT
                   PERFORM CHECK-CLOSE
               ELSE
                   IF WANT = 0
                       IF RM-SKETCH-VALUE NOT = 0
                           OR RM-SKETCH-BOUND-HOLDS NOT = 1
                           ADD 1 TO FAILURES
                           DISPLAY "FAIL: sketch zero quantile"
                       END-IF
                   ELSE
                       IF RM-SKETCH-BOUND-HOLDS NOT = 0
                           OR FUNCTION ABS(RM-SKETCH-VALUE) NOT = MIN-ABS
                           OR RM-SKETCH-VALUE * WANT <= 0
                           ADD 1 TO FAILURES
                           DISPLAY "FAIL: sketch clamped quantile"
                       END-IF
                   END-IF
               END-IF
               CALL STATIC "rm_stats_running_sketch_quantile" USING
                   BY REFERENCE SKETCH-B BY VALUE Q
                   BY REFERENCE RM-SKETCH-QUANTILE RM-ERROR-DETAIL
                   RETURNING RC
               PERFORM CHECK-STATUS
               IF RM-SKETCH-VALUE NOT = ONE-PASS-QUANTILE
                   OR RM-SKETCH-BOUND-HOLDS NOT = ONE-PASS-BOUND
                   ADD 1 TO FAILURES
                   DISPLAY "FAIL: merged sketch differs"
               END-IF
           END-PERFORM
*> Invalid probabilities preserve the caller-owned output record.
           MOVE 2 TO Q
           MOVE 17 TO RM-SKETCH-VALUE RM-SKETCH-BOUND-HOLDS
           CALL STATIC "rm_stats_running_sketch_quantile" USING
               BY REFERENCE RM-SKETCH BY VALUE Q
               BY REFERENCE RM-SKETCH-QUANTILE RM-ERROR-DETAIL
               RETURNING RC
           IF RC = 0 OR RM-SKETCH-VALUE NOT = 17
               OR RM-SKETCH-BOUND-HOLDS NOT = 17
               ADD 1 TO FAILURES DISPLAY "FAIL: sketch invalid q"
           END-IF.
