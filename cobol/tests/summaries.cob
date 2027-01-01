*> Given plain API oracle rows, summary CALLs reproduce each result field and reject invalid inputs.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. SUMMARIES.
       ENVIRONMENT DIVISION.
       INPUT-OUTPUT SECTION.
       FILE-CONTROL.
           SELECT TSV ASSIGN TO DYNAMIC WS-PATH
               ORGANIZATION IS LINE SEQUENTIAL FILE STATUS IS WS-FS.
       DATA DIVISION.
       FILE SECTION.
       FD TSV.
       01 TSV-LINE PIC X(60000).
       WORKING-STORAGE SECTION.
       COPY RMSTATS-CODES.
       COPY RMSTATS-DETAIL.
       COPY RMSTATS-SUMMARIES.
       01 WS-PATH PIC X(512).
       01 WS-DIR PIC X(480) VALUE "tests/data".
       01 WS-FS PIC XX.
       01 WS-EOF BINARY-LONG.
       01 EXPR PIC X(30000).
       01 EXPECTED PIC X(30000).
       01 JUNK PIC X(30000).
       01 A-TEXT PIC X(30000).
       01 B-TEXT PIC X(30000).
       01 REST-TEXT PIC X(30000).
       01 RECORD-TEXT PIC X(30000).
       01 FIELD-TEXT PIC X(500).
       01 FIELD-KEY PIC X(64).
       01 FIELD-VAL PIC X(100).
       01 RECORD-PTR BINARY-LONG.
       01 LIST-IN PIC X(60000).
       01 TOK PIC X(65).
       01 LV-TBL.
          05 LV COMP-2 OCCURS 4000.
       01 LN BINARY-LONG.
       01 A-TBL.
          05 A-V COMP-2 OCCURS 4000.
       01 B-TBL.
          05 B-V COMP-2 OCCURS 4000.
       01 WORK-TBL.
          05 WORK-V COMP-2 OCCURS 4000.
       01 A-LEN BINARY-DOUBLE UNSIGNED.
       01 B-LEN BINARY-DOUBLE UNSIGNED.
       01 WORK-LEN BINARY-DOUBLE UNSIGNED VALUE 4000.
       01 SHORT-LEN BINARY-DOUBLE UNSIGNED VALUE 0.
       01 CONFIDENCE COMP-2.
       01 GOT COMP-2.
       01 WANT COMP-2.
       01 DIFF COMP-2.
       01 TOL-LIM COMP-2.
       01 PARSE-IN PIC X(65).
       01 PARSE-OUT COMP-2.
       01 PARSE-RC BINARY-LONG.
       01 PARSE-FMT PIC X(4) VALUE "%lf" & X"00".
       01 PTR BINARY-LONG.
       01 I BINARY-LONG.
       01 FIELDS-CHECKED BINARY-LONG VALUE 0.
       01 RC BINARY-LONG.
       01 FAILURES BINARY-LONG VALUE 0.
       01 REPLAYED BINARY-LONG VALUE 0.
       01 FN PIC X(30).
       01 SAVED-RESULT PIC X(256).
       01 CURRENT-RESULT PIC X(256).
       PROCEDURE DIVISION.
       MAIN-PARA.
           ACCEPT WS-PATH FROM ARGUMENT-VALUE
           IF WS-PATH NOT = SPACES MOVE WS-PATH TO WS-DIR END-IF
           MOVE SPACES TO WS-PATH
           STRING FUNCTION TRIM(WS-DIR) "/plain_api.tsv"
               DELIMITED BY SIZE INTO WS-PATH
           OPEN INPUT TSV
           IF WS-FS NOT = "00"
               DISPLAY "FAIL: cannot open plain API data"
               MOVE 2 TO RETURN-CODE STOP RUN
           END-IF
           PERFORM UNTIL WS-EOF = 1
               READ TSV AT END MOVE 1 TO WS-EOF END-READ
               IF WS-EOF = 0
                   MOVE SPACES TO EXPR EXPECTED FN
                   UNSTRING TSV-LINE DELIMITED BY X"09"
                       INTO EXPR EXPECTED
                   UNSTRING EXPR DELIMITED BY "(" INTO FN
                   IF FN = "describe_sample" OR "compare_two_groups"
                       OR "compare_paired"
                       PERFORM REPLAY-ROW
                       ADD 1 TO REPLAYED
                   END-IF
               END-IF
           END-PERFORM
           CLOSE TSV
           IF REPLAYED NOT = 3 OR FIELDS-CHECKED NOT = 40
               ADD 1 TO FAILURES
               DISPLAY "FAIL: summary replay coverage " FIELDS-CHECKED
           END-IF
           DISPLAY "summaries: replayed " REPLAYED " rows, "
               FIELDS-CHECKED " fields, " FAILURES " failures"
           IF FAILURES > 0 MOVE 1 TO RETURN-CODE END-IF
           STOP RUN.

       PARSE-NUM.
           MOVE LOW-VALUES TO PARSE-IN(65:1)
           INSPECT PARSE-IN REPLACING FIRST SPACE BY X"00"
           CALL "sscanf" USING BY REFERENCE PARSE-IN PARSE-FMT
               BY REFERENCE PARSE-OUT RETURNING PARSE-RC.

       PARSE-LIST.
           MOVE 0 TO LN
           MOVE 1 TO PTR
           PERFORM UNTIL PTR > 60000 OR LIST-IN(PTR:) = SPACES
               MOVE SPACES TO TOK
               UNSTRING LIST-IN DELIMITED BY "," INTO TOK WITH POINTER PTR
               MOVE FUNCTION TRIM(TOK) TO PARSE-IN
               PERFORM PARSE-NUM
               ADD 1 TO LN
               MOVE PARSE-OUT TO LV(LN)
           END-PERFORM.


       REPLAY-ROW.
           MOVE SPACES TO A-TEXT B-TEXT REST-TEXT
           UNSTRING EXPR DELIMITED BY "&["
               INTO JUNK A-TEXT B-TEXT
           UNSTRING A-TEXT DELIMITED BY "]" INTO LIST-IN REST-TEXT
           PERFORM PARSE-LIST
           MOVE LN TO A-LEN
           PERFORM VARYING I FROM 1 BY 1 UNTIL I > LN
               MOVE LV(I) TO A-V(I)
           END-PERFORM
           IF FN NOT = "describe_sample"
               UNSTRING B-TEXT DELIMITED BY "]"
                   INTO LIST-IN REST-TEXT
               PERFORM PARSE-LIST
               MOVE LN TO B-LEN
               PERFORM VARYING I FROM 1 BY 1 UNTIL I > LN
                   MOVE LV(I) TO B-V(I)
               END-PERFORM
           END-IF
           MOVE FUNCTION TRIM(REST-TEXT(2:)) TO PARSE-IN
           PERFORM PARSE-NUM MOVE PARSE-OUT TO CONFIDENCE
           PERFORM CALL-FUNCTION
           IF RC NOT = 0
               ADD 1 TO FAILURES
               DISPLAY "FAIL: " FN " status " RC
           END-IF
           UNSTRING EXPECTED DELIMITED BY "{"
               INTO JUNK RECORD-TEXT
           MOVE 1 TO RECORD-PTR
           PERFORM UNTIL RECORD-PTR > 30000
               OR RECORD-TEXT(RECORD-PTR:) = SPACES
               MOVE SPACES TO FIELD-TEXT FIELD-KEY FIELD-VAL
               UNSTRING RECORD-TEXT DELIMITED BY ","
                   INTO FIELD-TEXT WITH POINTER RECORD-PTR
               UNSTRING FUNCTION TRIM(FIELD-TEXT) DELIMITED BY ":"
                   INTO FIELD-KEY FIELD-VAL
               IF FIELD-KEY NOT = SPACES
                   MOVE FUNCTION TRIM(FUNCTION SUBSTITUTE(
                       FUNCTION TRIM(FIELD-VAL), "Some(", " "))
                       TO PARSE-IN
                   PERFORM PARSE-NUM
                   MOVE PARSE-OUT TO WANT
                   PERFORM GET-FIELD
                   COMPUTE DIFF = FUNCTION ABS(GOT - WANT)
                   COMPUTE TOL-LIM = 1.0E-10 *
                       FUNCTION MAX(1, FUNCTION ABS(WANT))
                   IF DIFF > TOL-LIM
                       ADD 1 TO FAILURES
                       DISPLAY "FAIL: " FN " " FIELD-KEY
                   END-IF
                   ADD 1 TO FIELDS-CHECKED
               END-IF
           END-PERFORM
           IF FN = "describe_sample"
               IF RM-SS-HAS-SKEWNESS NOT = 1
                   OR RM-SS-HAS-KURTOSIS NOT = 1
                   ADD 1 TO FAILURES
               END-IF
           END-IF
*> Given invalid confidence, each CALL must reject input and leave its result unchanged.
           PERFORM SAVE-CURRENT
           MOVE CURRENT-RESULT TO SAVED-RESULT
           MOVE 0 TO CONFIDENCE
           PERFORM CALL-FUNCTION
           IF FUNCTION MOD(RC, 256) NOT = RM-STATS-INVALID-INPUT
               ADD 1 TO FAILURES DISPLAY "FAIL: invalid confidence " FN
           END-IF
           PERFORM SAVE-CURRENT
           IF CURRENT-RESULT NOT = SAVED-RESULT
               ADD 1 TO FAILURES DISPLAY "FAIL: result changed on error"
           END-IF
           MOVE 0.5 TO CONFIDENCE
           IF FN = "describe_sample"
               CALL STATIC "rm_stats_describe_sample" USING
                   BY REFERENCE A-TBL BY VALUE A-LEN CONFIDENCE
                   BY REFERENCE WORK-TBL BY VALUE SHORT-LEN
                   BY REFERENCE RM-SAMPLE-SUMMARY RM-ERROR-DETAIL
                   RETURNING RC
           ELSE
               MOVE SHORT-LEN TO B-LEN
               PERFORM CALL-FUNCTION
           END-IF
           IF RC = 0 ADD 1 TO FAILURES END-IF.

       SAVE-CURRENT.
           EVALUATE FN
           WHEN "describe_sample"
               MOVE RM-SAMPLE-SUMMARY TO CURRENT-RESULT
           WHEN "compare_two_groups"
               MOVE RM-GROUP-COMPARISON TO CURRENT-RESULT
           WHEN "compare_paired"
               MOVE RM-PAIRED-COMPARISON TO CURRENT-RESULT
           END-EVALUATE.

       CALL-FUNCTION.
           EVALUATE FN
           WHEN "describe_sample"
               CALL STATIC "rm_stats_describe_sample" USING
                   BY REFERENCE A-TBL BY VALUE A-LEN CONFIDENCE
                   BY REFERENCE WORK-TBL BY VALUE WORK-LEN
                   BY REFERENCE RM-SAMPLE-SUMMARY RM-ERROR-DETAIL
                   RETURNING RC
           WHEN "compare_two_groups"
               CALL STATIC "rm_stats_compare_two_groups" USING
                   BY REFERENCE A-TBL BY VALUE A-LEN
                   BY REFERENCE B-TBL BY VALUE B-LEN CONFIDENCE
                   BY REFERENCE RM-GROUP-COMPARISON RM-ERROR-DETAIL
                   RETURNING RC
           WHEN "compare_paired"
               CALL STATIC "rm_stats_compare_paired" USING
                   BY REFERENCE A-TBL BY VALUE A-LEN
                   BY REFERENCE B-TBL BY VALUE B-LEN CONFIDENCE
                   BY REFERENCE RM-PAIRED-COMPARISON RM-ERROR-DETAIL
                   RETURNING RC
           END-EVALUATE.

       GET-FIELD.
           EVALUATE FN
           WHEN "describe_sample"
               EVALUATE FUNCTION TRIM(FIELD-KEY)
               WHEN "count"
                   MOVE RM-SS-COUNT TO GOT
               WHEN "mean"
                   MOVE RM-SS-MEAN TO GOT
               WHEN "variance"
                   MOVE RM-SS-VARIANCE TO GOT
               WHEN "std_dev"
                   MOVE RM-SS-STD-DEV TO GOT
               WHEN "std_error"
                   MOVE RM-SS-STD-ERROR TO GOT
               WHEN "mean_low"
                   MOVE RM-SS-MEAN-LOW TO GOT
               WHEN "mean_high"
                   MOVE RM-SS-MEAN-HIGH TO GOT
               WHEN "smallest"
                   MOVE RM-SS-SMALLEST TO GOT
               WHEN "q1"
                   MOVE RM-SS-Q1 TO GOT
               WHEN "median"
                   MOVE RM-SS-MEDIAN TO GOT
               WHEN "q3"
                   MOVE RM-SS-Q3 TO GOT
               WHEN "largest"
                   MOVE RM-SS-LARGEST TO GOT
               WHEN "iqr"
                   MOVE RM-SS-IQR TO GOT
               WHEN "skewness"
                   MOVE RM-SS-SKEWNESS TO GOT
               WHEN "kurtosis"
                   MOVE RM-SS-KURTOSIS TO GOT
               WHEN OTHER
                   ADD 1 TO FAILURES
                   DISPLAY "FAIL: unknown summary field " FIELD-KEY
               END-EVALUATE
           WHEN "compare_two_groups"
               EVALUATE FUNCTION TRIM(FIELD-KEY)
               WHEN "count_x"
                   MOVE RM-GC-COUNT-X TO GOT
               WHEN "count_y"
                   MOVE RM-GC-COUNT-Y TO GOT
               WHEN "mean_x"
                   MOVE RM-GC-MEAN-X TO GOT
               WHEN "mean_y"
                   MOVE RM-GC-MEAN-Y TO GOT
               WHEN "difference"
                   MOVE RM-GC-DIFFERENCE TO GOT
               WHEN "t"
                   MOVE RM-GC-T TO GOT
               WHEN "df"
                   MOVE RM-GC-DF TO GOT
               WHEN "p_two_sided"
                   MOVE RM-GC-P-TWO-SIDED TO GOT
               WHEN "difference_low"
                   MOVE RM-GC-DIFFERENCE-LOW TO GOT
               WHEN "difference_high"
                   MOVE RM-GC-DIFFERENCE-HIGH TO GOT
               WHEN "cohen_d"
                   MOVE RM-GC-COHEN-D TO GOT
               WHEN "hedges_g"
                   MOVE RM-GC-HEDGES-G TO GOT
               WHEN "g_low"
                   MOVE RM-GC-G-LOW TO GOT
               WHEN "g_high"
                   MOVE RM-GC-G-HIGH TO GOT
               WHEN OTHER
                   ADD 1 TO FAILURES
                   DISPLAY "FAIL: unknown summary field " FIELD-KEY
               END-EVALUATE
           WHEN "compare_paired"
               EVALUATE FUNCTION TRIM(FIELD-KEY)
               WHEN "count"
                   MOVE RM-PC-COUNT TO GOT
               WHEN "mean_difference"
                   MOVE RM-PC-MEAN-DIFFERENCE TO GOT
               WHEN "sd_difference"
                   MOVE RM-PC-SD-DIFFERENCE TO GOT
               WHEN "t"
                   MOVE RM-PC-T TO GOT
               WHEN "df"
                   MOVE RM-PC-DF TO GOT
               WHEN "p_two_sided"
                   MOVE RM-PC-P-TWO-SIDED TO GOT
               WHEN "difference_low"
                   MOVE RM-PC-DIFFERENCE-LOW TO GOT
               WHEN "difference_high"
                   MOVE RM-PC-DIFFERENCE-HIGH TO GOT
               WHEN "effect_dz"
                   MOVE RM-PC-EFFECT-DZ TO GOT
               WHEN "dz_low"
                   MOVE RM-PC-DZ-LOW TO GOT
               WHEN "dz_high"
                   MOVE RM-PC-DZ-HIGH TO GOT
               WHEN OTHER
                   ADD 1 TO FAILURES
                   DISPLAY "FAIL: unknown summary field " FIELD-KEY
               END-EVALUATE
           END-EVALUATE.
       END PROGRAM SUMMARIES.
