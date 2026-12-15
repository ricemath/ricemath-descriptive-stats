with Ricemath_Descriptive_Stats.Numerics;

generic
   type Real is digits <>;
package Ricemath_Descriptive_Stats.Order with
    SPARK_Mode => Off  --  Floating arithmetic is not modeled by proof tools.
is
   package Support is new Ricemath_Descriptive_Stats.Numerics (Real);
   subtype Vector is Support.Vector;
   subtype Result is Support.Result;
   type Positions is array (Positive range <>) of Natural;
   --  Ascending IEEE total order, in place, in data units (-0 before +0).
   --  Invalid_Input data for nonfinite values or an inexact length.
   procedure Sort_Values (Data : in out Vector; Fault : out Error);
   --  Middle sorted value, or midpoint of middle pair, in data units.
   --  Sorts in place. Same errors as Sort_Values; empty data is invalid.
   function Median (Data : in out Vector) return Result;
   --  Unitless ranks: average=(first+last)/2, min, max, dense, ordinal.
   --  Equal values tie, in input order. Work holds zero-based positions.
   --  Checks data (nonempty), Work ("order"), then Out_Data ("out").
   --  Short buffers are invalid. Only the first n slots are written.
   procedure Rank
     (Data     : Vector;
      Method   : Tie_Method;
      Work     : in out Positions;
      Out_Data : in out Vector;
      Fault    : out Error);
end Ricemath_Descriptive_Stats.Order;
