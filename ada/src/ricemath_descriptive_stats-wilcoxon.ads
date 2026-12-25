with Ricemath_Descriptive_Stats.Numerics;

generic
   type Real is digits <>;
package Ricemath_Descriptive_Stats.Wilcoxon with
    SPARK_Mode => Off  --  Floating arithmetic is not modeled by proof tools.
is
   package Support is new Ricemath_Descriptive_Stats.Numerics (Real);
   package Types is new Ricemath_Descriptive_Stats.Generic_Types (Real);
   subtype Vector is Support.Vector;
   type Outcome is record
      Fault : Error;
      Value : Types.Test_Result := (Statistic => 0.0, P_Value => 0.0);
   end record;
   --  Upper normal tail P(Z > z) = erfc(z/sqrt 2)/2, unitless.
   function Normal_Sf (Z : Real) return Real;
   --  Wilcoxon signed-rank test of the differences in Data (data units).
   --  Statistic T+ is a sum of ranks; P_Value is unitless in [0,1].
   --  Errors in order: data, scratch (n, exact: r(r+1)/4+1), exact rules
   --  (name method), then No_Value for no ranked value or zero variance.
   --  Scratch is overwritten. Continuity has no effect on Exact.
   function Wilcoxon
     (Data       : Vector;
      Zero       : Zero_Method;
      Alt        : Alternative;
      How        : Method;
      Continuity : Boolean;
      Scratch    : in out Vector) return Outcome;

   --  Mann-Whitney U test of two independent samples (data units).
   --  Statistic U = R_x - m(m+1)/2 (unitless); P_Value is unitless in [0,1].
   --  Errors in order: X, then Y (names x and y, as Rust), Scratch ("scratch",
   --  length m+n; Exact also floor(m n/2)+1), exact rules (name method: no
   --  pooled tie, count of tables within 2**(mantissa-2)), then No_Value for
   --  zero variance. Scratch is overwritten. Continuity has no effect on
   --  Exact.
   function Mann_Whitney
     (X, Y       : Vector;
      Alt        : Alternative;
      How        : Method;
      Continuity : Boolean;
      Scratch    : in out Vector) return Outcome;
end Ricemath_Descriptive_Stats.Wilcoxon;
