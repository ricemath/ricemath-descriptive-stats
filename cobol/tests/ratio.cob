*> Replays tests/data/ratio.tsv (made by tools/oracle/gen_ratio.py) for the three ratio-of-means functions.
*> Argument 1: the data folder. Tolerance: 1e-9 of the largest of the limits and the ratio. A limit that does
*> not exist must be NaN and the kind must say so.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. RATIO.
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
       COPY RMSTATS-RATIO.
       01 WS-PATH                      PIC X(512).
       01 WS-DIR                       PIC X(480) VALUE "tests/data".
       01 WS-FS                        PIC XX.
       01 WS-EOF                       PIC 9 VALUE 0.
       01 FLD.
          05 F                         PIC X(1500) OCCURS 11.
       01 PARSE-IN                     PIC X(65).
       01 PARSE-OUT                    COMP-2.
       01 PARSE-RC                     BINARY-LONG.
       01 PARSE-FMT                    PIC X(4) VALUE "%lf" & X"00".
       01 LIST-IN                      PIC X(1500).
       01 TOK                          PIC X(65).
       01 PTR                          BINARY-LONG.
       01 LN                           BINARY-LONG.
       01 LOAD-X-FLAG                  BINARY-LONG.
       01 X-TBL.
          05 X-V                       COMP-2 OCCURS 100.
       01 Y-TBL.
          05 Y-V                       COMP-2 OCCURS 100.
       01 X-LEN                        BINARY-DOUBLE UNSIGNED.
       01 Y-LEN                        BINARY-DOUBLE UNSIGNED.
       01 N1                           BINARY-DOUBLE UNSIGNED.
       01 N2                           BINARY-DOUBLE UNSIGNED.
       01 VARIANCES                    BINARY-LONG.
       01 CONF                         COMP-2.
       01 GOT                          COMP-2.
       01 WANT                         COMP-2.
       01 SCALE-V                      COMP-2.
       01 DIFF                         COMP-2.
       01 WANT-KIND                    BINARY-LONG.
       01 IS-NAN                       BINARY-LONG.
       01 RC                           BINARY-LONG.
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
           STRING FUNCTION TRIM(WS-DIR) "/ratio.tsv" DELIMITED BY SIZE
               INTO WS-PATH
           OPEN INPUT TSV
           IF WS-FS NOT = "00"
               DISPLAY "cannot open " FUNCTION TRIM(WS-PATH)
               MOVE 2 TO RETURN-CODE
               STOP RUN
           END-IF
           PERFORM UNTIL WS-EOF = 1
               READ TSV AT END MOVE 1 TO WS-EOF END-READ
               IF WS-EOF = 0 AND TSV-LINE(1:1) NOT = "#"
                   MOVE SPACES TO FLD
                   UNSTRING TSV-LINE DELIMITED BY X"09"
                       INTO F(1) F(2) F(3) F(4) F(5) F(6) F(7) F(8)
                            F(9) F(10) F(11)
                   PERFORM RUN-ROW
               END-IF
           END-PERFORM
           CLOSE TSV
           PERFORM REJECTED-INPUT
           MOVE REPLAYED TO SHOW-COUNT
           MOVE FAILURES TO SHOW-FAIL
           DISPLAY "COBOL ratio of means: " FUNCTION TRIM(SHOW-COUNT)
               " rows, " FUNCTION TRIM(SHOW-FAIL) " failures"
           IF FAILURES > 0 OR REPLAYED < 30
               MOVE 1 TO RETURN-CODE
           END-IF
           STOP RUN.

       PARSE-NUM.
           MOVE LOW-VALUES TO PARSE-IN(65:1)
           INSPECT PARSE-IN REPLACING FIRST SPACE BY X"00"
           CALL "sscanf" USING BY REFERENCE PARSE-IN PARSE-FMT
               BY REFERENCE PARSE-OUT RETURNING PARSE-RC.

*> LIST-IN: numbers separated by commas, into X-TBL (target 1) or Y-TBL (target 2); LN gets the count.
       LOAD-LIST.
           MOVE 1 TO PTR
           MOVE 0 TO LN
           PERFORM UNTIL PTR > LENGTH OF LIST-IN
                   OR LIST-IN(PTR:) = SPACES
               MOVE SPACES TO TOK
               UNSTRING LIST-IN DELIMITED BY "," INTO TOK
                   WITH POINTER PTR
               MOVE TOK TO PARSE-IN
               PERFORM PARSE-NUM
               ADD 1 TO LN
               IF LN <= 100
                   EVALUATE TRUE
                   WHEN LOAD-X-FLAG = 1 MOVE PARSE-OUT TO X-V(LN)
                   WHEN OTHER MOVE PARSE-OUT TO Y-V(LN)
                   END-EVALUATE
               END-IF
           END-PERFORM.

       LOAD-X.
           MOVE F(2) TO LIST-IN
           MOVE 1 TO LOAD-X-FLAG
           PERFORM LOAD-LIST
           MOVE LN TO X-LEN.

       LOAD-Y.
           MOVE F(3) TO LIST-IN
           MOVE 0 TO LOAD-X-FLAG
           PERFORM LOAD-LIST
           MOVE LN TO Y-LEN.

       RUN-ROW.
           MOVE 0 TO VARIANCES
           IF FUNCTION TRIM(F(4)) = "welch" MOVE 1 TO VARIANCES END-IF
           MOVE F(5) TO PARSE-IN PERFORM PARSE-NUM
           MOVE PARSE-OUT TO CONF
           EVALUATE FUNCTION TRIM(F(6))
           WHEN "bounded" MOVE RM-RATIO-BOUNDED TO WANT-KIND
           WHEN "outside" MOVE RM-RATIO-OUTSIDE TO WANT-KIND
           WHEN OTHER MOVE RM-RATIO-UNLIMITED TO WANT-KIND
           END-EVALUATE
           MOVE F(7) TO PARSE-IN PERFORM PARSE-NUM
           MOVE PARSE-OUT TO WANT
           MOVE F(1) TO TOK
           EVALUATE FUNCTION TRIM(F(1))
           WHEN "ratio_of_means"
               PERFORM LOAD-X
               PERFORM LOAD-Y
               CALL STATIC "rm_stats_ratio_of_means" USING
                   BY REFERENCE X-TBL BY VALUE X-LEN
                   BY REFERENCE Y-TBL BY VALUE Y-LEN
                   BY VALUE VARIANCES CONF
                   BY REFERENCE RM-RATIO RM-ERROR-DETAIL RETURNING RC
           WHEN "ratio_of_means_paired"
               PERFORM LOAD-X
               PERFORM LOAD-Y
               CALL STATIC "rm_stats_ratio_of_means_paired" USING
                   BY REFERENCE X-TBL BY VALUE X-LEN
                   BY REFERENCE Y-TBL BY VALUE Y-LEN
                   BY VALUE CONF
                   BY REFERENCE RM-RATIO RM-ERROR-DETAIL RETURNING RC
           WHEN "ratio_of_means_from_summary"
               PERFORM LOAD-X
               PERFORM LOAD-Y
               COMPUTE N1 = X-V(3)
               COMPUTE N2 = Y-V(3)
               CALL STATIC "rm_stats_ratio_of_means_from_summary" USING
                   BY VALUE X-V(1) X-V(2) N1 Y-V(1) Y-V(2) N2
                   BY VALUE VARIANCES CONF
                   BY REFERENCE RM-RATIO RM-ERROR-DETAIL RETURNING RC
           WHEN OTHER
               DISPLAY "FAIL: unknown function " FUNCTION TRIM(F(1))
               ADD 1 TO FAILURES
               EXIT PARAGRAPH
           END-EVALUATE
           ADD 1 TO REPLAYED
           IF RC NOT = 0
               DISPLAY "FAIL: " FUNCTION TRIM(F(1)) " status " RC
               ADD 1 TO FAILURES
               EXIT PARAGRAPH
           END-IF
           PERFORM CHECK-RATIO.

       CHECK-RATIO.
           IF RM-RATIO-KIND NOT = WANT-KIND
               DISPLAY "FAIL: kind " RM-RATIO-KIND " want " WANT-KIND
               ADD 1 TO FAILURES
               EXIT PARAGRAPH
           END-IF
           COMPUTE DIFF = FUNCTION ABS(RM-RATIO-VALUE - WANT)
           IF DIFF > 1.0E-12 * FUNCTION ABS(WANT)
               DISPLAY "FAIL: ratio " RM-RATIO-VALUE " want " WANT
               ADD 1 TO FAILURES
           END-IF
           MOVE FUNCTION ABS(WANT) TO SCALE-V
           EVALUATE WANT-KIND
           WHEN RM-RATIO-BOUNDED
               PERFORM LIMITS-BOUNDED
           WHEN RM-RATIO-OUTSIDE
               PERFORM LIMITS-OUTSIDE
           WHEN OTHER
               MOVE RM-RATIO-LOWER TO GOT PERFORM EXPECT-NAN
               MOVE RM-RATIO-UPPER TO GOT PERFORM EXPECT-NAN
               MOVE RM-RATIO-UP-TO TO GOT PERFORM EXPECT-NAN
               MOVE RM-RATIO-FROM TO GOT PERFORM EXPECT-NAN
           END-EVALUATE.

       LIMITS-BOUNDED.
           MOVE F(11) TO PARSE-IN PERFORM PARSE-NUM
           IF FUNCTION ABS(PARSE-OUT) > SCALE-V
               MOVE FUNCTION ABS(PARSE-OUT) TO SCALE-V
           END-IF
           MOVE RM-RATIO-UPPER TO GOT
           PERFORM CHECK-NUM-AGAINST-F10
           MOVE F(10) TO PARSE-IN PERFORM PARSE-NUM
           MOVE RM-RATIO-LOWER TO GOT
           PERFORM CHECK-NUM
           MOVE RM-RATIO-UP-TO TO GOT PERFORM EXPECT-NAN
           MOVE RM-RATIO-FROM TO GOT PERFORM EXPECT-NAN.

       LIMITS-OUTSIDE.
           MOVE F(11) TO PARSE-IN PERFORM PARSE-NUM
           IF FUNCTION ABS(PARSE-OUT) > SCALE-V
               MOVE FUNCTION ABS(PARSE-OUT) TO SCALE-V
           END-IF
           MOVE RM-RATIO-FROM TO GOT
           PERFORM CHECK-NUM-AGAINST-F10
           MOVE F(10) TO PARSE-IN PERFORM PARSE-NUM
           MOVE RM-RATIO-UP-TO TO GOT
           PERFORM CHECK-NUM
           MOVE RM-RATIO-LOWER TO GOT PERFORM EXPECT-NAN
           MOVE RM-RATIO-UPPER TO GOT PERFORM EXPECT-NAN.

       CHECK-NUM-AGAINST-F10.
           MOVE F(11) TO PARSE-IN PERFORM PARSE-NUM
           PERFORM CHECK-NUM.

       CHECK-NUM.
           COMPUTE DIFF = FUNCTION ABS(GOT - PARSE-OUT)
           IF DIFF > 1.0E-9 * SCALE-V
               DISPLAY "FAIL: limit " GOT " want " PARSE-OUT
               ADD 1 TO FAILURES
           END-IF.

       EXPECT-NAN.
           CALL "isnan" USING BY VALUE GOT RETURNING IS-NAN
           IF IS-NAN = 0
               DISPLAY "FAIL: absent limit is a number: " GOT
               ADD 1 TO FAILURES
           END-IF.

*> A sample of one value is rejected with a status, never a result.
       REJECTED-INPUT.
           MOVE 1.0 TO X-V(1) Y-V(1)
           MOVE 1 TO X-LEN Y-LEN
           MOVE 0.9 TO CONF
           CALL STATIC "rm_stats_ratio_of_means" USING
               BY REFERENCE X-TBL BY VALUE X-LEN
               BY REFERENCE Y-TBL BY VALUE Y-LEN
               BY VALUE 0 CONF
               BY REFERENCE RM-RATIO RM-ERROR-DETAIL RETURNING RC
           IF RC = 0
               DISPLAY "FAIL: short sample accepted"
               ADD 1 TO FAILURES
           END-IF.
