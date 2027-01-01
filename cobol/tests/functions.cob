*> Replays tests/data/autocorr.tsv and tests/data/histogram.tsv for the series, histogram and
*> kernel functions, then checks rejected input. Argument 1: the data folder (default tests/data).
       IDENTIFICATION DIVISION.
       PROGRAM-ID. FUNCTIONS.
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
       COPY RMSTATS-RESULTS.
       01 HIST-B.
          05 HIST-B-WORD BINARY-DOUBLE UNSIGNED OCCURS 8.
       01 CNT-B.
          05 CNT-B-V BINARY-DOUBLE UNSIGNED OCCURS 3000.
       01 HIST-HALF BINARY-DOUBLE UNSIGNED.
       01 HIST-REST BINARY-DOUBLE UNSIGNED.
       01 HIST-START BINARY-LONG.
       01 SKIPPED BINARY-DOUBLE UNSIGNED.
       01 BIN-N BINARY-LONG.
       01 SEEN-COUNT BINARY-DOUBLE UNSIGNED.
       01 Q COMP-2.
       01 NAN-BITS BINARY-DOUBLE UNSIGNED VALUE 9221120237041090560.
       01 NAN-VALUE REDEFINES NAN-BITS COMP-2.
       01 FINITE-SAVE COMP-2.
       01 WS-PATH                      PIC X(512).
       01 WS-DIR                       PIC X(480) VALUE "tests/data".
       01 WS-FS                        PIC XX.
       01 WS-EOF                       PIC 9 VALUE 0.
       01 FLD.
          05 F                         PIC X(60000) OCCURS 4.
       01 LIST-IN                      PIC X(60000).
       01 TOK                          PIC X(65).
       01 LV-TBL.
          05 LV                        COMP-2 OCCURS 3000.
       01 LN                           BINARY-LONG.
       01 D-TBL.
          05 D-V                       COMP-2 OCCURS 3000.
       01 D-LEN                        BINARY-DOUBLE UNSIGNED.
       01 E-TBL.
          05 E-V                       COMP-2 OCCURS 3000.
       01 E-LEN                        BINARY-DOUBLE UNSIGNED.
       01 W-TBL.
          05 W-V                       COMP-2 OCCURS 3000.
       01 W-LEN                        BINARY-DOUBLE UNSIGNED.
       01 X-TBL.
          05 X-V                       COMP-2 OCCURS 3000.
       01 X-LEN                        BINARY-DOUBLE UNSIGNED.
       01 WANT-TBL.
          05 WANT-V                    COMP-2 OCCURS 3000.
       01 WANT-N                       BINARY-LONG.
       01 OUT-TBL.
          05 OUT-V                    COMP-2 OCCURS 3000.
       01 OUT-N                        BINARY-LONG.
       01 CNT-TBL.
          05 CNT-V                     BINARY-DOUBLE UNSIGNED OCCURS 3000.
       01 CNT-LEN                      BINARY-DOUBLE UNSIGNED.
       01 INSIDE                       BINARY-DOUBLE UNSIGNED.
       01 LAG                          BINARY-DOUBLE UNSIGNED.
       01 OUT-LEN                      BINARY-DOUBLE UNSIGNED.
       01 BINS                         BINARY-DOUBLE UNSIGNED.
       01 LO                           COMP-2.
       01 HI                           COMP-2.
       01 BW                           COMP-2.
       01 AT-X                         COMP-2.
       01 RES                          COMP-2.
       01 DIFF                         COMP-2.
       01 TOL                          COMP-2.
       01 PARSE-IN                     PIC X(65).
       01 PARSE-OUT                    COMP-2.
       01 PARSE-RC                     BINARY-LONG.
       01 PARSE-FMT                    PIC X(4) VALUE "%lf" & X"00".
       01 PTR                          BINARY-LONG.
       01 I                            BINARY-LONG.
       01 K1                           PIC X(60000).
       01 K2                           PIC X(60000).
       01 K3                           PIC X(60000).
       01 KEY-NAME                     PIC X(16).
       01 KEY-VAL                      PIC X(60000).
       01 EDGES-TXT                    PIC X(60000).
       01 WEIGHTS-TXT                  PIC X(60000).
       01 LAG-TXT                      PIC X(16).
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
           STRING FUNCTION TRIM(WS-DIR) "/autocorr.tsv" DELIMITED BY SIZE
               INTO WS-PATH
           PERFORM REPLAY-FILE
           MOVE SPACES TO WS-PATH
           STRING FUNCTION TRIM(WS-DIR) "/histogram.tsv" DELIMITED BY SIZE
               INTO WS-PATH
           PERFORM REPLAY-FILE
           PERFORM REJECTED-INPUT
           MOVE REPLAYED TO SHOW-COUNT
           MOVE FAILURES TO SHOW-FAIL
           DISPLAY "replayed " FUNCTION TRIM(SHOW-COUNT)
               " reference rows, " FUNCTION TRIM(SHOW-FAIL) " failures"
           IF REPLAYED < 100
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

*> LIST-IN (numbers split by commas, or "-") into LV(1..LN).
       PARSE-LIST.
           MOVE 0 TO LN
           MOVE 1 TO PTR
           IF LIST-IN(1:2) = "- " OR LIST-IN = SPACES
               EXIT PARAGRAPH
           END-IF
           PERFORM UNTIL PTR > 60000 OR LIST-IN(PTR:) = SPACES
               MOVE SPACES TO TOK
               UNSTRING LIST-IN DELIMITED BY "," INTO TOK WITH POINTER PTR
               MOVE TOK TO PARSE-IN
               PERFORM PARSE-NUM
               ADD 1 TO LN
               MOVE PARSE-OUT TO LV(LN)
           END-PERFORM.

       LIST-TO-D.
           MOVE F(2) TO LIST-IN
           PERFORM PARSE-LIST
           MOVE LN TO D-LEN
           PERFORM VARYING I FROM 1 BY 1 UNTIL I > LN
               MOVE LV(I) TO D-V(I)
           END-PERFORM.

       LIST-TO-WANT.
           MOVE F(4) TO LIST-IN
           PERFORM PARSE-LIST
           MOVE LN TO WANT-N
           PERFORM VARYING I FROM 1 BY 1 UNTIL I > LN
               MOVE LV(I) TO WANT-V(I)
           END-PERFORM.

*> Split the aux column: edges=.. weights=.. lo=.. hi=.. bins=.. bandwidth=.. at=.. max_lag=..
       PARSE-AUX.
           MOVE SPACES TO K1 K2 K3 EDGES-TXT WEIGHTS-TXT
           MOVE 0 TO E-LEN W-LEN LAG BINS
           MOVE 0 TO LO HI BW AT-X
           UNSTRING F(3) DELIMITED BY ";" INTO K1 K2 K3
           MOVE K1 TO KEY-VAL PERFORM ONE-KEY
           MOVE K2 TO KEY-VAL PERFORM ONE-KEY
           MOVE K3 TO KEY-VAL PERFORM ONE-KEY
           IF EDGES-TXT NOT = SPACES
               MOVE EDGES-TXT TO LIST-IN
               PERFORM PARSE-LIST
               MOVE LN TO E-LEN
               PERFORM VARYING I FROM 1 BY 1 UNTIL I > LN
                   MOVE LV(I) TO E-V(I)
               END-PERFORM
           END-IF
           IF WEIGHTS-TXT NOT = SPACES
               MOVE WEIGHTS-TXT TO LIST-IN
               PERFORM PARSE-LIST
               MOVE LN TO W-LEN
               PERFORM VARYING I FROM 1 BY 1 UNTIL I > LN
                   MOVE LV(I) TO W-V(I)
               END-PERFORM
           END-IF.

       ONE-KEY.
           MOVE SPACES TO KEY-NAME LIST-IN
           UNSTRING KEY-VAL DELIMITED BY "=" INTO KEY-NAME LIST-IN
           MOVE LIST-IN(1:64) TO PARSE-IN
           EVALUATE FUNCTION TRIM(KEY-NAME)
               WHEN "edges" MOVE LIST-IN TO EDGES-TXT
               WHEN "weights" MOVE LIST-IN TO WEIGHTS-TXT
               WHEN "lo" PERFORM PARSE-NUM MOVE PARSE-OUT TO LO
               WHEN "hi" PERFORM PARSE-NUM MOVE PARSE-OUT TO HI
               WHEN "bandwidth" PERFORM PARSE-NUM MOVE PARSE-OUT TO BW
               WHEN "at" PERFORM PARSE-NUM MOVE PARSE-OUT TO AT-X
               WHEN "bins" PERFORM PARSE-NUM COMPUTE BINS = PARSE-OUT
               WHEN "max_lag" PERFORM PARSE-NUM COMPUTE LAG = PARSE-OUT
           END-EVALUATE.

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
                       INTO F(1) F(2) F(3) F(4)
                   PERFORM LIST-TO-D
                   PERFORM LIST-TO-WANT
                   PERFORM PARSE-AUX
                   MOVE 0 TO OUT-N RC
                   PERFORM RUN-ROW
                   PERFORM COMPARE-ROW
                   ADD 1 TO REPLAYED
               END-IF
           END-PERFORM
           CLOSE TSV.

       RUN-ROW.
           COMPUTE OUT-LEN = LAG + 1
           COMPUTE CNT-LEN = E-LEN - 1
           EVALUATE FUNCTION TRIM(F(1))
           WHEN "autocovariance_biased"
               CALL STATIC "rm_stats_autocovariance_biased" USING
                   BY REFERENCE D-TBL BY VALUE D-LEN LAG
                   BY REFERENCE OUT-TBL BY VALUE OUT-LEN
                   BY REFERENCE RM-ERROR-DETAIL RETURNING RC
               MOVE OUT-LEN TO OUT-N
           WHEN "autocovariance_unbiased"
               CALL STATIC "rm_stats_autocovariance_unbiased" USING
                   BY REFERENCE D-TBL BY VALUE D-LEN LAG
                   BY REFERENCE OUT-TBL BY VALUE OUT-LEN
                   BY REFERENCE RM-ERROR-DETAIL RETURNING RC
               MOVE OUT-LEN TO OUT-N
           WHEN "autocorrelation_biased"
               CALL STATIC "rm_stats_autocorrelation_biased" USING
                   BY REFERENCE D-TBL BY VALUE D-LEN LAG
                   BY REFERENCE OUT-TBL BY VALUE OUT-LEN
                   BY REFERENCE RM-ERROR-DETAIL RETURNING RC
               MOVE OUT-LEN TO OUT-N
           WHEN "autocorrelation_unbiased"
               CALL STATIC "rm_stats_autocorrelation_unbiased" USING
                   BY REFERENCE D-TBL BY VALUE D-LEN LAG
                   BY REFERENCE OUT-TBL BY VALUE OUT-LEN
                   BY REFERENCE RM-ERROR-DETAIL RETURNING RC
               MOVE OUT-LEN TO OUT-N
           WHEN "ljung_box"
               CALL STATIC "rm_stats_ljung_box" USING
                   BY REFERENCE D-TBL BY VALUE D-LEN LAG
                   BY REFERENCE OUT-V(1) RM-ERROR-DETAIL RETURNING RC
               MOVE 1 TO OUT-N
           WHEN "histogram_counts"
               CALL STATIC "rm_stats_histogram_counts" USING
                   BY REFERENCE D-TBL BY VALUE D-LEN
                   BY REFERENCE E-TBL BY VALUE E-LEN
                   BY REFERENCE CNT-TBL BY VALUE CNT-LEN
                   BY REFERENCE INSIDE RM-ERROR-DETAIL RETURNING RC
               PERFORM COUNTS-TO-OUT
               ADD 1 TO OUT-N
               MOVE INSIDE TO OUT-V(OUT-N)
               PERFORM COMPARE-ROW
               PERFORM RUNNING-HISTOGRAM
           WHEN "histogram_density"
               CALL STATIC "rm_stats_histogram_density" USING
                   BY REFERENCE D-TBL BY VALUE D-LEN
                   BY REFERENCE E-TBL BY VALUE E-LEN
                   BY REFERENCE CNT-TBL BY VALUE CNT-LEN
                   BY REFERENCE OUT-TBL BY VALUE CNT-LEN
                   BY REFERENCE RM-ERROR-DETAIL RETURNING RC
               MOVE CNT-LEN TO OUT-N
           WHEN "histogram_equal_counts"
               CALL STATIC "rm_stats_histogram_equal_counts" USING
                   BY REFERENCE D-TBL BY VALUE D-LEN LO HI BINS
                   BY REFERENCE CNT-TBL BY VALUE BINS
                   BY REFERENCE INSIDE RM-ERROR-DETAIL RETURNING RC
               MOVE BINS TO CNT-LEN
               PERFORM COUNTS-TO-OUT
               ADD 1 TO OUT-N
               MOVE INSIDE TO OUT-V(OUT-N)
           WHEN "histogram_equal_density"
               CALL STATIC "rm_stats_histogram_equal_density" USING
                   BY REFERENCE D-TBL BY VALUE D-LEN LO HI BINS
                   BY REFERENCE CNT-TBL BY VALUE BINS
                   BY REFERENCE OUT-TBL BY VALUE BINS
                   BY REFERENCE RM-ERROR-DETAIL RETURNING RC
               MOVE BINS TO OUT-N
           WHEN "histogram_weighted"
               CALL STATIC "rm_stats_histogram_weighted" USING
                   BY REFERENCE D-TBL BY VALUE D-LEN
                   BY REFERENCE W-TBL BY VALUE W-LEN
                   BY REFERENCE E-TBL BY VALUE E-LEN
                   BY REFERENCE OUT-TBL BY VALUE CNT-LEN
                   BY REFERENCE RES RM-ERROR-DETAIL RETURNING RC
               MOVE CNT-LEN TO OUT-N
               ADD 1 TO OUT-N
               MOVE RES TO OUT-V(OUT-N)
           WHEN "histogram_weighted_density"
               CALL STATIC "rm_stats_histogram_weighted_density" USING
                   BY REFERENCE D-TBL BY VALUE D-LEN
                   BY REFERENCE W-TBL BY VALUE W-LEN
                   BY REFERENCE E-TBL BY VALUE E-LEN
                   BY REFERENCE OUT-TBL BY VALUE CNT-LEN
                   BY REFERENCE RM-ERROR-DETAIL RETURNING RC
               MOVE CNT-LEN TO OUT-N
           WHEN "bin_width_sturges"
               CALL STATIC "rm_stats_bin_width_sturges" USING
                   BY REFERENCE D-TBL BY VALUE D-LEN
                   BY REFERENCE OUT-V(1) RM-ERROR-DETAIL RETURNING RC
               MOVE 1 TO OUT-N
           WHEN "bin_width_scott"
               CALL STATIC "rm_stats_bin_width_scott" USING
                   BY REFERENCE D-TBL BY VALUE D-LEN
                   BY REFERENCE OUT-V(1) RM-ERROR-DETAIL RETURNING RC
               MOVE 1 TO OUT-N
           WHEN "bin_width_freedman_diaconis"
               CALL STATIC "rm_stats_bin_width_freedman_diaconis" USING
                   BY REFERENCE D-TBL BY VALUE D-LEN
                   BY REFERENCE OUT-V(1) RM-ERROR-DETAIL RETURNING RC
               MOVE 1 TO OUT-N
           WHEN "bandwidth_scott"
               CALL STATIC "rm_stats_bandwidth_scott" USING
                   BY REFERENCE D-TBL BY VALUE D-LEN
                   BY REFERENCE OUT-V(1) RM-ERROR-DETAIL RETURNING RC
               MOVE 1 TO OUT-N
           WHEN "bandwidth_silverman"
               CALL STATIC "rm_stats_bandwidth_silverman" USING
                   BY REFERENCE D-TBL BY VALUE D-LEN
                   BY REFERENCE OUT-V(1) RM-ERROR-DETAIL RETURNING RC
               MOVE 1 TO OUT-N
           WHEN "kde_gaussian"
               CALL STATIC "rm_stats_kde_gaussian" USING
                   BY REFERENCE D-TBL BY VALUE D-LEN BW AT-X
                   BY REFERENCE OUT-V(1) RM-ERROR-DETAIL RETURNING RC
               MOVE 1 TO OUT-N
           WHEN "kde_gaussian_cdf"
               CALL STATIC "rm_stats_kde_gaussian_cdf" USING
                   BY REFERENCE D-TBL BY VALUE D-LEN BW AT-X
                   BY REFERENCE OUT-V(1) RM-ERROR-DETAIL RETURNING RC
               MOVE 1 TO OUT-N
           WHEN OTHER
               DISPLAY "FAIL: unknown function " FUNCTION TRIM(F(1))
               ADD 1 TO FAILURES
           END-EVALUATE.

       COUNTS-TO-OUT.
           MOVE CNT-LEN TO OUT-N
           PERFORM VARYING I FROM 1 BY 1 UNTIL I > OUT-N
               MOVE CNT-V(I) TO OUT-V(I)
           END-PERFORM.

       COMPARE-ROW.
           IF RC NOT = 0
               DISPLAY "FAIL: " FUNCTION TRIM(F(1)) " status " RC
               DISPLAY "  " FUNCTION TRIM(RM-DETAIL-FIELD) " "
                   FUNCTION TRIM(RM-DETAIL-REASON) " n=" D-LEN
               ADD 1 TO FAILURES
           ELSE
               IF OUT-N NOT = WANT-N
                   DISPLAY "FAIL: " FUNCTION TRIM(F(1)) " length"
                   ADD 1 TO FAILURES
               ELSE
                   PERFORM VARYING I FROM 1 BY 1 UNTIL I > WANT-N
                       COMPUTE DIFF = FUNCTION ABS(OUT-V(I) - WANT-V(I))
                       COMPUTE TOL = 1.0E-12
                           * FUNCTION MAX(FUNCTION ABS(WANT-V(I)), 1)
                       IF DIFF > TOL
                           DISPLAY "FAIL: " FUNCTION TRIM(F(1)) " value " I
                           ADD 1 TO FAILURES
                       END-IF
                   END-PERFORM
               END-IF
           END-IF.

*> A series with a lag past its length, edges that fall, a negative bandwidth: each is rejected.
       REJECTED-INPUT.
           MOVE 3 TO D-LEN
           MOVE 1 TO D-V(1) MOVE 2 TO D-V(2) MOVE 4 TO D-V(3)
           MOVE 7 TO LAG
           MOVE 8 TO OUT-LEN
           CALL STATIC "rm_stats_autocorrelation_biased" USING
               BY REFERENCE D-TBL BY VALUE D-LEN LAG
               BY REFERENCE OUT-TBL BY VALUE OUT-LEN
               BY REFERENCE RM-ERROR-DETAIL RETURNING RC
           PERFORM EXPECT-ERROR
           MOVE 2 TO E-V(1) MOVE 1 TO E-V(2) MOVE 0 TO E-V(3)
           MOVE 3 TO E-LEN
           MOVE 2 TO CNT-LEN
           CALL STATIC "rm_stats_histogram_counts" USING
               BY REFERENCE D-TBL BY VALUE D-LEN
               BY REFERENCE E-TBL BY VALUE E-LEN
               BY REFERENCE CNT-TBL BY VALUE CNT-LEN
               BY REFERENCE INSIDE RM-ERROR-DETAIL RETURNING RC
           PERFORM EXPECT-ERROR
           MOVE -1 TO BW
           MOVE 1 TO AT-X
           CALL STATIC "rm_stats_kde_gaussian" USING
               BY REFERENCE D-TBL BY VALUE D-LEN BW AT-X
               BY REFERENCE RES RM-ERROR-DETAIL RETURNING RC
           PERFORM EXPECT-ERROR.

       EXPECT-ERROR.
           COMPUTE KIND = FUNCTION MOD(RC, 256)
           IF KIND NOT = RM-STATS-INVALID-INPUT
               DISPLAY "FAIL: rejected input was accepted"
               ADD 1 TO FAILURES
           END-IF
           ADD 1 TO REPLAYED.

*> Given histogram oracle rows, merged chunks and skipped non-finite input preserve expected counts.
       RUNNING-HISTOGRAM.
           CALL STATIC "rm_stats_running_histogram_init" USING
               BY REFERENCE RM-HISTOGRAM E-TBL BY VALUE E-LEN
               BY REFERENCE CNT-TBL BY VALUE CNT-LEN
               BY REFERENCE RM-ERROR-DETAIL RETURNING RC
           PERFORM HIST-STATUS
           CALL STATIC "rm_stats_running_histogram_init" USING
               BY REFERENCE HIST-B E-TBL BY VALUE E-LEN
               BY REFERENCE CNT-B BY VALUE CNT-LEN
               BY REFERENCE RM-ERROR-DETAIL RETURNING RC
           PERFORM HIST-STATUS
           COMPUTE HIST-HALF = FUNCTION INTEGER(D-LEN / 2)
           COMPUTE HIST-REST = D-LEN - HIST-HALF
           COMPUTE HIST-START = HIST-HALF + 1
           CALL STATIC "rm_stats_running_histogram_push_array" USING
               BY REFERENCE RM-HISTOGRAM D-TBL BY VALUE HIST-HALF
               BY REFERENCE RM-ERROR-DETAIL RETURNING RC
           PERFORM HIST-STATUS
           CALL STATIC "rm_stats_running_histogram_push_array_skipping"
               USING BY REFERENCE HIST-B D-V(HIST-START)
               BY VALUE HIST-REST BY REFERENCE SKIPPED RM-ERROR-DETAIL
               RETURNING RC
           PERFORM HIST-STATUS
           IF SKIPPED NOT = 0 ADD 1 TO FAILURES END-IF
           CALL STATIC "rm_stats_running_histogram_merge" USING
               BY REFERENCE RM-HISTOGRAM HIST-B RM-ERROR-DETAIL
               RETURNING RC
           PERFORM HIST-STATUS
           PERFORM COUNTS-TO-OUT
           ADD 1 TO OUT-N MOVE INSIDE TO OUT-V(OUT-N)
           PERFORM COMPARE-ROW
*> Rejected non-finite arrays must leave the accumulated counts intact.
           MOVE D-V(1) TO FINITE-SAVE
           MOVE NAN-VALUE TO D-V(1)
           CALL STATIC "rm_stats_running_histogram_push_array" USING
               BY REFERENCE RM-HISTOGRAM D-TBL BY VALUE D-LEN
               BY REFERENCE RM-ERROR-DETAIL RETURNING RC
           IF RC = 0 ADD 1 TO FAILURES END-IF
           MOVE 1 TO HIST-REST
           CALL STATIC "rm_stats_running_histogram_push_array_skipping"
               USING BY REFERENCE RM-HISTOGRAM D-TBL
               BY VALUE HIST-REST BY REFERENCE SKIPPED RM-ERROR-DETAIL
               RETURNING RC
           PERFORM HIST-STATUS
           IF SKIPPED NOT = 1 ADD 1 TO FAILURES END-IF
           MOVE FINITE-SAVE TO D-V(1)
           PERFORM COUNTS-TO-OUT
           ADD 1 TO OUT-N MOVE INSIDE TO OUT-V(OUT-N)
           PERFORM COMPARE-ROW
*> Every occupied oracle bin bounds a quantile at the midpoint of its count range.
           MOVE 0 TO SEEN-COUNT
           PERFORM VARYING I FROM 1 BY 1 UNTIL I > D-LEN
               IF D-V(I) < E-V(1) ADD 1 TO SEEN-COUNT END-IF
           END-PERFORM
           PERFORM VARYING BIN-N FROM 1 BY 1 UNTIL BIN-N > CNT-LEN
               IF WANT-V(BIN-N) > 0
                   COMPUTE Q = (SEEN-COUNT + WANT-V(BIN-N) / 2) / D-LEN
                   PERFORM HIST-QUANTILE
               END-IF
               COMPUTE SEEN-COUNT = SEEN-COUNT + WANT-V(BIN-N)
           END-PERFORM
           MOVE 0 TO RC.

       HIST-QUANTILE.
           CALL STATIC "rm_stats_running_histogram_quantile_bins" USING
               BY REFERENCE RM-HISTOGRAM BY VALUE Q
               BY REFERENCE RM-INTERVAL RM-ERROR-DETAIL RETURNING RC
           PERFORM HIST-STATUS
           COMPUTE HIST-START = BIN-N + 1
           IF RM-LOWER NOT = E-V(BIN-N)
               OR RM-UPPER NOT = E-V(HIST-START)
               ADD 1 TO FAILURES DISPLAY "FAIL: histogram quantile bin"
           END-IF.

       HIST-STATUS.
           IF RC NOT = 0
               ADD 1 TO FAILURES DISPLAY "FAIL: running histogram status " RC
           END-IF.
       END PROGRAM FUNCTIONS.
