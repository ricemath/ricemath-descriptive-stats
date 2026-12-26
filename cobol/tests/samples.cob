*> Replays tests/fixtures/ecdf_tests.tsv and censored.tsv for the two-sample tests and the functions for
*> data with limits, then checks one rejected input for each function. Argument 1: the fixture folder.
*> The tolerances are those of the Rust tests.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. SAMPLES.
       ENVIRONMENT DIVISION.
       INPUT-OUTPUT SECTION.
       FILE-CONTROL.
           SELECT TSV ASSIGN TO DYNAMIC WS-PATH
               ORGANIZATION IS LINE SEQUENTIAL FILE STATUS IS WS-FS.
       DATA DIVISION.
       FILE SECTION.
       FD TSV.
       01 TSV-LINE                     PIC X(4000).
       WORKING-STORAGE SECTION.
       COPY RMSTATS-CODES.
       COPY RMSTATS-DETAIL.
       COPY RMSTATS-RESULTS.
       01 WS-PATH                      PIC X(512).
       01 WS-DIR                       PIC X(480) VALUE "tests/fixtures".
       01 WS-FS                        PIC XX.
       01 WS-EOF                       PIC 9 VALUE 0.
       01 FLD.
          05 F                         PIC X(2000) OCCURS 7.
       01 NUM-TEXT                     PIC X(2000).
       01 NUM-A                        PIC X(65).
       01 NUM-B                        PIC X(65).
       01 NUM-OUT                      COMP-2.
       01 NUM-DEN                      COMP-2.
       01 PARSE-IN                     PIC X(65).
       01 PARSE-OUT                    COMP-2.
       01 PARSE-RC                     BINARY-LONG.
       01 PARSE-FMT                    PIC X(4) VALUE "%lf" & X"00".
       01 LIST-IN                      PIC X(2000).
       01 TOK                          PIC X(65).
       01 TOK-V                        PIC X(65).
       01 TOK-F                        PIC X(65).
       01 PTR                          BINARY-LONG.
       01 LN                           BINARY-LONG.
       01 LV-TBL.
          05 LV                        COMP-2 OCCURS 100.
       01 LF-TBL.
          05 LF                        BINARY-CHAR UNSIGNED OCCURS 100.
       01 X-TBL.
          05 X-V                       COMP-2 OCCURS 100.
       01 XD-TBL.
          05 XD-V                      BINARY-CHAR UNSIGNED OCCURS 100.
       01 Y-TBL.
          05 Y-V                       COMP-2 OCCURS 100.
       01 YD-TBL.
          05 YD-V                      BINARY-CHAR UNSIGNED OCCURS 100.
       01 X-LEN                        BINARY-DOUBLE UNSIGNED.
       01 Y-LEN                        BINARY-DOUBLE UNSIGNED.
       01 XY-LEN                       BINARY-DOUBLE UNSIGNED.
       01 OV-TBL.
          05 OV-V                      COMP-2 OCCURS 100.
       01 OC-TBL.
          05 OC-V                      COMP-2 OCCURS 100.
       01 OW-TBL.
          05 OW-V                      COMP-2 OCCURS 100.
       01 ORD-TBL.
          05 ORD-V                     BINARY-DOUBLE UNSIGNED OCCURS 100.
       01 SCR-TBL.
          05 SCR-V                     COMP-2 OCCURS 4000.
       01 SCR-LEN                      BINARY-DOUBLE UNSIGNED VALUE 4000.
       01 SIZES-TBL.
          05 SIZE-V                    BINARY-DOUBLE UNSIGNED OCCURS 4.
       01 SIZES-LEN                    BINARY-DOUBLE UNSIGNED.
       01 SIDE-X                       BINARY-LONG.
       01 SIDE-Y                       BINARY-LONG.
       01 WEIGHT                       BINARY-LONG.
       01 ALT                          BINARY-LONG VALUE 0.
       01 KS-METHOD                       BINARY-LONG.
       01 LEVEL                        COMP-2.
       01 CDF-IN                       COMP-2.
       01 VAR-IN                       COMP-2.
       01 K-IDX                        BINARY-LONG.
       01 NN                           BINARY-DOUBLE UNSIGNED.
       01 COPIES                       BINARY-DOUBLE UNSIGNED.
       01 D-IN                         COMP-2.
       01 C-IN                         COMP-2.
       01 SF                           COMP-2.
       01 SF2                          COMP-2.
       01 GOT                          COMP-2.
       01 WANT                         COMP-2.
       01 TOL                          COMP-2.
       01 DIFF                         COMP-2.
       01 WHAT                         PIC X(24).
       01 SEP                          BINARY-LONG.
       01 I                            BINARY-LONG.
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
           STRING FUNCTION TRIM(WS-DIR) "/ecdf_tests.tsv" DELIMITED BY SIZE
               INTO WS-PATH
           PERFORM REPLAY-FILE
           MOVE SPACES TO WS-PATH
           STRING FUNCTION TRIM(WS-DIR) "/censored.tsv" DELIMITED BY SIZE
               INTO WS-PATH
           PERFORM REPLAY-FILE
           PERFORM SMOKE
           PERFORM REJECTED-INPUT
           MOVE REPLAYED TO SHOW-COUNT
           MOVE FAILURES TO SHOW-FAIL
           DISPLAY "replayed " FUNCTION TRIM(SHOW-COUNT)
               " sample-test rows, " FUNCTION TRIM(SHOW-FAIL) " failures"
           IF REPLAYED < 50
               DISPLAY "FAIL: too few rows were replayed"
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

*> NUM-TEXT: a number or a fraction such as 5/6, into NUM-OUT.
       PARSE-FRACTION.
           MOVE SPACES TO NUM-A NUM-B
           UNSTRING NUM-TEXT DELIMITED BY "/" INTO NUM-A NUM-B
           MOVE NUM-A TO PARSE-IN
           PERFORM PARSE-NUM
           MOVE PARSE-OUT TO NUM-OUT
           IF NUM-B NOT = SPACES
               MOVE NUM-B TO PARSE-IN
               PERFORM PARSE-NUM
               COMPUTE NUM-OUT = NUM-OUT / PARSE-OUT
           END-IF.

*> LIST-IN, "value:flag,value:flag", into LV(1..LN) and LF(1..LN).
       PARSE-LIMITS.
           MOVE 0 TO LN
           MOVE 1 TO PTR
           PERFORM UNTIL PTR > 2000 OR LIST-IN(PTR:) = SPACES
               MOVE SPACES TO TOK TOK-V TOK-F
               UNSTRING LIST-IN DELIMITED BY "," INTO TOK WITH POINTER PTR
               UNSTRING TOK DELIMITED BY ":" INTO TOK-V TOK-F
               MOVE TOK-V TO PARSE-IN
               PERFORM PARSE-NUM
               ADD 1 TO LN
               MOVE PARSE-OUT TO LV(LN)
               MOVE TOK-F TO PARSE-IN
               PERFORM PARSE-NUM
               COMPUTE LF(LN) = PARSE-OUT
           END-PERFORM.

       LOAD-X.
           MOVE F(4) TO LIST-IN
           PERFORM PARSE-LIMITS
           MOVE LN TO X-LEN
           PERFORM VARYING I FROM 1 BY 1 UNTIL I > LN
               MOVE LV(I) TO X-V(I)
               MOVE LF(I) TO XD-V(I)
           END-PERFORM.

       LOAD-Y.
           MOVE F(5) TO LIST-IN
           PERFORM PARSE-LIMITS
           MOVE LN TO Y-LEN
           PERFORM VARYING I FROM 1 BY 1 UNTIL I > LN
               MOVE LV(I) TO Y-V(I)
               MOVE LF(I) TO YD-V(I)
           END-PERFORM
           COMPUTE XY-LEN = X-LEN + Y-LEN.

*> The side word of a censoring column: left is 1, right is 0.
       SIDE-OF-F3.
           MOVE 0 TO SIDE-X
           IF F(3)(1:4) = "left"
               MOVE 1 TO SIDE-X
           END-IF.

*> Compare GOT with WANT: the error may be TOL times (1 + |WANT|).
       CHECK-ROW.
           ADD 1 TO REPLAYED
           COMPUTE DIFF = FUNCTION ABS(GOT - WANT)
           IF DIFF > TOL * (1 + FUNCTION ABS(WANT))
               DISPLAY "FAIL: " FUNCTION TRIM(WHAT) " " GOT " " WANT
               ADD 1 TO FAILURES
           END-IF.

       CHECK-STATUS.
           IF RC NOT = 0
               DISPLAY "FAIL: " FUNCTION TRIM(F(1)) " status " RC
               ADD 1 TO FAILURES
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
                       INTO F(1) F(2) F(3) F(4) F(5) F(6) F(7)
                   PERFORM RUN-ROW
               END-IF
           END-PERFORM
           CLOSE TSV.

       RUN-ROW.
           EVALUATE FUNCTION TRIM(F(1))
           WHEN "ks_volume"
               MOVE F(2) TO PARSE-IN PERFORM PARSE-NUM
               COMPUTE NN = PARSE-OUT
               MOVE F(3) TO NUM-TEXT PERFORM PARSE-FRACTION
               MOVE NUM-OUT TO D-IN
               CALL STATIC "rm_stats_kolmogorov_exact_sf" USING
                   BY VALUE NN D-IN
                   BY REFERENCE SCR-TBL BY VALUE SCR-LEN
                   BY REFERENCE SF RM-ERROR-DETAIL RETURNING RC
               PERFORM CHECK-STATUS
               MOVE F(4) TO NUM-TEXT PERFORM PARSE-FRACTION
               COMPUTE GOT = 1 - SF
               MOVE NUM-OUT TO WANT
               MOVE 1.0E-12 TO TOL
               MOVE "ks_volume" TO WHAT
               PERFORM CHECK-ROW
           WHEN "ad_sf"
               MOVE F(2) TO PARSE-IN PERFORM PARSE-NUM
               COMPUTE COPIES = PARSE-OUT
               MOVE F(3) TO NUM-TEXT PERFORM PARSE-FRACTION
               MOVE NUM-OUT TO D-IN
               MOVE 0.5 TO C-IN
               CALL STATIC "rm_stats_anderson_darling_sf" USING
                   BY VALUE D-IN COPIES
                   BY REFERENCE SF RM-ERROR-DETAIL RETURNING RC
               PERFORM CHECK-STATUS
               CALL STATIC "rm_stats_anderson_darling_sf_at" USING
                   BY VALUE D-IN COPIES C-IN
                   BY REFERENCE SF2 RM-ERROR-DETAIL RETURNING RC
               PERFORM CHECK-STATUS
               MOVE F(4) TO NUM-TEXT PERFORM PARSE-FRACTION
               MOVE NUM-OUT TO WANT
               MOVE 1.0E-8 TO TOL
               MOVE "ad_sf" TO WHAT
               MOVE SF TO GOT PERFORM CHECK-ROW
               MOVE "ad_sf_at" TO WHAT
               MOVE SF2 TO GOT PERFORM CHECK-ROW
           WHEN "iv"
               PERFORM ROW-IV
           WHEN "km"
               PERFORM ROW-KM
           WHEN "lr"
               PERFORM ROW-LR
           WHEN "gk"
               PERFORM ROW-GK
           END-EVALUATE.

       ROW-IV.
           MOVE 0 TO SEP
           INSPECT F(3) TALLYING SEP FOR CHARACTERS BEFORE INITIAL "|"
           PERFORM SIDE-OF-F3
           MOVE SPACES TO NUM-TEXT
           MOVE F(3)(SEP + 2:) TO NUM-TEXT
           PERFORM PARSE-FRACTION
           MOVE NUM-OUT TO LEVEL
           MOVE F(4) TO PARSE-IN PERFORM PARSE-NUM
           MOVE PARSE-OUT TO CDF-IN
           MOVE F(5) TO PARSE-IN PERFORM PARSE-NUM
           MOVE PARSE-OUT TO VAR-IN
           CALL STATIC "rm_stats_kaplan_meier_interval" USING
               BY VALUE CDF-IN VAR-IN SIDE-X LEVEL
               BY REFERENCE RM-INTERVAL RM-ERROR-DETAIL RETURNING RC
           PERFORM CHECK-STATUS
           MOVE F(7) TO NUM-TEXT PERFORM PARSE-FRACTION
           MOVE NUM-OUT TO WANT
           MOVE 1.0E-12 TO TOL
           MOVE "interval" TO WHAT
           IF F(6)(1:3) = "low"
               MOVE RM-LOWER TO GOT
           ELSE
               MOVE RM-UPPER TO GOT
           END-IF
           PERFORM CHECK-ROW.

       ROW-KM.
           PERFORM SIDE-OF-F3
           PERFORM LOAD-X
           CALL STATIC "rm_stats_kaplan_meier" USING
               BY REFERENCE X-TBL BY VALUE X-LEN
               BY REFERENCE XD-TBL BY VALUE SIDE-X
               BY REFERENCE ORD-TBL BY VALUE X-LEN
               BY REFERENCE OV-TBL OC-TBL OW-TBL BY VALUE X-LEN
               BY REFERENCE RM-KM-FIT RM-ERROR-DETAIL RETURNING RC
           PERFORM CHECK-STATUS
           CALL STATIC "rm_stats_kaplan_meier_mean" USING
               BY REFERENCE X-TBL BY VALUE X-LEN
               BY REFERENCE XD-TBL BY VALUE SIDE-X
               BY REFERENCE ORD-TBL BY VALUE X-LEN
               BY REFERENCE RM-KM-MEAN-FIT RM-ERROR-DETAIL RETURNING RC
           PERFORM CHECK-STATUS
           MOVE F(7) TO NUM-TEXT PERFORM PARSE-FRACTION
           MOVE NUM-OUT TO WANT
           MOVE 1.0E-13 TO TOL
           MOVE 0 TO K-IDX
           IF F(6)(1:6) = "value["
               MOVE F(6)(7:) TO PARSE-IN PERFORM PARSE-NUM
               COMPUTE K-IDX = PARSE-OUT + 1
               IF K-IDX <= RM-KM-STEPS
                   MOVE OV-V(K-IDX) TO GOT
                   MOVE "km value" TO WHAT
                   PERFORM CHECK-ROW
               END-IF
           ELSE IF F(6)(1:4) = "cdf["
               MOVE F(6)(5:) TO PARSE-IN PERFORM PARSE-NUM
               COMPUTE K-IDX = PARSE-OUT + 1
               IF K-IDX <= RM-KM-STEPS
                   MOVE OC-V(K-IDX) TO GOT
                   MOVE "km cdf" TO WHAT
                   PERFORM CHECK-ROW
               END-IF
           ELSE IF F(6)(1:4) = "var["
               MOVE F(6)(5:) TO PARSE-IN PERFORM PARSE-NUM
               COMPUTE K-IDX = PARSE-OUT + 1
               IF K-IDX <= RM-KM-STEPS
                   MOVE OW-V(K-IDX) TO GOT
                   MOVE "km variance" TO WHAT
                   PERFORM CHECK-ROW
               END-IF
           ELSE IF FUNCTION TRIM(F(6)) = "below"
               MOVE RM-KM-BELOW-FIRST TO GOT
               MOVE "km below" TO WHAT
               PERFORM CHECK-ROW
           ELSE IF FUNCTION TRIM(F(6)) = "mean"
               MOVE RM-KMM-MEAN TO GOT
               MOVE "km mean" TO WHAT
               PERFORM CHECK-ROW
           ELSE IF FUNCTION TRIM(F(6)) = "mean_var"
               MOVE RM-KMM-VARIANCE TO GOT
               MOVE "km mean variance" TO WHAT
               PERFORM CHECK-ROW
           END-IF END-IF END-IF END-IF END-IF END-IF.

       ROW-LR.
           PERFORM SIDE-OF-F3
           PERFORM LOAD-X
           PERFORM LOAD-Y
           MOVE 0 TO WEIGHT
           MOVE 0 TO SEP
           INSPECT F(3) TALLYING SEP FOR ALL "gehan"
           IF SEP > 0
               MOVE 1 TO WEIGHT
           END-IF
           CALL STATIC "rm_stats_logrank_test" USING
               BY REFERENCE X-TBL BY VALUE X-LEN
               BY REFERENCE XD-TBL
               BY REFERENCE Y-TBL BY VALUE Y-LEN
               BY REFERENCE YD-TBL BY VALUE SIDE-X WEIGHT ALT
               BY REFERENCE ORD-TBL BY VALUE XY-LEN
               BY REFERENCE RM-LOGRANK RM-ERROR-DETAIL RETURNING RC
           PERFORM CHECK-STATUS
           MOVE F(7) TO NUM-TEXT PERFORM PARSE-FRACTION
           MOVE NUM-OUT TO WANT
           MOVE 1.0E-13 TO TOL
           EVALUATE FUNCTION TRIM(F(6))
           WHEN "score"
               MOVE RM-LR-SCORE TO GOT
               MOVE "lr score" TO WHAT PERFORM CHECK-ROW
           WHEN "variance"
               MOVE RM-LR-VARIANCE TO GOT
               MOVE "lr variance" TO WHAT PERFORM CHECK-ROW
           WHEN "statistic"
               MOVE RM-LR-STATISTIC TO GOT
               MOVE "lr statistic" TO WHAT PERFORM CHECK-ROW
           WHEN "p_two"
               MOVE RM-LR-P-VALUE TO GOT
               MOVE 1.0E-12 TO TOL
               MOVE "lr p" TO WHAT PERFORM CHECK-ROW
           END-EVALUATE.

       ROW-GK.
           PERFORM LOAD-X
           PERFORM LOAD-Y
           MOVE 0 TO SEP
           INSPECT F(3) TALLYING SEP FOR CHARACTERS BEFORE INITIAL "|"
           MOVE 0 TO SIDE-X SIDE-Y
           IF F(3)(1:4) = "left"
               MOVE 1 TO SIDE-X
           END-IF
           IF F(3)(SEP + 2:4) = "left"
               MOVE 1 TO SIDE-Y
           END-IF
           CALL STATIC "rm_stats_generalized_kendall" USING
               BY REFERENCE X-TBL BY VALUE X-LEN
               BY REFERENCE XD-TBL BY VALUE SIDE-X
               BY REFERENCE Y-TBL BY VALUE Y-LEN
               BY REFERENCE YD-TBL BY VALUE SIDE-Y ALT
               BY REFERENCE RM-CENSORED-KENDALL RM-ERROR-DETAIL
               RETURNING RC
           PERFORM CHECK-STATUS
           MOVE F(7) TO NUM-TEXT PERFORM PARSE-FRACTION
           MOVE NUM-OUT TO WANT
           MOVE 1.0E-13 TO TOL
           EVALUATE FUNCTION TRIM(F(6))
           WHEN "tau"
               MOVE RM-GK-TAU TO GOT
               MOVE "gk tau" TO WHAT PERFORM CHECK-ROW
           WHEN "score"
               MOVE RM-GK-SCORE TO GOT
               MOVE "gk score" TO WHAT PERFORM CHECK-ROW
           WHEN "variance"
               MOVE RM-GK-VARIANCE TO GOT
               MOVE "gk variance" TO WHAT PERFORM CHECK-ROW
           WHEN "p_two"
               MOVE RM-GK-P-VALUE TO GOT
               MOVE 1.0E-12 TO TOL
               MOVE "gk p" TO WHAT PERFORM CHECK-ROW
           END-EVALUATE.

       EXPECT-ERROR.
           COMPUTE KIND = FUNCTION MOD(RC, 256)
           IF KIND NOT = RM-STATS-INVALID-INPUT
               DISPLAY "FAIL: rejected input was accepted: "
                   FUNCTION TRIM(WHAT)
               ADD 1 TO FAILURES
           END-IF
           ADD 1 TO REPLAYED.

       EXPECT-OK.
           IF RC NOT = 0
               DISPLAY "FAIL: " FUNCTION TRIM(WHAT) " status " RC
               ADD 1 TO FAILURES
           END-IF
           ADD 1 TO REPLAYED.

*> The functions that no reference row reaches: the call must succeed and give a value.
       SMOKE.
           MOVE 1 TO X-V(1) MOVE 2 TO X-V(2) MOVE 2.5 TO X-V(3)
           MOVE 3 TO Y-V(1) MOVE 4 TO Y-V(2) MOVE 0.5 TO Y-V(3)
           MOVE 2.2 TO Y-V(4)
           MOVE 3 TO X-LEN MOVE 4 TO Y-LEN
           MOVE 0 TO KS-METHOD
           CALL STATIC "rm_stats_ks_two_sample" USING
               BY REFERENCE X-TBL BY VALUE X-LEN
               BY REFERENCE Y-TBL BY VALUE Y-LEN KS-METHOD
               BY REFERENCE SCR-TBL BY VALUE SCR-LEN
               BY REFERENCE RM-TEST-RESULT RM-ERROR-DETAIL RETURNING RC
           MOVE "ks_two_sample exact" TO WHAT PERFORM EXPECT-OK
           MOVE 1 TO KS-METHOD
           CALL STATIC "rm_stats_ks_two_sample" USING
               BY REFERENCE X-TBL BY VALUE X-LEN
               BY REFERENCE Y-TBL BY VALUE Y-LEN KS-METHOD
               BY REFERENCE SCR-TBL BY VALUE SCR-LEN
               BY REFERENCE RM-TEST-RESULT RM-ERROR-DETAIL RETURNING RC
           MOVE "ks_two_sample asymptotic" TO WHAT PERFORM EXPECT-OK
           CALL STATIC "rm_stats_kuiper_two_sample" USING
               BY REFERENCE X-TBL BY VALUE X-LEN
               BY REFERENCE Y-TBL BY VALUE Y-LEN
               BY REFERENCE SCR-TBL BY VALUE SCR-LEN
               BY REFERENCE RM-TEST-RESULT RM-ERROR-DETAIL RETURNING RC
           MOVE "kuiper_two_sample" TO WHAT PERFORM EXPECT-OK
           MOVE 0.2 TO OV-V(1) MOVE 0.4 TO OV-V(2) MOVE 0.5 TO OV-V(3)
           MOVE 0.9 TO OV-V(4)
           MOVE 4 TO XY-LEN
           CALL STATIC "rm_stats_kuiper_one_sample" USING
               BY REFERENCE OV-TBL BY VALUE XY-LEN
               BY REFERENCE RM-TEST-RESULT RM-ERROR-DETAIL RETURNING RC
           MOVE "kuiper_one_sample" TO WHAT PERFORM EXPECT-OK
           CALL STATIC "rm_stats_anderson_darling_one_sample" USING
               BY REFERENCE OV-TBL BY VALUE XY-LEN
               BY REFERENCE RM-TEST-RESULT RM-ERROR-DETAIL RETURNING RC
           MOVE "anderson_darling_one" TO WHAT PERFORM EXPECT-OK
           MOVE 0 TO KS-METHOD
           CALL STATIC "rm_stats_ks_one_sample" USING
               BY REFERENCE OV-TBL BY VALUE XY-LEN KS-METHOD
               BY REFERENCE SCR-TBL BY VALUE SCR-LEN
               BY REFERENCE RM-TEST-RESULT RM-ERROR-DETAIL RETURNING RC
           MOVE "ks_one_sample" TO WHAT PERFORM EXPECT-OK
           CALL STATIC "rm_stats_ks_one_sample_work_len" USING
               BY VALUE XY-LEN RETURNING NN
           IF NN = 0
               DISPLAY "FAIL: ks_one_sample_work_len"
               ADD 1 TO FAILURES
           END-IF
           ADD 1 TO REPLAYED
           MOVE 1 TO X-V(1) MOVE 2 TO X-V(2) MOVE 3 TO X-V(3)
           MOVE 2 TO Y-V(1) MOVE 4 TO Y-V(2) MOVE 5 TO Y-V(3)
           MOVE 6 TO Y-V(4) MOVE 7 TO Y-V(5) MOVE 8 TO Y-V(6)
           MOVE 7 TO Y-V(7)
           MOVE 3 TO SIZE-V(1) MOVE 4 TO SIZE-V(2)
           MOVE 2 TO SIZES-LEN MOVE 7 TO XY-LEN
           MOVE 0 TO X-LEN
           MOVE X-TBL TO SCR-TBL
           MOVE 1 TO X-V(1) MOVE 2 TO X-V(2) MOVE 2.5 TO X-V(3)
           MOVE X-V(1) TO OV-V(1) MOVE X-V(2) TO OV-V(2)
           MOVE X-V(3) TO OV-V(3)
           MOVE 3 TO OV-V(4) MOVE 4 TO OV-V(5) MOVE 0.5 TO OV-V(6)
           MOVE 2.2 TO OV-V(7)
           CALL STATIC "rm_stats_anderson_darling_k_sample" USING
               BY REFERENCE OV-TBL BY VALUE XY-LEN
               BY REFERENCE SIZES-TBL BY VALUE SIZES-LEN
               BY REFERENCE SCR-TBL BY VALUE SCR-LEN
               BY REFERENCE RM-AD-K RM-ERROR-DETAIL RETURNING RC
           MOVE "anderson_darling_k" TO WHAT PERFORM EXPECT-OK
           MOVE 0.5 TO D-IN
           CALL STATIC "rm_stats_kolmogorov_sf" USING BY VALUE D-IN
               BY REFERENCE SF RM-ERROR-DETAIL RETURNING RC
           MOVE "kolmogorov_sf" TO WHAT PERFORM EXPECT-OK
           CALL STATIC "rm_stats_kuiper_sf" USING BY VALUE D-IN
               BY REFERENCE SF RM-ERROR-DETAIL RETURNING RC
           MOVE "kuiper_sf" TO WHAT PERFORM EXPECT-OK
*> A product-limit curve of three steps, then its value at a point and a quantile.
           MOVE 1 TO OV-V(1) MOVE 2 TO OV-V(2) MOVE 3 TO OV-V(3)
           MOVE 0.2 TO OC-V(1) MOVE 0.5 TO OC-V(2) MOVE 0.9 TO OC-V(3)
           MOVE 3 TO XY-LEN
           MOVE 2.5 TO D-IN
           MOVE 0 TO C-IN
           CALL STATIC "rm_stats_kaplan_meier_at" USING
               BY VALUE D-IN
               BY REFERENCE OV-TBL OC-TBL BY VALUE XY-LEN C-IN
               BY REFERENCE SF RM-ERROR-DETAIL RETURNING RC
           MOVE "kaplan_meier_at" TO WHAT PERFORM EXPECT-OK
           MOVE 0.5 TO D-IN
           CALL STATIC "rm_stats_kaplan_meier_quantile" USING
               BY VALUE D-IN
               BY REFERENCE OV-TBL OC-TBL BY VALUE XY-LEN C-IN
               BY REFERENCE SF RM-ERROR-DETAIL RETURNING RC
           MOVE "kaplan_meier_quantile" TO WHAT PERFORM EXPECT-OK.

*> One input that the function must reject, for each function.
       REJECTED-INPUT.
           MOVE -1 TO D-IN
           CALL STATIC "rm_stats_kolmogorov_sf" USING BY VALUE D-IN
               BY REFERENCE SF RM-ERROR-DETAIL RETURNING RC
           MOVE "kolmogorov_sf" TO WHAT PERFORM EXPECT-ERROR
           CALL STATIC "rm_stats_kuiper_sf" USING BY VALUE D-IN
               BY REFERENCE SF RM-ERROR-DETAIL RETURNING RC
           MOVE "kuiper_sf" TO WHAT PERFORM EXPECT-ERROR
           MOVE 0 TO NN
           MOVE 0.5 TO D-IN
           CALL STATIC "rm_stats_kolmogorov_exact_sf" USING
               BY VALUE NN D-IN
               BY REFERENCE SCR-TBL BY VALUE SCR-LEN
               BY REFERENCE SF RM-ERROR-DETAIL RETURNING RC
           MOVE "kolmogorov_exact_sf" TO WHAT PERFORM EXPECT-ERROR
           MOVE 0 TO COPIES
           CALL STATIC "rm_stats_anderson_darling_sf" USING
               BY VALUE D-IN COPIES
               BY REFERENCE SF RM-ERROR-DETAIL RETURNING RC
           MOVE "anderson_darling_sf" TO WHAT PERFORM EXPECT-ERROR
           MOVE 0.5 TO C-IN
           CALL STATIC "rm_stats_anderson_darling_sf_at" USING
               BY VALUE D-IN COPIES C-IN
               BY REFERENCE SF RM-ERROR-DETAIL RETURNING RC
           MOVE "anderson_darling_sf_at" TO WHAT PERFORM EXPECT-ERROR
*> An empty sample is rejected by every test that takes samples or CDF values.
           MOVE 0 TO X-LEN Y-LEN XY-LEN SIZES-LEN
           MOVE 0 TO KS-METHOD
           CALL STATIC "rm_stats_ks_two_sample" USING
               BY REFERENCE X-TBL BY VALUE X-LEN
               BY REFERENCE Y-TBL BY VALUE Y-LEN KS-METHOD
               BY REFERENCE SCR-TBL BY VALUE SCR-LEN
               BY REFERENCE RM-TEST-RESULT RM-ERROR-DETAIL RETURNING RC
           MOVE "ks_two_sample" TO WHAT PERFORM EXPECT-ERROR
           CALL STATIC "rm_stats_kuiper_two_sample" USING
               BY REFERENCE X-TBL BY VALUE X-LEN
               BY REFERENCE Y-TBL BY VALUE Y-LEN
               BY REFERENCE SCR-TBL BY VALUE SCR-LEN
               BY REFERENCE RM-TEST-RESULT RM-ERROR-DETAIL RETURNING RC
           MOVE "kuiper_two_sample" TO WHAT PERFORM EXPECT-ERROR
           CALL STATIC "rm_stats_kuiper_one_sample" USING
               BY REFERENCE OV-TBL BY VALUE XY-LEN
               BY REFERENCE RM-TEST-RESULT RM-ERROR-DETAIL RETURNING RC
           MOVE "kuiper_one_sample" TO WHAT PERFORM EXPECT-ERROR
           CALL STATIC "rm_stats_anderson_darling_one_sample" USING
               BY REFERENCE OV-TBL BY VALUE XY-LEN
               BY REFERENCE RM-TEST-RESULT RM-ERROR-DETAIL RETURNING RC
           MOVE "anderson_darling_one" TO WHAT PERFORM EXPECT-ERROR
           CALL STATIC "rm_stats_ks_one_sample" USING
               BY REFERENCE OV-TBL BY VALUE XY-LEN KS-METHOD
               BY REFERENCE SCR-TBL BY VALUE SCR-LEN
               BY REFERENCE RM-TEST-RESULT RM-ERROR-DETAIL RETURNING RC
           MOVE "ks_one_sample" TO WHAT PERFORM EXPECT-ERROR
           CALL STATIC "rm_stats_anderson_darling_k_sample" USING
               BY REFERENCE OV-TBL BY VALUE XY-LEN
               BY REFERENCE SIZES-TBL BY VALUE SIZES-LEN
               BY REFERENCE SCR-TBL BY VALUE SCR-LEN
               BY REFERENCE RM-AD-K RM-ERROR-DETAIL RETURNING RC
           MOVE "anderson_darling_k" TO WHAT PERFORM EXPECT-ERROR
*> Functions for data with limits: no values, a flag of 2, a level of 2.
           MOVE 0 TO SIDE-X SIDE-Y
           CALL STATIC "rm_stats_kaplan_meier" USING
               BY REFERENCE X-TBL BY VALUE X-LEN
               BY REFERENCE XD-TBL BY VALUE SIDE-X
               BY REFERENCE ORD-TBL BY VALUE X-LEN
               BY REFERENCE OV-TBL OC-TBL OW-TBL BY VALUE X-LEN
               BY REFERENCE RM-KM-FIT RM-ERROR-DETAIL RETURNING RC
           MOVE "kaplan_meier" TO WHAT PERFORM EXPECT-ERROR
           CALL STATIC "rm_stats_kaplan_meier_mean" USING
               BY REFERENCE X-TBL BY VALUE X-LEN
               BY REFERENCE XD-TBL BY VALUE SIDE-X
               BY REFERENCE ORD-TBL BY VALUE X-LEN
               BY REFERENCE RM-KM-MEAN-FIT RM-ERROR-DETAIL RETURNING RC
           MOVE "kaplan_meier_mean" TO WHAT PERFORM EXPECT-ERROR
           MOVE 0.5 TO D-IN
           MOVE 0 TO C-IN
           CALL STATIC "rm_stats_kaplan_meier_at" USING
               BY VALUE D-IN
               BY REFERENCE OV-TBL OC-TBL BY VALUE XY-LEN C-IN
               BY REFERENCE SF RM-ERROR-DETAIL RETURNING RC
           MOVE "kaplan_meier_at" TO WHAT PERFORM EXPECT-ERROR
           CALL STATIC "rm_stats_kaplan_meier_quantile" USING
               BY VALUE D-IN
               BY REFERENCE OV-TBL OC-TBL BY VALUE XY-LEN C-IN
               BY REFERENCE SF RM-ERROR-DETAIL RETURNING RC
           MOVE "kaplan_meier_quantile" TO WHAT PERFORM EXPECT-ERROR
           MOVE 0.5 TO CDF-IN
           MOVE 0.01 TO VAR-IN
           MOVE 2 TO LEVEL
           CALL STATIC "rm_stats_kaplan_meier_interval" USING
               BY VALUE CDF-IN VAR-IN SIDE-X LEVEL
               BY REFERENCE RM-INTERVAL RM-ERROR-DETAIL RETURNING RC
           MOVE "kaplan_meier_interval" TO WHAT PERFORM EXPECT-ERROR
           CALL STATIC "rm_stats_logrank_test" USING
               BY REFERENCE X-TBL BY VALUE X-LEN
               BY REFERENCE XD-TBL
               BY REFERENCE Y-TBL BY VALUE Y-LEN
               BY REFERENCE YD-TBL BY VALUE SIDE-X WEIGHT ALT
               BY REFERENCE ORD-TBL BY VALUE XY-LEN
               BY REFERENCE RM-LOGRANK RM-ERROR-DETAIL RETURNING RC
           MOVE "logrank_test" TO WHAT PERFORM EXPECT-ERROR
           CALL STATIC "rm_stats_generalized_kendall" USING
               BY REFERENCE X-TBL BY VALUE X-LEN
               BY REFERENCE XD-TBL BY VALUE SIDE-X
               BY REFERENCE Y-TBL BY VALUE Y-LEN
               BY REFERENCE YD-TBL BY VALUE SIDE-Y ALT
               BY REFERENCE RM-CENSORED-KENDALL RM-ERROR-DETAIL
               RETURNING RC
           MOVE "generalized_kendall" TO WHAT PERFORM EXPECT-ERROR.
       END PROGRAM SAMPLES.
