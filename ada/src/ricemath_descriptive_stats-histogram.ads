with Ricemath_Descriptive_Stats.Quantile;

--  Bin-width rules and kernel bandwidths. Widths use the unit of the data.

generic
   type Real is digits <>;
package Ricemath_Descriptive_Stats.Histogram with
    SPARK_Mode => Off  --  Floating arithmetic is not modeled by proof tools.
is
   package Quantile_Ops is new Ricemath_Descriptive_Stats.Quantile (Real);
   package Support renames Quantile_Ops.Support;
   subtype Vector is Support.Vector;
   subtype Result is Support.Result;
   --  (max-min)/k with k=ceil(log2 n)+1, in data units. Data is kept.
   --  Invalid data (1 value), then No_Value for constant data.
   function Bin_Width_Sturges (Data : Vector) return Result;
   --  (24 sqrt(pi))^(1/3) s n^(-1/3), s with divisor n-1, in data units.
   --  Invalid data (2 values), then No_Value for constant data.
   function Bin_Width_Scott (Data : Vector) return Result;
   --  2 IQR n^(-1/3), IQR of type 7, in data units. Sorts Data in place.
   --  Invalid data (2 values), then No_Value when the IQR is 0.
   function Bin_Width_Freedman_Diaconis (Data : in out Vector) return Result;
   --  h = s n^(-1/5), in data units. Same errors as Bin_Width_Scott.
   function Bandwidth_Scott (Data : Vector) return Result;
   --  h = (4/3)^(1/5) s n^(-1/5), in data units. Same errors.
   function Bandwidth_Silverman (Data : Vector) return Result;
end Ricemath_Descriptive_Stats.Histogram;
