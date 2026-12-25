--  Censored data: product-limit estimate, log-rank test, generalized Kendall.
with Ricemath_Descriptive_Stats.Numerics;

generic
   type Real is digits <>;
package Ricemath_Descriptive_Stats.Censored with
    SPARK_Mode => Off  --  Floating arithmetic is not modeled by proof tools.
is
   package Support is new Ricemath_Descriptive_Stats.Numerics (Real);
   subtype Vector is Support.Vector;
   type Flags is array (Positive range <>) of Boolean;
   --  Zero-based or one-based work slots: only the first m+n are written.
   type Order_Array is array (Positive range <>) of Natural;
   --  Right: a limit is a lower bound. Left: a limit is an upper bound.
   type Censoring is (Right, Left);
   type Weight is (Logrank, Gehan);

   type Step_Result is record
      Fault                       : Error;
      Steps                       : Natural := 0;
      Below_First                 : Real := 0.0;
      Below_First_Variance        : Real := 0.0;
   end record;
   type Value_Result is record
      Fault : Error;
      Value : Real := 0.0;
   end record;
   type Mean_Result is record
      Fault      : Error;
      Mean       : Real := 0.0;
      Variance   : Real := 0.0;
      Restricted : Boolean := False;
   end record;
   type Interval_Result is record
      Fault     : Error;
      Low, High : Real := 0.0;
   end record;
   type Logrank_Result is record
      Fault                                 : Error;
      Score, Variance, Statistic, P_Value   : Real := 0.0;
   end record;
   type Kendall_Result is record
      Fault                                        : Error;
      Tau, Score, Variance, Statistic, P_Value     : Real := 0.0;
   end record;

   --  Product-limit estimate. Values and Detected have equal length (detected
   --  True = exact value). Order needs n slots, Out_Values, Out_Cdf and
   --  Out_Variance need one slot per step (at most n). Out_Cdf is the
   --  unitless distribution estimate; Out_Variance is its Greenwood variance
   --  (unitless). Errors in order: values, detected, order, then No_Value for
   --  no detected value, then out_values, out_cdf, out_variance.
   function Kaplan_Meier
     (Values       : Vector;
      Detected     : Flags;
      Kind         : Censoring;
      Order        : in out Order_Array;
      Out_Values   : in out Vector;
      Out_Cdf      : in out Vector;
      Out_Variance : in out Vector) return Step_Result;

   --  Estimate at T from the steps of Kaplan_Meier (unitless, in [0,1]).
   --  Below_First is returned for T before the first step.
   function Kaplan_Meier_At
     (T : Real; Steps_Values, Steps_Cdf : Vector; Below_First : Real)
      return Value_Result;

   --  Smallest step value with estimate at least P (data units), 0<P<1.
   --  No_Value when P is not reached by the steps.
   function Kaplan_Meier_Quantile
     (P : Real; Steps_Values, Steps_Cdf : Vector; Below_First : Real)
      return Value_Result;

   --  Mean of the product-limit estimate (data units) and its variance.
   --  Restricted is True when the last estimate is above zero.
   function Kaplan_Meier_Mean
     (Values   : Vector;
      Detected : Flags;
      Kind     : Censoring;
      Order    : in out Order_Array) return Mean_Result;

   --  Log-log confidence interval of an estimate Cdf with variance Variance
   --  at confidence Level in (0,1). No_Value when the estimate is 0 or 1.
   function Kaplan_Meier_Interval
     (Cdf, Variance : Real; Kind : Censoring; Level : Real)
      return Interval_Result;

   --  Two-sample log-rank (or Gehan) test; Order needs m+n slots.
   --  Score and Variance are unitless; Statistic is z; P_Value in [0,1].
   function Logrank_Test
     (X, Y                 : Vector;
      X_Detected, Y_Detected : Flags;
      Kind                 : Censoring;
      How                  : Weight;
      Alt                  : Alternative;
      Order                : in out Order_Array) return Logrank_Result;

   --  Generalized Kendall tau for two samples with limits (at least 3 pairs).
   function Generalized_Kendall
     (X, Y                   : Vector;
      X_Detected, Y_Detected : Flags;
      X_Kind, Y_Kind         : Censoring;
      Alt                    : Alternative) return Kendall_Result;
end Ricemath_Descriptive_Stats.Censored;
