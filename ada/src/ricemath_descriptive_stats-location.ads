with Ricemath_Descriptive_Stats.Order;

generic
   type Real is digits <>;
package Ricemath_Descriptive_Stats.Location with
    SPARK_Mode => Off  --  Floating arithmetic is not modeled by proof tools.
is
   package Order_Ops is new Ricemath_Descriptive_Stats.Order (Real);
   package Support renames Order_Ops.Support;
   subtype Vector is Support.Vector;
   subtype Result is Support.Result;
   --  Mean of x(k+1)..x(n-k), k=floor(n*proportion), in data units.
   --  Sorts in place. Invalid data, then proportion outside [0,1/2).
   --  No_Value for a nonfinite result. Uses a scaled corrected mean.
   function Trimmed_Mean
     (Data : in out Vector; Proportion : Real) return Result;
   --  Replace the k end values by the nearest retained value; mean in data
   --  units. Sorts in place. Same errors and exact cut as Trimmed_Mean.
   function Winsorized_Mean
     (Data : in out Vector; Proportion : Real) return Result;
   --  Median of Walsh midpoints (x_i+x_j)/2, i<=j, in data units.
   --  Checks data, count overflow, then scratch length. Writes and sorts
   --  n(n+1)/2 scratch slots. Surplus scratch and data stay unchanged.
   function Hodges_Lehmann
     (Data : Vector; Scratch : in out Vector) return Result;
   --  Median of all differences x(i)-y(j), in data units; positive when x
   --  lies above y. Checks x, y, count overflow and exactness, then scratch.
   --  Writes and sorts x*y scratch slots. No_Value for an overflow.
   function Hodges_Lehmann_Shift
     (X, Y : Vector; Scratch : in out Vector) return Result;
end Ricemath_Descriptive_Stats.Location;
