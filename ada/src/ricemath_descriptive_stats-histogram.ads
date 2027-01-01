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
   --  Bin counts. Counts have no unit.
   type Count_Vector is array (Positive range <>) of Natural;
   --  Counts of data in the bins of strictly increasing Edges (the last bin
   --  includes its upper edge). Inside is the number of values inside.
   --  Errors: data, edges, then counts (too short). Counts is overwritten.
   procedure Histogram_Counts
     (Data, Edges : Vector;
      Counts      : in out Count_Vector;
      Inside      : out Natural;
      Fault       : out Error);
   --  Counts / (Inside * width), in 1 per unit of the data. Same errors,
   --  then density too short, then No_Value when no value is inside.
   procedure Histogram_Density
     (Data, Edges : Vector;
      Counts      : in out Count_Vector;
      Density     : in out Vector;
      Fault       : out Error);
   --  Counts for Bins equal bins from Lo to Hi. Errors: data, lo, hi, bins,
   --  then counts (too short).
   procedure Histogram_Equal_Counts
     (Data   : Vector;
      Lo, Hi : Real;
      Bins   : Natural;
      Counts : in out Count_Vector;
      Inside : out Natural;
      Fault  : out Error);
   --  Density for equal bins, in 1 per unit of the data. Same errors, then
   --  density too short, then No_Value when no value is inside.
   procedure Histogram_Equal_Density
     (Data    : Vector;
      Lo, Hi  : Real;
      Bins    : Natural;
      Counts  : in out Count_Vector;
      Density : in out Vector;
      Fault   : out Error);
   --  Sums of Weights per bin, in the unit of the weights; Total is the
   --  weight inside. Errors: data, weights (length, nonnegative), edges,
   --  then sums (too short).
   procedure Histogram_Weighted
     (Data, Weights, Edges : Vector;
      Sums                 : in out Vector;
      Total                : out Real;
      Fault                : out Error);
   --  Weighted density, in 1 per unit of the data. Same errors, then
   --  No_Value when the weight inside is not positive.
   procedure Histogram_Weighted_Density
     (Data, Weights, Edges : Vector;
      Density              : in out Vector;
      Fault                : out Error);
   --  Gaussian kernel density at X, in 1 per unit of the data.
   --  Errors: data, bandwidth (finite, above 0), then x (finite).
   function Kde_Gaussian (Data : Vector; Bandwidth, X : Real) return Result;
   --  Gaussian kernel distribution function at X, unitless, in [0,1].
   --  Same errors.
   function Kde_Gaussian_Cdf
     (Data : Vector; Bandwidth, X : Real) return Result;
   --  The Ada state owns its fixed-size edge and count arrays.
   type Running_Histogram (Edge_Count : Natural) is record
      Edges        : Vector (1 .. Edge_Count);
      Counts       : Count_Vector (2 .. Edge_Count) := [others => 0];
      Below, Above : Natural := 0;
   end record;
   --  Clears counts only after validating finite, strictly increasing edges.
   procedure Create
     (State  : in out Running_Histogram;
      Edges  : Vector;
      Counts : in out Count_Vector;
      Fault  : out Error);
   type Interval_Result is record
      Fault        : Error;
      Lower, Upper : Real := 0.0;
   end record;
   --  Strict input validates all values first.
   --  Skipping reports nonfinite values.
   procedure Push_Slice
     (State : in out Running_Histogram; Data : Vector; Fault : out Error);
   procedure Push_Slice_Skipping
     (State   : in out Running_Histogram;
      Data    : Vector;
      Skipped : out Natural;
      Fault   : out Error);
   procedure Merge
     (State : in out Running_Histogram;
      Other : Running_Histogram;
      Fault : out Error);
   function Quantile_Bins
     (State : Running_Histogram; Q : Real) return Interval_Result;

   --  Capacity = 2 * bins + 5, with at least one bin per sign.
   --  Five counters track zero and values outside the logarithmic range.
   type Running_Sketch (Capacity : Positive) is record
      Alpha, Min_Abs, Log_Gamma : Real := 0.0;
      Counts                    : Count_Vector (1 .. Capacity) :=
        [others => 0];
   end record;
   type Sketch_Result is record
      Fault       : Error;
      Value       : Real := 0.0;
      Bound_Holds : Boolean := False;
   end record;
   procedure Create
     (State                   : in out Running_Sketch;
      Relative_Error, Min_Abs : Real;
      Fault                   : out Error);
   procedure Push_Slice
     (State : in out Running_Sketch; Data : Vector; Fault : out Error);
   procedure Push_Slice_Skipping
     (State   : in out Running_Sketch;
      Data    : Vector;
      Skipped : out Natural;
      Fault   : out Error);
   procedure Merge
     (State : in out Running_Sketch;
      Other : Running_Sketch;
      Fault : out Error);
   function Quantile (State : Running_Sketch; Q : Real) return Sketch_Result;
end Ricemath_Descriptive_Stats.Histogram;
