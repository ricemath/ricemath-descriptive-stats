--  Shared compensated sums. Preserve the order of the Rust Sum helper.

generic
   type Real is digits <>;
package Ricemath_Descriptive_Stats.Sums with
    SPARK_Mode => Off  --  Floating arithmetic is not modeled by proof tools.
is
   type Sum is private;
   procedure Add (S : in out Sum; X : Real);
   function Value (S : Sum) return Real;
private
   type Sum is record
      S, C : Real := 0.0;
   end record;
end Ricemath_Descriptive_Stats.Sums;
