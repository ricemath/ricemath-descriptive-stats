with Ricemath_Descriptive_Stats.Order;

generic
   type Real is digits <>;
package Ricemath_Descriptive_Stats.Quantile with
    SPARK_Mode => Off  --  Floating arithmetic is not modeled by proof tools.
is
   package Order_Ops is new Ricemath_Descriptive_Stats.Order (Real);
   package Support renames Order_Ops.Support;
   subtype Vector is Support.Vector;
   subtype Result is Support.Result;
   --  Q(p) = (1-g) x(j) + g x(j+1), j = floor(n p + m), in data units.
   --  Types 1 to 3 use the exact product n p. Sorts Data in place.
   --  Invalid data, then p outside [0,1]. Data stays unchanged on error.
   function Quantile
     (Data : in out Vector; P : Real; Kind : Quantile_Type) return Result;
   --  Same Q(p) for ascending data; the slice is not changed.
   --  Invalid data (also unsorted), then p outside [0,1].
   function Quantile_Sorted
     (Sorted : Vector; P : Real; Kind : Quantile_Type) return Result;
   --  Q(3/4) - Q(1/4) of the type, in data units. Sorts in place.
   --  Invalid data. No_Value when the range is above the type range.
   function Iqr (Data : in out Vector; Kind : Quantile_Type) return Result;
   --  Inverted weighted CDF: first positive-weight value with cumulative
   --  weight at least p W, in data units. Sorts Data and Weights together.
   --  Invalid data, then weights (same length, finite, nonnegative, positive
   --  sum), then p. Both inputs stay unchanged on error.
   function Weighted_Quantile
     (Data, Weights : in out Vector; P : Real) return Result;
   --  Same quantile for ascending data; the slices are not changed.
   --  Errors as Weighted_Quantile, data also when not sorted.
   function Weighted_Quantile_Sorted
     (Sorted, Weights : Vector; P : Real) return Result;
   --  Weighted_Quantile with p = 1/2, without averaging. Same errors.
   function Weighted_Median (Data, Weights : in out Vector) return Result;
end Ricemath_Descriptive_Stats.Quantile;
