with Ada.Numerics.Long_Elementary_Functions;
with Ricemath_Descriptive_Stats.Hypothesis;
with Ricemath_Descriptive_Stats.Float_Ops;

package body Ricemath_Descriptive_Stats.Regression is
   package Math renames Ada.Numerics.Long_Elementary_Functions;
   package H is new Ricemath_Descriptive_Stats.Hypothesis (Real);
   package Ops is new Ricemath_Descriptive_Stats.Float_Ops (Real);
   subtype Wide is Long_Float;

   function Fit_Core (X, Y, W : Vector; Origin : Boolean) return Linear_Result;
   function Fit_Core (X, Y, W : Vector; Origin : Boolean) return Linear_Result is
      R : Linear_Result;
      Sw, Mx, My, Xx, Xy, Yy, Rss : Wide := 0.0;
      Wi, Dx, Dy, B, A, V, Se, T : Wide;
      N : Natural := 0;
   begin
      R.Fault := Support.Check_Data (X, (if Origin then 2 else 3));
      if R.Fault.Kind /= Ok then
         R.Fault := Invalid ("x", "needs enough finite values");
         return R;
      end if;
      if YLength
