with Ricemath_Descriptive_Stats.Float_Ops;
with Ricemath_Descriptive_Stats.Sums;

package body Ricemath_Descriptive_Stats.Numerics
  with
    SPARK_Mode => Off  --  Floating arithmetic is not modeled by proof tools.
is
   package Ops is new Ricemath_Descriptive_Stats.Float_Ops (Real);
   package Sums is new Ricemath_Descriptive_Stats.Sums (Real);
   use Sums;
   function Check_Data (Data : Vector; Minimum : Natural) return Error
   is (if Data'Length < Minimum
       then Invalid ("data", "has too few values")
       elsif (for some V of Data => not Ops.Is_Finite (V))
       then
         Invalid ("data", "every value must be finite (no NaN, no infinity)")
       elsif Long_Long_Integer (Data'Length) >= 2**Real'Machine_Mantissa
       then Invalid ("data", "has too many values for this type")
       else (Kind => Ok));
   function Finite_Value (V : Real) return Result
   is (if Ops.Is_Finite (V)
       then (Fault => (Kind => Ok), Value => V)
       else
         (Fault  =>
            No_Value_Error ("the result is not a finite value of the type"),
          others => <>));
   function Midpoint (A, B : Real) return Real
   is (if abs A <= Real'Last * 0.5 and abs B <= Real'Last * 0.5
       then (A + B) * 0.5
       else A * 0.5 + B * 0.5);
   procedure Floor_Product (N, P : Real; J, Hi, Lo : out Real) is
      Bits : constant Positive := (Real'Machine_Mantissa + 1) / 2;
      A    : constant Real := Real'Leading_Part (N, Bits);
      B    : constant Real := Real'Leading_Part (P, Bits);
      C    : constant Real := N - A;
      D    : constant Real := P - B;
      H    : constant Real := N * P;
      F    : constant Real := Real'Floor (H);
   begin
      Lo := ((A * B - H) + A * D + C * B) + C * D;
      if H > F then
         J := F;
         Hi := H - F;
      elsif Lo < 0.0 then
         J := F - 1.0;
         Hi := 1.0;
      else
         J := F;
         Hi := 0.0;
      end if;
   end Floor_Product;
   function Center (Data : Vector) return Real is
      Total, Correction : Sum;
      N                 : constant Real := Real (Data'Length);
      M0                : Real;
   begin
      for X of Data loop
         Add (Total, X);
      end loop;
      M0 := Value (Total) / N;
      for X of Data loop
         Add (Correction, X - M0);
      end loop;
      return M0 + Value (Correction) / N;
   end Center;
end Ricemath_Descriptive_Stats.Numerics;
