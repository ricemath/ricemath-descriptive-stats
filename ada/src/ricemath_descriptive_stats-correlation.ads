--  Correlation coefficients and Student-t significance tests.

generic
   type Real is digits <>;
package Ricemath_Descriptive_Stats.Correlation with
    SPARK_Mode => Off  --  Floating arithmetic is not modeled by proof tools.
is
   --  Inputs keep their order and may have any positive lower bound.
   --  Coefficients use Real arithmetic; test tails use Long_Float arithmetic.
   --  All calls require equal lengths and finite data with exact counts.
   --  Coefficients require two values; significance tests require three.
   type Vector is array (Positive range <>) of Real;
   type Result is record
      Fault     : Error;
      Statistic : Real := 0.0;
      P_Value   : Real := 0.0;
   end record;
   --  r = sum(dx dy)/(sqrt(sum dx**2) sqrt(sum dy**2)), unitless.
   --  Invalid x, then y; No_Value for zero variance or a nonfinite result.
   function Pearson (X, Y : Vector) return Result;
   --  rho = Pearson of average ranks, unitless. Uses 3*n scratch values.
   --  Invalid x, y, scratch in order; No_Value for constant ranks or overflow.
   function Spearman (X, Y : Vector; Scratch : in out Vector) return Result;
   --  tau_b = (nc-nd)/sqrt((pairs-tx)*(pairs-ty)), unitless, O(n**2).
   --  Invalid x, y, pair count (x); No_Value for all ties or overflow.
   function Kendall_Tau_B (X, Y : Vector) return Result;
   --  Same tau_b by pair heapsort and merge inversions, O(n log n).
   --  Unitless; same errors, then invalid scratch. Uses 3*n scratch values.
   function Kendall_Tau_B_Merge
     (X, Y : Vector; Scratch : in out Vector) return Result;
   --  r and Student-t p, df=n-2, via I_(1-r*r)((n-2)/2,1/2).
   --  Both unitless. Checks x (at least 3), then Pearson errors.
   function Pearson_Test (X, Y : Vector; Alt : Alternative) return Result;
   --  rho and asymptotic Student-t p, df=n-2, same beta formula.
   --  Both unitless. Checks x (at least 3), then Spearman errors.
   function Spearman_Test
     (X, Y : Vector; Alt : Alternative; Scratch : in out Vector) return Result;
end Ricemath_Descriptive_Stats.Correlation;
