with Ricemath_Descriptive_Stats;
with Ricemath_Descriptive_Stats.Correlation;
with Ricemath_Descriptive_Stats.Order;

package body Doc_Example is
   use Ricemath_Descriptive_Stats;
   package Corr is new Ricemath_Descriptive_Stats.Correlation (Long_Float);
   package Ord is new Ricemath_Descriptive_Stats.Order (Long_Float);

   LF : constant Character := Character'Val (10);

   --  Four decimals of a value in [0, 10), without an exponent.
   function Fixed (V : Long_Float) return String is
      Scaled      : constant Natural :=
        Natural (Long_Float'Rounding (V * 1.0E4));
      Digits_Text : constant String := Natural'Image (Scaled + 100_000);
   begin
      return
        Digits_Text (Digits_Text'Last - 4)
        & "."
        & Digits_Text (Digits_Text'Last - 3 .. Digits_Text'Last);
   end Fixed;

   function Output return String is
      X     : constant Corr.Vector := [1.0, 2.0, 3.0, 4.0, 5.0, 6.0];
      Y     : constant Corr.Vector := [2.0, 1.0, 4.0, 3.0, 7.0, 5.0];
      Data  : Ord.Vector := [9.0, 1.0, 5.0, 3.0, 7.0];
      Empty : Ord.Vector (1 .. 0);
      Test  : constant Corr.Result := Corr.Pearson_Test (X, Y, Two_Sided);
      Mid   : constant Ord.Result := Ord.Median (Data);
      Bad   : constant Ord.Result := Ord.Median (Empty);
   begin
      return
        "median="
        & Fixed (Mid.Value)
        & LF
        & "r="
        & Fixed (Test.Statistic)
        & " p="
        & Fixed (Test.P_Value)
        & LF
        & "error: "
        & Display (Bad.Fault)
        & LF;
   end Output;
end Doc_Example;
