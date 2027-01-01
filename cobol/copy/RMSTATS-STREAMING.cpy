*> States of the running statistics (RmStatsMoments and the others): 64 bytes of caller-owned
*> storage each, no handle. Start one with its "_init" function, then push, push_array and merge.
*> The _F32 records are the states of the "_f32" functions; they have the same size.
       01 RM-MOMENTS.
          05 RM-MOMENTS-WORD          BINARY-DOUBLE UNSIGNED OCCURS 8.
       01 RM-MOMENTS-F32.
          05 RM-MOMENTS-F32-WORD      BINARY-DOUBLE UNSIGNED OCCURS 8.
       01 RM-WEIGHTED.
          05 RM-WEIGHTED-WORD         BINARY-DOUBLE UNSIGNED OCCURS 8.
       01 RM-WEIGHTED-F32.
          05 RM-WEIGHTED-F32-WORD     BINARY-DOUBLE UNSIGNED OCCURS 8.
       01 RM-COVARIANCE.
          05 RM-COVARIANCE-WORD       BINARY-DOUBLE UNSIGNED OCCURS 8.
       01 RM-COVARIANCE-F32.
          05 RM-COVARIANCE-F32-WORD   BINARY-DOUBLE UNSIGNED OCCURS 8.
       01 RM-EXPONENTIAL.
          05 RM-EXPONENTIAL-WORD      BINARY-DOUBLE UNSIGNED OCCURS 8.
       01 RM-EXPONENTIAL-F32.
          05 RM-EXPONENTIAL-F32-WORD  BINARY-DOUBLE UNSIGNED OCCURS 8.
*> Histogram states retain the caller-owned edge and count buffers.
       01 RM-HISTOGRAM.
          05 RM-HISTOGRAM-WORD        BINARY-DOUBLE UNSIGNED OCCURS 8.
       01 RM-HISTOGRAM-F32.
          05 RM-HISTOGRAM-F32-WORD    BINARY-DOUBLE UNSIGNED OCCURS 8.
*> A sketch retains its two caller-owned count buffers; each independent state needs its own.
       01 RM-SKETCH.
          05 RM-SKETCH-WORD          BINARY-DOUBLE UNSIGNED OCCURS 16.
*> The quantile result matches double, int32_t, then four bytes of C alignment padding.
       01 RM-SKETCH-QUANTILE.
          05 RM-SKETCH-VALUE         COMP-2.
          05 RM-SKETCH-BOUND-HOLDS   BINARY-LONG.
          05 FILLER                 BINARY-LONG.
