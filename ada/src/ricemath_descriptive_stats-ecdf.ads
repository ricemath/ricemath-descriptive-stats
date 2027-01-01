with Ricemath_Descriptive_Stats.Numerics;

generic
   type Real is digits <>;
package Ricemath_Descriptive_Stats.Ecdf with
    SPARK_Mode => Off  --  Floating arithmetic is not modeled by proof tools.
is
   package Support is new Ricemath_Descriptive_Stats.Numerics (Real);
   package Types is new Ricemath_Descriptive_Stats.Generic_Types (Real);
   subtype Vector is Support.Vector;
   type Outcome is record
      Fault : Error;
      Value : Types.Test_Result := (Statistic => 0.0, P_Value => 0.0);
   end record;
   --  Upper tail of the Kolmogorov limit law, unitless, X at least 0.
   --  Error: Invalid_Input names x when X is negative or not finite.
   function Kolmogorov_Sf (X : Real) return Support.Result;
   --  Upper tail of the Kuiper limit law, unitless. Same range as above.
   function Kuiper_Sf (X : Real) return Support.Result;
   --  Scratch length for Ks_One_Sample with Exact: 3 (2 n - 1)^2 values.
   function Ks_One_Sample_Work_Len (N : Natural) return Natural;
   --  Exact P(D_n >= D) for N values, unitless. D >= 1 gives 0.
   --  Errors in order: n (zero or too large), d, scratch (too short).
   function Kolmogorov_Exact_Sf
     (N : Natural; D : Real; Scratch : in out Vector) return Support.Result;
   --  Kolmogorov-Smirnov test of CDF values (each in 0 .. 1). The values
   --  are sorted in place. Scratch is used by Exact only.
   --  Errors: cdf_values (empty, not finite, outside 0 .. 1), scratch.
   function Ks_One_Sample
     (Cdf_Values : in out Vector; How : Method; Scratch : in out Vector)
      return Outcome;
   --  Kuiper test of CDF values. The values are sorted in place.
   function Kuiper_One_Sample (Cdf_Values : in out Vector) return Outcome;
   --  Kolmogorov-Smirnov test of two samples (data units). Scratch holds
   --  sorted copies: Length (X) + Length (Y) values, plus Length (Y) + 1
   --  for Exact. Exact needs no pooled ties. Errors in order: x, y, scratch,
   --  then method (exact counts too large, pooled ties).
   function Ks_Two_Sample
     (X, Y : Vector; How : Method; Scratch : in out Vector) return Outcome;
   --  Kuiper test of two samples. Scratch: Length (X) + Length (Y) values.
   function Kuiper_Two_Sample
     (X, Y : Vector; Scratch : in out Vector) return Outcome;
   type Sizes is array (Positive range <>) of Natural;
   type Ad_K_Result is record
      Fault                              : Error;
      Statistic, Mean, Variance, P_Value : Real := 0.0;
   end record;
   function Anderson_Darling_Sf
     (X : Real; Copies : Natural) return Support.Result;
   function Anderson_Darling_Sf_At
     (X : Real; Copies : Natural; C : Real) return Support.Result;
   --  Strictly interior CDF values, sorted in place.
   function Anderson_Darling_One_Sample
     (Cdf_Values : in out Vector) return Outcome;
   --  Data preserved, scratch at least 2N; approximate tail with ties.
   function Anderson_Darling_K_Sample
     (Data : Vector; Group_Sizes : Sizes; Scratch : in out Vector)
      return Ad_K_Result;
end Ricemath_Descriptive_Stats.Ecdf;
