--  Fixed-margin tests for a two by two table.
with Interfaces;

generic
   type Real is digits <>;
package Ricemath_Descriptive_Stats.Fisher with
    SPARK_Mode => Off  --  Floating arithmetic is not modeled by proof tools.
is
   --  Row-major cells a, b, c, d. Counts have no unit.
   type Table is array (1 .. 4) of Interfaces.Unsigned_64;
   type Result is record
      Fault     : Error;
      Statistic : Real := 0.0;
      P_Value   : Real := 0.0;
   end record;
   --  P(A=t)=C(a+b,t)C(c+d,a+c-t)/C(N,a+c); statistic ad/(bc).
   --  Both outputs are unitless. Less and Greater use inclusive tails.
   --  Two_Sided sums P(t)<=P(a)*(1+1e-7). A zero margin gives p=1.
   --  A zero denominator gives infinity or NaN, as in Rust.
   --  Invalid table: u64 total overflow, then total >= 2**mantissa bits.
   function Fisher_Exact (Cells : Table; Alt : Alternative) return Result;

   type Estimate_Result is record
      Fault : Error;
      Value : Real := 0.0;
   end record;
   type Interval_Result is record
      Fault : Error;
      Lower : Real := 0.0;
      Upper : Real := 0.0;
   end record;
   --  Conditional maximum likelihood odds ratio (unitless).
   --  Solved in Long_Float, rounded once to Real. Support ends give 0 or
   --  infinity; a zero margin gives NaN. Invalid table: as Fisher_Exact.
   function Fisher_Conditional_Odds_Ratio
     (Cells : Table) return Estimate_Result;
   --  Exact conditional confidence interval of the odds ratio (unitless).
   --  Tails are (1-Confidence)/2 for Two_Sided, else 1-Confidence.
   --  Less starts at 0, Greater ends at infinity. A zero margin gives
   --  (0, infinity). Invalid table first, then "confidence" unless finite
   --  and strictly between 0 and 1.
   function Fisher_Odds_Ratio_Interval
     (Cells : Table; Confidence : Real; Alt : Alternative)
      return Interval_Result;
end Ricemath_Descriptive_Stats.Fisher;
