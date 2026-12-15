--  Shared data checks and numerical parts for order and moments.

generic
   type Real is digits <>;
package Ricemath_Descriptive_Stats.Numerics with
    SPARK_Mode => Off  --  Floating arithmetic is not modeled by proof tools.
is
   type Vector is array (Positive range <>) of Real;
   type Result is record
      Fault : Error;
      Value : Real := 0.0;
   end record;
   --  Length, finite values, then exact count; failures name data.
   function Check_Data (Data : Vector; Minimum : Natural) return Error;
   --  Keep finite V; otherwise return No_Value with the Rust result text.
   function Finite_Value (V : Real) return Result;
   --  (A+B)/2, or A/2+B/2 to prevent overflow; caller checks finite A, B.
   function Midpoint (A, B : Real) return Real;
   --  Center = sum(x)/n + sum(x-sum(x)/n)/n, in data units.
   --  Caller checks finite nonempty data and exact length first.
   function Center (Data : Vector) return Real;
end Ricemath_Descriptive_Stats.Numerics;
