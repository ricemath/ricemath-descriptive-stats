with Ricemath_Descriptive_Stats.Numerics;

--  Running statistics for values that arrive one at a time, in fixed memory.
--  Each type has Push for one value (or pair) and Merge to join two parts that
--  were collected apart. A mean, minimum, maximum and standard deviation are
--  in data units; a variance is in squared units; a skewness, a kurtosis and
--  a correlation have no unit. Every pushed value must be finite. The count
--  stays below 2**Real'Machine_Mantissa. A failed Push leaves the state as it
--  was. An empty state is the identity of Merge.

generic
   type Real is digits <>;
package Ricemath_Descriptive_Stats.Streaming with
    SPARK_Mode => Off  --  Floating arithmetic is not modeled by proof tools.
is
   package Support is new Ricemath_Descriptive_Stats.Numerics (Real);
   subtype Result is Support.Result;
   subtype Vector is Support.Vector;
   subtype Count is Long_Long_Integer range 0 .. Long_Long_Integer'Last;

   --  Count, mean, minimum, maximum and the central sums M2, M3, M4.
   type Running_Moments is record
      N        : Count := 0;
      Mean     : Real := 0.0;
      Low      : Real := 0.0;
      M2       : Real := 0.0;
      M3       : Real := 0.0;
      M4       : Real := 0.0;
      Smallest : Real := 0.0;
      Largest  : Real := 0.0;
   end record;

   --  Adds one value. Invalid_Input (x) for NaN or infinity; Invalid_Input
   --  (data) when the count passes the exact limit of the type.
   procedure Push (S : in out Running_Moments; X : Real; Fault : out Error);
   --  Adds every value in order; all are checked first, as Push.
   procedure Push_Slice
     (S : in out Running_Moments; Xs : Vector; Fault : out Error);
   --  Joins Other into S. Invalid_Input (data) at the count limit.
   procedure Merge
     (S : in out Running_Moments; Other : Running_Moments; Fault : out Error);
   function Size (S : Running_Moments) return Count
   is (S.N);
   --  Invalid_Input for an empty state.
   function Mean (S : Running_Moments) return Result;
   --  Divisor n - 1; Invalid_Input for fewer than two values.
   function Variance (S : Running_Moments) return Result;
   --  Divisor n; Invalid_Input for an empty state.
   function Variance_Population (S : Running_Moments) return Result;
   --  Square root of Variance.
   function Standard_Deviation (S : Running_Moments) return Result;
   --  Type A standard uncertainty of the mean, sqrt (variance / n).
   function Standard_Error (S : Running_Moments) return Result;
   --  As Moments.Skewness: needs 1 value (Corrected: 3); No_Value for zero
   --  spread.
   function Skewness (S : Running_Moments; Mode : Bias) return Result;
   --  As Moments.Kurtosis: needs 1 value (Corrected: 4); No_Value for zero
   --  spread.
   function Kurtosis (S : Running_Moments; Mode : Bias) return Result;
   --  Invalid_Input for an empty state.
   function Minimum (S : Running_Moments) return Result;
   function Maximum (S : Running_Moments) return Result;
   procedure Reset (S : out Running_Moments);

   --  Weighted mean and weighted variance for weights above zero.
   type Running_Weighted is record
      N            : Count := 0;
      Sum_Weights  : Real := 0.0;
      Sum_Weights2 : Real := 0.0;
      Mean         : Real := 0.0;
      M2           : Real := 0.0;
   end record;

   --  Invalid_Input (x) for a nonfinite x; Invalid_Input (w) unless w is
   --  finite and above zero; No_Value when the sum of weights is not finite.
   procedure Push
     (S : in out Running_Weighted; X, W : Real; Fault : out Error);
   procedure Merge
     (S     : in out Running_Weighted;
      Other : Running_Weighted;
      Fault : out Error);
   function Size (S : Running_Weighted) return Count
   is (S.N);
   function Sum_Of_Weights (S : Running_Weighted) return Real
   is (S.Sum_Weights);
   function Mean (S : Running_Weighted) return Result;
   --  Sum(w (x-m)^2)/Sum(w), in squared data units.
   function Variance (S : Running_Weighted) return Result;
   procedure Reset (S : out Running_Weighted);
   --  Adds pairs in order; stops at the first error, keeping earlier pairs.
   procedure Push_Slice
     (S : in out Running_Weighted; Xs, Weights : Vector; Fault : out Error);


   --  Covariance, correlation and the least-squares line of y on x.
   type Running_Covariance is record
      N   : Count := 0;
      Mx  : Real := 0.0;
      My  : Real := 0.0;
      Sxx : Real := 0.0;
      Syy : Real := 0.0;
      Sxy : Real := 0.0;
   end record;

   --  Invalid_Input (x or y) for a nonfinite value.
   procedure Push
     (S : in out Running_Covariance; X, Y : Real; Fault : out Error);
   procedure Merge
     (S     : in out Running_Covariance;
      Other : Running_Covariance;
      Fault : out Error);
   function Size (S : Running_Covariance) return Count
   is (S.N);
   --  Divisor n - 1, in units of x times units of y; needs two pairs.
   function Covariance (S : Running_Covariance) return Result;
   --  Pearson correlation in [-1, 1]; No_Value when x or y is constant.
   function Correlation (S : Running_Covariance) return Result;
   --  Units of y per unit of x; No_Value when x is constant.
   function Slope (S : Running_Covariance) return Result;
   function Intercept (S : Running_Covariance) return Result;
   procedure Reset (S : out Running_Covariance);
   procedure Push_Slice
     (S : in out Running_Covariance; Xs, Ys : Vector; Fault : out Error);

   --  Exponentially weighted mean and variance with factor Alpha.
   type Exponential_Moments is record
      Alpha : Real := 1.0;
      N     : Count := 0;
      Mean  : Real := 0.0;
      Var   : Real := 0.0;
   end record;

   --  Invalid_Input (alpha) unless 0 < alpha <= 1 (finite).
   procedure Create
     (S : out Exponential_Moments; Alpha : Real; Fault : out Error);
   --  Invalid_Input (x) for a nonfinite value.
   procedure Push
     (S : in out Exponential_Moments; X : Real; Fault : out Error);
   function Size (S : Exponential_Moments) return Count
   is (S.N);
   function Mean (S : Exponential_Moments) return Result;
   function Variance (S : Exponential_Moments) return Result;
   function Standard_Deviation (S : Exponential_Moments) return Result;
   procedure Push_Slice
     (S : in out Exponential_Moments; Xs : Vector; Fault : out Error);
   --  Empties the state and keeps Alpha.
   procedure Reset (S : in out Exponential_Moments);
end Ricemath_Descriptive_Stats.Streaming;
