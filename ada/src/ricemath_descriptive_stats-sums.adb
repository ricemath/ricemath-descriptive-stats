package body Ricemath_Descriptive_Stats.Sums
  with
    SPARK_Mode => Off  --  Floating arithmetic is not modeled by proof tools.
is
   procedure Add (S : in out Sum; X : Real) is
      T : constant Real := S.S + X;
   begin
      S.C := S.C + (if abs S.S >= abs X then (S.S - T) + X else (X - T) + S.S);
      S.S := T;
   end Add;
   function Value (S : Sum) return Real
   is (S.S + S.C);
end Ricemath_Descriptive_Stats.Sums;
