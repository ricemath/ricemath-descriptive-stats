*> Replays tests/data/regression.tsv for the fit functions (linear_fit, linear_fit_weighted,
*> linear_fit_origin, linear_band, poly_fit, multi_fit, theil_sen and the two work lengths).
*> Each value must be within k * 2^-52 * scale of the reference; each error row must give the
*> error kind and the argument name of the file. Argument 1: the data folder (default tests/data).
       IDENTIFICATION DIVISION.
       PROGRAM-ID. REGRESSION.
       ENVIRONMENT DIVISION.
       INPUT-OUTPUT SECTION.
       FILE-CONTROL.
           SELECT TSV ASSIGN TO DYNAMIC WS-PATH
               ORGANIZATION IS LINE SEQUENTIAL FILE STATUS IS WS-FS.
       DATA DIVISION.
       FILE SECTION.
       FD TSV.
       01 TSV-LINE                     PIC X(8000).
       WORKING-STORAGE SECTION.
       COPY RMSTATS-CODES.
       COPY RMSTATS-DETAIL.
       COPY RMSTATS-REGRESSION.
       01 WS-PATH                      PIC X(512).
       01 WS-DIR                       PIC X(480) VALUE "tests/data".
       01 WS-FS                        PIC XX.
       01 WS-EOF                       PIC 9 VALUE 0.
       01 FLD.
          05 F                         PIC X(8000) OCCURS 6.
       01 LIST-IN                      PIC X(8000).
       01 TOK                          PIC X(65).
       01 LV-TBL.
          05 LV                        COMP-2 OCCURS 3000.
       01 LN                           BINARY-LONG.
       01 X-TBL.
          05 X-V                       COMP-2 OCCURS 3000.
       01 X-LEN                        BINARY-DOUBLE UNSIGNED.
       01 Y-TBL.
          05 Y-V                       COMP-2 OCCURS 3000.
       01 Y-LEN                        BINARY-DOUBLE UNSIGNED.
       01 A-TBL.
          05 A-V                       COMP-2 OCCURS 3000.
       01 A-LEN                        BINARY-DOUBLE UNSIGNED.
       01 WORK-TBL.
          05 WORK-V                    COMP-2 OCCURS 20000.
       01 WORK-LEN                     BINARY-DOUBLE UNSIGNED.
       01 COEF-TBL.
          05 COEF-V                    COMP-2 OCCURS 64.
       01 SE-TBL.
          05 SE-V                      COMP-2 OCCURS 64.
       01 NCOLS                         BINARY-DOUBLE UNSIGNED.
       01 DEG                          BINARY-DOUBLE UNSIGNED.
       01 NCOEF                        BINARY-DOUBLE UNSIGNED.
       01 AT-X                         COMP-2.
       01 LEVEL-P                      COMP-2.
       01 CTR                       COMP-2.
       01 GOT-TBL.
          05 GOT-V                     COMP-2 OCCURS 64.
       01 GOT-NAMES.
          05 GOT-NAME                  PIC X(16) OCCURS 64.
       01 GOT-N                        BINARY-LONG.
       01 NAME-LIST                    PIC X(200).
       01 REC-IN                       PIC X(200).
       01 LF-TBL.
          05 LF-V                      COMP-2 OCCURS 10.
       01 DIFF                         COMP-2.
       01 TOL                          COMP-2.
       01 WANT                         COMP-2.
       01 SCALE-V                      COMP-2.
       01 K-V                          COMP-2.
       01 PARSE-IN                     PIC X(65).
       01 PARSE-OUT                    COMP-2.
       01 PARSE-RC                     BINARY-LONG.
       01 PARSE-FMT                    PIC X(4) VALUE "%lf" & X"00".
       01 PTR                          BINARY-LONG.
       01 P6                           BINARY-LONG.
       01 I                            BINARY-LONG.
       01 J                            BINARY-LONG.
       01 IDX-TXT                      PIC Z9.
       01 E-NAME                       PIC X(16).
       01 E-O                          PIC X(65).
       01 E-SC                         PIC X(65).
       01 E-K                          PIC X(65).
       01 ERR-KIND                     PIC X(16).
       01 ERR-ARG                      PIC X(32).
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
           STRING FUNCTION TRIM(WS-DIR) "/regression.tsv" DELIMITED BY SIZE
               INTO WS-PATH
           PERFORM REPLAY-FILE
           MOVE REPLAYED TO SHOW-COUNT
           MOVE FAILURES TO SHOW-FAIL
           DISPLAY "regression: replayed " FUNCTION TRIM(SHOW-COUNT)
               " reference rows, " FUNCTION TRIM(SHOW-FAIL) " failures"
           IF REPLAYED < 60
               DISPLAY "FAIL: too few regression rows were replayed"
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
           PERFORM UNTIL PTR > 8000 OR LIST-IN(PTR:) = SPACES
               MOVE SPACES TO TOK
               UNSTRING LIST-IN DELIMITED BY "," INTO TOK WITH POINTER PTR
               MOVE TOK TO PARSE-IN
               PERFORM PARSE-NUM
               ADD 1 TO LN
               MOVE PARSE-OUT TO LV(LN)
           END-PERFORM.

       LOAD-LISTS.
           MOVE F(2) TO LIST-IN
           PERFORM PARSE-LIST
           MOVE LN TO X-LEN
           PERFORM VARYING I FROM 1 BY 1 UNTIL I > LN
               MOVE LV(I) TO X-V(I)
           END-PERFORM
           MOVE F(3) TO LIST-IN
           PERFORM PARSE-LIST
           MOVE LN TO Y-LEN
           PERFORM VARYING I FROM 1 BY 1 UNTIL I > LN
               MOVE LV(I) TO Y-V(I)
           END-PERFORM
           MOVE 0 TO A-LEN NCOLS
           IF FUNCTION TRIM(F(1)) = "multi_fit"
               UNSTRING F(4) DELIMITED BY "|" INTO TOK LIST-IN
               MOVE TOK TO PARSE-IN
               PERFORM PARSE-NUM
               COMPUTE NCOLS = PARSE-OUT
           ELSE
               MOVE F(4) TO LIST-IN
           END-IF
           PERFORM PARSE-LIST
           MOVE LN TO A-LEN
           PERFORM VARYING I FROM 1 BY 1 UNTIL I > LN
               MOVE LV(I) TO A-V(I)
           END-PERFORM.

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
                       INTO F(1) F(2) F(3) F(4) F(5) F(6)
                   PERFORM LOAD-LISTS
                   MOVE 0 TO GOT-N
                   MOVE 0 TO RC
                   PERFORM RUN-ROW
                   PERFORM COMPARE-ROW
                   ADD 1 TO REPLAYED
               END-IF
           END-PERFORM
           CLOSE TSV.

*> Copy LF-V(1..GOT-N) to GOT-V, naming each value from NAME-LIST (comma list).
       NAME-FROM-LIST.
           MOVE 1 TO PTR
           PERFORM VARYING J FROM 1 BY 1 UNTIL J > GOT-N
               MOVE SPACES TO GOT-NAME(J)
               UNSTRING NAME-LIST DELIMITED BY "," INTO GOT-NAME(J)
                   WITH POINTER PTR
               MOVE LF-V(J) TO GOT-V(J)
           END-PERFORM.

*> Coefficient and error names c0.., se0.. then the summary of a polynomial or multiple fit.
       NAME-COEFS.
           MOVE NCOEF TO GOT-N
           PERFORM VARYING J FROM 1 BY 1 UNTIL J > NCOEF
               COMPUTE I = J - 1
               MOVE I TO IDX-TXT
               MOVE SPACES TO GOT-NAME(J) GOT-NAME(J + NCOEF)
               STRING "c" FUNCTION TRIM(IDX-TXT) DELIMITED BY SIZE
                   INTO GOT-NAME(J)
               STRING "se" FUNCTION TRIM(IDX-TXT) DELIMITED BY SIZE
                   INTO GOT-NAME(J + NCOEF)
               MOVE COEF-V(J) TO GOT-V(J)
               MOVE SE-V(J) TO GOT-V(J + NCOEF)
           END-PERFORM
           COMPUTE GOT-N = 2 * NCOEF + 3
           MOVE "r_squared" TO GOT-NAME(2 * NCOEF + 1)
           MOVE "residual_sd" TO GOT-NAME(2 * NCOEF + 2)
           MOVE "df" TO GOT-NAME(2 * NCOEF + 3)
           MOVE RM-FS-R-SQUARED TO GOT-V(2 * NCOEF + 1)
           MOVE RM-FS-RESIDUAL-SD TO GOT-V(2 * NCOEF + 2)
           MOVE RM-FS-DF TO GOT-V(2 * NCOEF + 3).

       RUN-ROW.
           EVALUATE FUNCTION TRIM(F(1))
           WHEN "linear_fit"
               CALL STATIC "rm_stats_linear_fit" USING
                   BY REFERENCE X-TBL BY VALUE X-LEN
                   BY REFERENCE Y-TBL BY VALUE Y-LEN
                   BY REFERENCE RM-LINE-FIT RM-ERROR-DETAIL RETURNING RC
               PERFORM LOAD-LINE-FIT
           WHEN "linear_fit_weighted"
               CALL STATIC "rm_stats_linear_fit_weighted" USING
                   BY REFERENCE X-TBL BY VALUE X-LEN
                   BY REFERENCE Y-TBL BY VALUE Y-LEN
                   BY REFERENCE A-TBL BY VALUE A-LEN
                   BY REFERENCE RM-LINE-FIT RM-ERROR-DETAIL RETURNING RC
               PERFORM LOAD-LINE-FIT
           WHEN "linear_fit_origin"
               CALL STATIC "rm_stats_linear_fit_origin" USING
                   BY REFERENCE X-TBL BY VALUE X-LEN
                   BY REFERENCE Y-TBL BY VALUE Y-LEN
                   BY REFERENCE RM-ORIGIN-FIT RM-ERROR-DETAIL RETURNING RC
               MOVE RM-ORIGIN-FIT TO LF-TBL
               MOVE 7 TO GOT-N
               MOVE "slope,slope_se,r_squared,residual_sd,t_slope,p_slope,df"
                   TO NAME-LIST
               PERFORM NAME-FROM-LIST
           WHEN "linear_band"
               MOVE A-V(1) TO AT-X
               MOVE A-V(2) TO LEVEL-P
               CALL STATIC "rm_stats_linear_band" USING
                   BY REFERENCE X-TBL BY VALUE X-LEN
                   BY REFERENCE Y-TBL BY VALUE Y-LEN
                   BY VALUE AT-X LEVEL-P
                   BY REFERENCE RM-BAND RM-ERROR-DETAIL RETURNING RC
               MOVE RM-BAND TO LF-TBL
               MOVE 5 TO GOT-N
               MOVE "estimate,conf_lower,conf_upper,pred_lower,pred_upper"
                   TO NAME-LIST
               PERFORM NAME-FROM-LIST
           WHEN "poly_fit"
               PERFORM RUN-POLY
           WHEN "multi_fit"
               PERFORM RUN-MULTI
           WHEN "theil_sen"
               MOVE A-V(1) TO LEVEL-P
               CALL STATIC "rm_stats_theil_sen_work_len" USING
                   BY VALUE X-LEN RETURNING WORK-LEN
               CALL STATIC "rm_stats_theil_sen" USING
                   BY REFERENCE X-TBL BY VALUE X-LEN
                   BY REFERENCE Y-TBL BY VALUE Y-LEN
                   BY VALUE LEVEL-P
                   BY REFERENCE WORK-TBL BY VALUE WORK-LEN
                   BY REFERENCE RM-THEIL-SEN RM-ERROR-DETAIL RETURNING RC
               MOVE RM-THEIL-SEN TO LF-TBL
               MOVE 4 TO GOT-N
               MOVE "slope,intercept,slope_lower,slope_upper" TO NAME-LIST
               PERFORM NAME-FROM-LIST
           WHEN "fit_work_len"
               COMPUTE DEG = A-V(1)
               COMPUTE NCOEF = A-V(2)
               CALL STATIC "rm_stats_fit_work_len" USING
                   BY VALUE DEG NCOEF RETURNING WORK-LEN
               PERFORM LOAD-LEN
           WHEN "theil_sen_work_len"
               COMPUTE DEG = A-V(1)
               CALL STATIC "rm_stats_theil_sen_work_len" USING
                   BY VALUE DEG RETURNING WORK-LEN
               PERFORM LOAD-LEN
           WHEN OTHER
               DISPLAY "FAIL: unknown function " FUNCTION TRIM(F(1))
               ADD 1 TO FAILURES
           END-EVALUATE.

       LOAD-LEN.
           MOVE 1 TO GOT-N
           MOVE "len" TO GOT-NAME(1)
           MOVE WORK-LEN TO GOT-V(1).

       LOAD-LINE-FIT.
           MOVE RM-LINE-FIT TO LF-TBL
           MOVE 10 TO GOT-N
           MOVE "slope,intercept,slope_se,intercept_se,covariance,"
               & "r_squared,residual_sd,t_slope,p_slope,df" TO NAME-LIST
           PERFORM NAME-FROM-LIST.

       RUN-POLY.
           COMPUTE DEG = A-V(1)
           COMPUTE NCOEF = DEG + 1
           MOVE A-V(2) TO CTR
           CALL STATIC "rm_stats_fit_work_len" USING
               BY VALUE X-LEN NCOEF RETURNING WORK-LEN
           CALL STATIC "rm_stats_poly_fit" USING
               BY REFERENCE X-TBL BY VALUE X-LEN
               BY REFERENCE Y-TBL BY VALUE Y-LEN
               BY VALUE DEG CTR
               BY REFERENCE WORK-TBL BY VALUE WORK-LEN
               BY REFERENCE COEF-TBL BY VALUE NCOEF
               BY REFERENCE SE-TBL BY VALUE NCOEF
               BY REFERENCE RM-FIT-SUMMARY RM-ERROR-DETAIL RETURNING RC
           PERFORM NAME-COEFS.

       RUN-MULTI.
           MOVE NCOLS TO NCOEF
           CALL STATIC "rm_stats_fit_work_len" USING
               BY VALUE Y-LEN NCOLS RETURNING WORK-LEN
           CALL STATIC "rm_stats_multi_fit" USING
               BY REFERENCE A-TBL BY VALUE A-LEN NCOLS
               BY REFERENCE Y-TBL BY VALUE Y-LEN
               BY REFERENCE WORK-TBL BY VALUE WORK-LEN
               BY REFERENCE COEF-TBL BY VALUE NCOEF
               BY REFERENCE SE-TBL BY VALUE NCOEF
               BY REFERENCE RM-FIT-SUMMARY RM-ERROR-DETAIL RETURNING RC
           PERFORM NAME-COEFS.

       COMPARE-ROW.
           IF F(5)(1:2) NOT = "- "
               PERFORM COMPARE-ERROR
           ELSE
               IF RC NOT = 0
                   DISPLAY "FAIL: " FUNCTION TRIM(F(1)) " status " RC " "
                       FUNCTION TRIM(RM-DETAIL-FIELD)
                   ADD 1 TO FAILURES
               ELSE
                   PERFORM COMPARE-VALUES
               END-IF
           END-IF.

       COMPARE-ERROR.
           MOVE SPACES TO ERR-KIND ERR-ARG
           UNSTRING F(5) DELIMITED BY ":" INTO ERR-KIND ERR-ARG
           COMPUTE KIND = FUNCTION MOD(RC, 256)
           INSPECT RM-DETAIL-FIELD REPLACING ALL X"00" BY SPACE
           IF ERR-KIND = "NoValue"
               IF KIND NOT = RM-STATS-NO-VALUE
                   DISPLAY "FAIL: " FUNCTION TRIM(F(1)) " want NoValue"
                   ADD 1 TO FAILURES
               END-IF
           ELSE
               IF KIND NOT = RM-STATS-INVALID-INPUT
                   OR FUNCTION TRIM(RM-DETAIL-FIELD) NOT =
                      FUNCTION TRIM(ERR-ARG)
                   DISPLAY "FAIL: " FUNCTION TRIM(F(1)) " want "
                       FUNCTION TRIM(F(5)) " got " KIND " "
                       FUNCTION TRIM(RM-DETAIL-FIELD)
                   ADD 1 TO FAILURES
               END-IF
           END-IF.

*> F(6) is name:o:scale:k entries split by ";".
       COMPARE-VALUES.
           MOVE 1 TO P6
           PERFORM UNTIL P6 > 8000 OR F(6)(P6:) = SPACES
               MOVE SPACES TO REC-IN
               UNSTRING F(6) DELIMITED BY ";" INTO REC-IN WITH POINTER P6
               MOVE SPACES TO E-NAME E-O E-SC E-K
               UNSTRING REC-IN DELIMITED BY ":" INTO E-NAME E-O E-SC E-K
               MOVE E-O TO PARSE-IN PERFORM PARSE-NUM
               MOVE PARSE-OUT TO WANT
               MOVE E-SC TO PARSE-IN PERFORM PARSE-NUM
               MOVE PARSE-OUT TO SCALE-V
               MOVE E-K TO PARSE-IN PERFORM PARSE-NUM
               MOVE PARSE-OUT TO K-V
               PERFORM VARYING J FROM 1 BY 1
                   UNTIL J > GOT-N OR GOT-NAME(J) = E-NAME
                   CONTINUE
               END-PERFORM
               IF J > GOT-N
                   DISPLAY "FAIL: " FUNCTION TRIM(F(1)) " no output "
                       FUNCTION TRIM(E-NAME)
                   ADD 1 TO FAILURES
               ELSE
                   COMPUTE DIFF = FUNCTION ABS(GOT-V(J) - WANT)
                   COMPUTE TOL = K-V * 2.220446049250313E-16 * SCALE-V
                   IF DIFF > TOL
                       DISPLAY "FAIL: " FUNCTION TRIM(F(1)) " "
                           FUNCTION TRIM(E-NAME)
                       ADD 1 TO FAILURES
                   END-IF
               END-IF
           END-PERFORM.
       END PROGRAM REGRESSION.
