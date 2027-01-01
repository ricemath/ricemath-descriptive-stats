--  Student t tests, effect sizes, one-way ANOVA, the F test and Bartlett test.
--  The arithmetic runs in Long_Float and each value is rounded to Real once.
--  Groups are one flat array of values and an array of group sizes.
--  Units: statistics, degrees of freedom, p-values and effect sizes have no
--  unit; sums of squares have the squared unit of the data; an estimate and
--  its interval have the unit of the data.

generic
   type Real is digits <>;
package Ricemath_Descriptive_Stats.Hypothesis with
    SPARK_Mode => Off  --  Floating arithmetic is not modeled by proof tools.
is
   type Vector is array (Positive range <>) of Real;
   type Sizes is array (Positive range <>) of Natural;
   type Variances is (Pooled, Welch);

   type T_Result is record
      Fault          : Error;
      Statistic      : Real := 0.0;
      DF             : Real := 0.0;
      P_Two_Sided    : Real := 0.0;
      P_Less         : Real := 0.0;
      P_Greater      : Real := 0.0;
      Estimate       : Real := 0.0;
      Standard_Error : Real := 0.0;
      CI_Low         : Real := 0.0;
      CI_High        : Real := 0.0;
   end record;

   type Value_Result is record
      Fault : Error;
      Value : Real := 0.0;
   end record;

   type Anova_Result is record
      Fault         : Error;
      SS_Between    : Real := 0.0;
      SS_Within     : Real := 0.0;
      SS_Total      : Real := 0.0;
      DF_Between    : Real := 0.0;
      DF_Within     : Real := 0.0;
      MS_Between    : Real := 0.0;
      MS_Within     : Real := 0.0;
      F             : Real := 0.0;
      P_Value       : Real := 0.0;
      Eta_Squared   : Real := 0.0;
      Omega_Squared : Real := 0.0;
   end record;

   type F_Result is record
      Fault       : Error;
      Statistic   : Real := 0.0;
      DF1         : Real := 0.0;
      DF2         : Real := 0.0;
      P_Less      : Real := 0.0;
      P_Greater   : Real := 0.0;
      P_Two_Sided : Real := 0.0;
   end record;

   type Bartlett_Result is record
      Fault     : Error;
      Statistic : Real := 0.0;
      DF        : Real := 0.0;
      P_Value   : Real := 0.0;
   end record;

   --  Test of the mean of X against Mu0, df = n-1. Errors in order: x (fewer
   --  than 2 values or not finite), mu0, confidence (finite, in (0, 1)); then
   --  No_Value for a zero standard deviation.
   function T_Test_One_Sample
     (X : Vector; Mu0, Confidence : Real) return T_Result;

   --  Test of the mean of X - Y against 0. Y has the length of X.
   function T_Test_Paired (X, Y : Vector; Confidence : Real) return T_Result;

   --  Test of mean (X) - mean (Y); Pooled or Welch variances.
   function T_Test_Two_Sample
     (X, Y : Vector; How : Variances; Confidence : Real) return T_Result;

   --  The tests from the mean, standard deviation and count (at least 2).
   function T_Test_One_Sample_From_Summary
     (Mean, SD : Real; N : Natural; Mu0, Confidence : Real) return T_Result;
   function T_Test_Two_Sample_From_Summary
     (Mean1, SD1 : Real;
      N1         : Natural;
      Mean2, SD2 : Real;
      N2         : Natural;
      How        : Variances;
      Confidence : Real) return T_Result;

   --  Standardized mean difference with the pooled standard deviation.
   function Cohen_D (X, Y : Vector) return Value_Result;
   --  Cohen's d times 1 - 3 / (4 (n1 + n2) - 9).
   function Hedges_G (X, Y : Vector) return Value_Result;

   --  One-way ANOVA. Values holds the groups end to end; Group_Sizes gives the
   --  length of each group (at least 2 groups, none empty, more values than
   --  groups, sum equal to Values'Length). No_Value when all values are equal.
   function Anova_One_Way
     (Values : Vector; Group_Sizes : Sizes) return Anova_Result;
   --  The same from the count, mean and standard deviation of each group.
   function Anova_One_Way_From_Summary
     (N : Sizes; Mean, SD : Vector) return Anova_Result;

   --  F = var (X) / var (Y). No_Value when var (Y) is zero.
   function F_Test_Variances (X, Y : Vector) return F_Result;

   --  Bartlett test; each group has at least 2 values and a variance above 0.
   function Bartlett
     (Values : Vector; Group_Sizes : Sizes) return Bartlett_Result;
   function Bartlett_From_Summary
     (N : Sizes; Variance : Vector) return Bartlett_Result;
   type Centre is (Group_Mean, Group_Median, Trimmed);
   type Levene_Result is record
      Fault                  : Error;
      Statistic, Df1, Df2, P : Real := 0.0;
   end record;
   type Kruskal_Result is record
      Fault                          : Error;
      H, Df, P_Value, Tie_Correction : Real := 0.0;
   end record;
   function Levene
     (Values      : Vector;
      Group_Sizes : Sizes;
      How         : Centre;
      Cut         : Real;
      Work        : in out Vector) return Levene_Result;
   function Brown_Forsythe
     (Values : Vector; Group_Sizes : Sizes; Work : in out Vector)
      return Levene_Result;
   function Kruskal_Wallis
     (Values : Vector; Group_Sizes : Sizes; Work : in out Vector)
      return Kruskal_Result;
   --  Distribution helpers shared with the native regression package.
   function Student_Two_Sided (T, Df : Long_Float) return Long_Float;
   function Student_Quantile (Df, Level : Long_Float) return Long_Float;
   function Chi_Square_Sf (X0, Df : Long_Float) return Long_Float;
end Ricemath_Descriptive_Stats.Hypothesis;
