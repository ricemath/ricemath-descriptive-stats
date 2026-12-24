with Ricemath_Descriptive_Stats.Numerics;

--  Weighted mean and weighted variances. No sorting, no scratch storage.

generic
   type Real is digits <>;
package Ricemath_Descriptive_Stats.Weighted with
    SPARK_Mode => Off  --  Floating arithmetic is not modeled by proof tools.
is
   package Support is new Ricemath_Descriptive_Stats.Numerics (Real);
   subtype Vector is Support.Vector;
   subtype Result is Support.Result;
   --  Sum(w x)/Sum(w) with a second correcting pass, in data units.
   --  Invalid data, then weights (same length, finite, nonnegative, positive
   --  sum). No_Value for a nonfinite result. Zero weights are allowed.
   function Weighted_Mean (Data, Weights : Vector) return Result;
   --  Sum(w (x-m)^2)/Sum(w), in squared data units. Same errors.
   function Weighted_Variance (Data, Weights : Vector) return Result;
   --  Sum(w (x-m)^2)/(W-1) for frequency weights, W=Sum(w); squared data
   --  units. Same errors; No_Value when W is at most one.
   function Weighted_Variance_Frequency (Data, Weights : Vector) return Result;
   --  Sum(w (x-m)^2)/(W-Sum(w^2)/W) for reliability weights; squared data
   --  units. Same errors; No_Value when the denominator is not positive.
   function Weighted_Variance_Reliability
     (Data, Weights : Vector) return Result;
end Ricemath_Descriptive_Stats.Weighted;
