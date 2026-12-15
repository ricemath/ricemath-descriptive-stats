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
   function Check_Data (Data : Vector; Minimum : Natural) return Error;
   function Finite_Value (V : Real) return Result;
   function Midpoint (A, B : Real) return Real;
   --  Center = sum(x)/n + sum(x-sum(x)/n)/n, in data units.
   --  Caller checks finite nonempty data and exact length first.
   function Center (Data : Vector) return Real;
end Ricemath_Descriptive_Stats.Numerics;
