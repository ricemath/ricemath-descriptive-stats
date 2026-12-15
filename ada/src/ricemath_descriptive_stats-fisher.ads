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
end Ricemath_Descriptive_Stats.Fisher;
