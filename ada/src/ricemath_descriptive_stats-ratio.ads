--  Honest limits for the ratio of two sample means (Fieller's method).

generic
   type Real is digits <>;
package Ricemath_Descriptive_Stats.Ratio with
    SPARK_Mode => Off  --  Floating arithmetic is not modeled by proof tools.
is
   type Vector is array (Positive range <>) of Real;
   type Variances is (Pooled, Welch);
   --  The shape of the set of ratios that the t test does not refuse.
   --  Failed: the Fault says why and no number is given.
   type Ratio_Kind is (Failed, Bounded, Outside, At_Most, At_Least, Unlimited);
   --  Ratio, DF and T_Quantile have no unit. A limit that does not exist has
   --  no component: Kind says which limits there are.
   --  Bounded: every r with Lower <= r <= Upper.
   --  Outside: every r with r <= Lower and every r with r >= Upper.
   --  At_Most: every r with r <= At_Most_Value. At_Least: every r with
   --  r >= At_Least_Value. Unlimited: every ratio is accepted.
   type Result (Kind : Ratio_Kind := Failed) is record
      Fault      : Error;
      Ratio      : Real := 0.0;
      DF         : Real := 0.0;
      T_Quantile : Real := 0.0;
      case Kind is
         when Bounded | Outside =>
            Lower : Real := 0.0;
            Upper : Real := 0.0;

         when At_Most =>
            At_Most_Value : Real := 0.0;

         when At_Least =>
            At_Least_Value : Real := 0.0;

         when Unlimited | Failed =>
            null;
      end case;
   end record;
   --  mean(x)/mean(y); the limits are the r for which the t test of
   --  mean(x) - r mean(y) = 0 is not refused at Confidence (above 0, below 1).
   --  Invalid x, y (at least 2 finite values), confidence; No_Value when the
   --  mean of y is zero.
   function Ratio_Of_Means
     (X, Y : Vector; Variance : Variances; Confidence : Real) return Result;
   --  The same from mean, standard deviation (divisor n - 1) and count.
   function Ratio_Of_Means_From_Summary
     (Mean1      : Real;
      SD1        : Real;
      N1         : Natural;
      Mean2      : Real;
      SD2        : Real;
      N2         : Natural;
      Variance   : Variances;
      Confidence : Real) return Result;
   --  Paired samples of equal length, df = n - 1.
   function Ratio_Of_Means_Paired
     (X, Y : Vector; Confidence : Real) return Result;
end Ricemath_Descriptive_Stats.Ratio;
