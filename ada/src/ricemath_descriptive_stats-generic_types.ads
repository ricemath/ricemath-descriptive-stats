--  The result type of a test, generic over the float type.

generic
   type Real is digits <>;
package Ricemath_Descriptive_Stats.Generic_Types with
    SPARK_Mode => Off  --  Real arithmetic: the proof tools do not model it.
is
   type Test_Result is record
      Statistic : Real;
      P_Value   : Real;
   end record;
end Ricemath_Descriptive_Stats.Generic_Types;
