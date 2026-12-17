with Ricemath_Descriptive_Stats.Order;

generic
   type Real is digits <>;
package Ricemath_Descriptive_Stats.Scale with
    SPARK_Mode => Off  --  Floating arithmetic is not modeled by proof tools.
is
   package Order_Ops is new Ricemath_Descriptive_Stats.Order (Real);
   package Support renames Order_Ops.Support;
   subtype Vector is Support.Vector;
   subtype Result is Support.Result;
   --  Median of |x(i)-median(x)|, in data units. Sorts Data in place.
   --  Invalid data (at least 1 value), then scratch shorter than n.
   function Mad (Data : in out Vector; Scratch : in out Vector) return Result;
   --  Mad times 1/Phi^-1(3/4), multiplied as Long_Float, rounded once.
   --  Same errors as Mad. No_Value for a nonfinite result.
   function Mad_Normal
     (Data : in out Vector; Scratch : in out Vector) return Result;
   --  Sn = c * lomed_i himed_j |x(i)-x(j)|, in data units. Data is kept.
   --  Invalid data (at least 2 values), then scratch shorter than 2n.
   function Sn (Data : Vector; Scratch : in out Vector) return Result;
   --  Qn = c * k-th smallest |x(i)-x(j)|, i<j, h=n/2+1, k=h(h-1)/2.
   --  Invalid data (at least 2 values), then scratch shorter than n(n-1)/2.
   function Qn (Data : Vector; Scratch : in out Vector) return Result;
end Ricemath_Descriptive_Stats.Scale;
