with Ricemath_Descriptive_Stats.Numerics;

--  Standardized moments. No sorting, no scratch storage.

generic
   type Real is digits <>;
package Ricemath_Descriptive_Stats.Moments with
    SPARK_Mode => Off  --  Floating arithmetic is not modeled by proof tools.
is
   package Support is new Ricemath_Descriptive_Stats.Numerics (Real);
   subtype Vector is Support.Vector;
   subtype Result is Support.Result;
   --  Skewness g1=m3/m2^(3/2), unitless; Corrected multiplies by
   --  sqrt(n(n-1))/(n-2). Needs 1 value (Corrected: 3). Invalid data, then
   --  No_Value for zero spread or a nonfinite result.
   function Skewness (Data : Vector; Mode : Bias) return Result;
   --  Excess kurtosis g2=m4/m2^2-3, unitless; Corrected uses
   --  ((n+1)g2+6)(n-1)/((n-2)(n-3)). Needs 1 value (Corrected: 4).
   --  Same errors as Skewness.
   function Kurtosis (Data : Vector; Mode : Bias) return Result;
end Ricemath_Descriptive_Stats.Moments;
