*> Replays tests/fixtures/values.tsv for the functions of the binding, then checks
*> rejected input and calls the other functions. Argument 1: the fixture folder.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. REPLAY.
       ENVIRONMENT DIVISION.
       INPUT-OUTPUT SECTION.
       FILE-CONTROL.
           SELECT TSV ASSIGN TO DYNAMIC WS-PATH
               ORGANIZATION IS LINE SEQUENTIAL FILE STATUS IS WS-FS.
       DATA DIVISION.
       FILE SECTION.
       FD TSV.
       01 TSV-LINE                     PIC X(2048).
       WORKING-STORAGE SECTION.
       COPY RMSTATS-CODES.
       COPY RMSTATS-DETAIL.
       01 WS-PATH                      PIC X(512).
       01 WS-DIR                       PIC X(480) VALUE "tests/fixtures".
       01 WS-FS                        PIC XX.
       01 WS-EOF                       PIC 9 VALUE 0.
       01 POOL-TBL.
          05 POOL-V                    COMP-2 OCCURS 20000.
       01 SAMPLE-TBL.
          05 SAMPLE OCCURS 200.
             10 S-NAME                 PIC X(32).
             10 S-START                BINARY-LONG.
             10 S-COUNT                BINARY-LONG.
       01 N-SAMPLES                    BINARY-LONG VALUE 0.
       01 N-POOL                       BINARY-LONG VALUE 0.
       01 X-TBL.
          05 X-V                       COMP-2 OCCURS 400.
       01 Y-TBL.
          05 Y-V                       COMP-2 OCCURS 400.
       01 W-TBL.
          05 W-V                       COMP-2 OCCURS 400.
       01 SC-TBL.
          05 SC-V                      COMP-2 OCCURS 400.
       01 X-LEN                        BINARY-DOUBLE UNSIGNED.
       01 Y-LEN                        BINARY-DOUBLE UNSIGNED.
       01 SC-LEN                       BINARY-DOUBLE UNSIGNED.
       01 FLD.
          05 F                         PIC X(64) OCCURS 13.
       01 NAME-1                       PIC X(32).
       01 NAME-2                       PIC X(32).
       01 RES                          COMP-2.
       01 EXPECT                       COMP-2.
       01 TOL                          COMP-2.
       01 EPS                          COMP-2.
       01 DIFF                         COMP-2.
       01 ARG-A                        COMP-2.
       01 ARG-B                        BINARY-LONG.
       01 RC                           BINARY-LONG.
       01 PARSE-IN                     PIC X(65).
       01 PARSE-OUT                    COMP-2.
       01 PARSE-FMT                    PIC X(4) VALUE "%lf" & X"00".
       01 PARSE-RC                     BINARY-LONG.
       01 KIND                         BINARY-LONG.
       01 FOUND-1                      PIC 9.
       01 FOUND-2                      PIC 9.
       01 OK                           PIC 9.
       01 SKIP-ROW                     PIC 9.
       01 FAILURES                     BINARY-LONG VALUE 0.
       01 REPLAYED                     BINARY-LONG VALUE 0.
       01 I                            BINARY-LONG.
       01 K                            BINARY-LONG.
       01 SLASH-POS                    BINARY-LONG.
       01 PLUS-POS                     BINARY-LONG.
       01 SAMPLE-ID                    BINARY-LONG.
       01 SHOW-COUNT                   PIC Z(8)9.
       01 SHOW-FAIL                    PIC Z(8)9.

       PROCEDURE DIVISION.
       MAIN-PARA.
           COMPUTE EPS = 2 ** -52
           ACCEPT WS-PATH FROM ARGUMENT-VALUE
           IF WS-PATH NOT = SPACES
               MOVE WS-PATH TO WS-DIR
           END-IF
           MOVE SPACES TO WS-PATH
           STRING FUNCTION TRIM(WS-DIR) "/samples.tsv" DELIMITED BY SIZE
               INTO WS-PATH
           PERFORM LOAD-SAMPLES
           MOVE SPACES TO WS-PATH
           STRING FUNCTION TRIM(WS-DIR) "/values.tsv" DELIMITED BY SIZE
               INTO WS-PATH
           PERFORM REPLAY-VALUES
           CALL "REJECTED" USING FAILURES
           CALL "IDENTITY" USING FAILURES
           MOVE REPLAYED TO SHOW-COUNT
           MOVE FAILURES TO SHOW-FAIL
           DISPLAY "replayed " FUNCTION TRIM(SHOW-COUNT)
               " fixture rows, " FUNCTION TRIM(SHOW-FAIL) " failures"
           IF REPLAYED < 100
               DISPLAY "FAIL: too few fixture rows were replayed"
               ADD 1 TO FAILURES
           END-IF
           IF FAILURES > 0
               MOVE 1 TO RETURN-CODE
           END-IF
           STOP RUN.

       SPLIT-TABS.
           MOVE SPACES TO FLD
           UNSTRING TSV-LINE DELIMITED BY X"09"
               INTO F(1) F(2) F(3) F(4) F(5) F(6) F(7)
                    F(8) F(9) F(10) F(11) F(12) F(13).

       OPEN-TSV.
           OPEN INPUT TSV
           IF WS-FS NOT = "00"
               DISPLAY "cannot open " FUNCTION TRIM(WS-PATH)
               MOVE 2 TO RETURN-CODE
               STOP RUN
           END-IF
           MOVE 0 TO WS-EOF.

       LOAD-SAMPLES.
           PERFORM OPEN-TSV
           PERFORM UNTIL WS-EOF = 1
               READ TSV AT END MOVE 1 TO WS-EOF END-READ
               IF WS-EOF = 0 AND TSV-LINE(1:1) NOT = "#"
                   AND TSV-LINE(1:7) NOT = "sample" & X"09"
                   PERFORM SPLIT-TABS
                   IF N-SAMPLES = 0 OR F(1)(1:32) NOT = S-NAME(N-SAMPLES)
                       ADD 1 TO N-SAMPLES
                       MOVE F(1) TO S-NAME(N-SAMPLES)
                       COMPUTE S-START(N-SAMPLES) = N-POOL + 1
                       MOVE 0 TO S-COUNT(N-SAMPLES)
                   END-IF
                   ADD 1 TO N-POOL
                   MOVE F(3) TO PARSE-IN
                   PERFORM PARSE-NUM
                   MOVE PARSE-OUT TO POOL-V(N-POOL)
                   ADD 1 TO S-COUNT(N-SAMPLES)
               END-IF
           END-PERFORM
           CLOSE TSV.

*> NAME-1 or NAME-2 into X-TBL or Y-TBL; the sample "empty" has no values.
       GET-X.
           MOVE 0 TO FOUND-1 X-LEN
           IF NAME-1 = "empty"
               MOVE 1 TO FOUND-1
           ELSE
               PERFORM VARYING I FROM 1 BY 1 UNTIL I > N-SAMPLES
                   IF S-NAME(I) = NAME-1
                       MOVE 1 TO FOUND-1
                       MOVE S-COUNT(I) TO X-LEN
                       PERFORM VARYING K FROM 1 BY 1 UNTIL K > S-COUNT(I)
                           MOVE POOL-V(S-START(I) + K - 1) TO X-V(K)
                       END-PERFORM
                   END-IF
               END-PERFORM
           END-IF.

       GET-Y.
           MOVE 0 TO FOUND-2 Y-LEN
           IF NAME-2 = "empty"
               MOVE 1 TO FOUND-2
           ELSE
               PERFORM VARYING I FROM 1 BY 1 UNTIL I > N-SAMPLES
                   IF S-NAME(I) = NAME-2
                       MOVE 1 TO FOUND-2
                       MOVE S-COUNT(I) TO Y-LEN
                       PERFORM VARYING K FROM 1 BY 1 UNTIL K > S-COUNT(I)
                           MOVE POOL-V(S-START(I) + K - 1) TO Y-V(K)
                       END-PERFORM
                   END-IF
               END-PERFORM
           END-IF.

       REPLAY-VALUES.
           PERFORM OPEN-TSV
           PERFORM UNTIL WS-EOF = 1
               READ TSV AT END MOVE 1 TO WS-EOF END-READ
               IF WS-EOF = 0 AND TSV-LINE(1:1) NOT = "#"
                   AND TSV-LINE(1:9) NOT = "function" & X"09"
                   PERFORM SPLIT-TABS
                   PERFORM REPLAY-ROW
               END-IF
           END-PERFORM
           CLOSE TSV.

       REPLAY-ROW.
           MOVE 0 TO SKIP-ROW PLUS-POS SLASH-POS
           MOVE SPACES TO NAME-1 NAME-2
           INSPECT F(2) TALLYING SLASH-POS FOR CHARACTERS BEFORE "/"
           INSPECT F(2) TALLYING PLUS-POS FOR CHARACTERS BEFORE "+"
           IF PLUS-POS < SLASH-POS
               MOVE F(2)(1:PLUS-POS) TO NAME-1
               MOVE F(2)(PLUS-POS + 2:SLASH-POS - PLUS-POS - 1) TO NAME-2
           ELSE
               MOVE F(2)(1:SLASH-POS) TO NAME-1
           END-IF
           PERFORM GET-X
           MOVE 1 TO FOUND-2
           IF NAME-2 NOT = SPACES
               PERFORM GET-Y
           END-IF
           IF FOUND-1 = 0 OR FOUND-2 = 0
               EXIT PARAGRAPH
           END-IF
           MOVE X-TBL TO W-TBL
           MOVE X-LEN TO SC-LEN
           IF SC-LEN < 1
               MOVE 1 TO SC-LEN
           END-IF
           MOVE -1 TO RC
           MOVE 0 TO RES
           EVALUATE FUNCTION TRIM(F(1))
           WHEN "mean"
               CALL STATIC "rm_stats_mean" USING
                   BY REFERENCE X-TBL BY VALUE X-LEN
                   BY REFERENCE RES RM-ERROR-DETAIL RETURNING RC
           WHEN "variance"
               PERFORM INT-ARG
               CALL STATIC "rm_stats_variance" USING
                   BY REFERENCE X-TBL BY VALUE X-LEN ARG-B
                   BY REFERENCE RES RM-ERROR-DETAIL RETURNING RC
           WHEN "skewness"
               PERFORM INT-ARG
               CALL STATIC "rm_stats_skewness" USING
                   BY REFERENCE X-TBL BY VALUE X-LEN ARG-B
                   BY REFERENCE RES RM-ERROR-DETAIL RETURNING RC
           WHEN "kurtosis"
               PERFORM INT-ARG
               CALL STATIC "rm_stats_kurtosis" USING
                   BY REFERENCE X-TBL BY VALUE X-LEN ARG-B
                   BY REFERENCE RES RM-ERROR-DETAIL RETURNING RC
           WHEN "median"
               CALL STATIC "rm_stats_median" USING
                   BY REFERENCE W-TBL BY VALUE X-LEN
                   BY REFERENCE RES RM-ERROR-DETAIL RETURNING RC
           WHEN "quantile"
               MOVE F(3) TO PARSE-IN
               PERFORM PARSE-NUM
               MOVE PARSE-OUT TO ARG-A
               MOVE F(4) TO PARSE-IN
               PERFORM PARSE-NUM
               COMPUTE ARG-B = PARSE-OUT - 1
               CALL STATIC "rm_stats_quantile" USING
                   BY REFERENCE W-TBL BY VALUE X-LEN ARG-A ARG-B
                   BY REFERENCE RES RM-ERROR-DETAIL RETURNING RC
           WHEN "mad"
               CALL STATIC "rm_stats_mad" USING
                   BY REFERENCE W-TBL BY VALUE X-LEN
                   BY REFERENCE SC-TBL BY VALUE SC-LEN
                   BY REFERENCE RES RM-ERROR-DETAIL RETURNING RC
           WHEN "pearson"
               CALL STATIC "rm_stats_pearson" USING
                   BY REFERENCE X-TBL BY VALUE X-LEN
                   BY REFERENCE Y-TBL BY VALUE Y-LEN
                   BY REFERENCE RES RM-ERROR-DETAIL RETURNING RC
           WHEN "kendall_tau_b"
               CALL STATIC "rm_stats_kendall_tau_b" USING
                   BY REFERENCE X-TBL BY VALUE X-LEN
                   BY REFERENCE Y-TBL BY VALUE Y-LEN
                   BY REFERENCE RES RM-ERROR-DETAIL RETURNING RC
           WHEN OTHER
               MOVE 1 TO SKIP-ROW
           END-EVALUATE
           IF SKIP-ROW = 1
               EXIT PARAGRAPH
           END-IF
           ADD 1 TO REPLAYED
           COMPUTE KIND = FUNCTION MOD(RC, 256)
           MOVE 0 TO OK
           IF F(8)(1:1) = "-"
               MOVE F(9) TO PARSE-IN
               PERFORM PARSE-NUM
               MOVE PARSE-OUT TO EXPECT
               MOVE F(11) TO PARSE-IN
               PERFORM PARSE-NUM
               MOVE PARSE-OUT TO TOL
               MOVE F(12) TO PARSE-IN
               PERFORM PARSE-NUM
               COMPUTE TOL = TOL * (PARSE-OUT * EPS)
               COMPUTE DIFF = FUNCTION ABS(RES - EXPECT)
*> A scale beyond the double range (the text is inf) allows any finite difference.
               IF RC = RM-STATS-OK AND (DIFF <= TOL
                   OR F(11)(1:3) = "inf")
                   MOVE 1 TO OK
               END-IF
           ELSE
               IF F(8)(1:7) = "NoValue"
                   IF KIND = RM-STATS-NO-VALUE MOVE 1 TO OK END-IF
               ELSE
                   IF KIND = RM-STATS-INVALID-INPUT MOVE 1 TO OK END-IF
               END-IF
           END-IF
           IF OK = 0
               ADD 1 TO FAILURES
               DISPLAY "FAIL: " FUNCTION TRIM(F(1)) " "
                   FUNCTION TRIM(F(2)) " " FUNCTION TRIM(F(3)) " "
                   FUNCTION TRIM(F(8)) " got " RES " exp " EXPECT " tol " TOL " diff " DIFF " status " RC
           END-IF.

       INT-ARG.
           MOVE F(3) TO PARSE-IN
           PERFORM PARSE-NUM
           MOVE PARSE-OUT TO ARG-B.

*> Exact text to double through the C library (sscanf), so nan and inf also work.
       PARSE-NUM.
           MOVE LOW-VALUES TO PARSE-IN(65:1)
           INSPECT PARSE-IN REPLACING FIRST SPACE BY X"00"
           CALL "sscanf" USING BY REFERENCE PARSE-IN PARSE-FMT
               BY REFERENCE PARSE-OUT RETURNING PARSE-RC.
