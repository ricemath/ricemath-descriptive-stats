with Ricemath_Descriptive_Stats.Hypothesis;

generic
   type Real is digits <>;
package Ricemath_Descriptive_Stats.Whole_Task with
    SPARK_Mode => Off  --  Floating arithmetic is not modeled by proof tools.
is
   package Tests is new Ricemath_Descriptive_Stats.Hypothesis (Real);
   subtype Vector is Tests.Vector;
   type Sample_Summary is record
      Fault                                                   : Error;
      Count                                                   : Natural := 0;
      Mean, Variance, Std_Dev, Std_Error, Mean_Low, Mean_High : Real := 0.0;
      Smallest, Q1, Median, Q3, Largest, Iqr                  : Real := 0.0;
      Skewness, Kurtosis                                      : Real := 0.0;
      Has_Skewness, Has_Kurtosis                              : Boolean :=
        False;
   end record;
   type Group_Comparison is record
      Fault                                              : Error;
      Count_X, Count_Y                                   : Natural := 0;
      Mean_X, Mean_Y, Difference, T, Df, P_Two_Sided     : Real := 0.0;
      Difference_Low, Difference_High, Cohen_D, Hedges_G : Real := 0.0;
      G_Low, G_High                                      : Real := 0.0;
   end record;
   type Paired_Comparison is record
      Fault                                                       : Error;
      Count                                                       : Natural :=
        0;
      Mean_Difference, Sd_Difference, T, Df, P_Two_Sided          : Real :=
        0.0;
      Difference_Low, Difference_High, Effect_Dz, Dz_Low, Dz_High : Real :=
        0.0;
   end record;
   --  Two or more finite data, confidence in (0,1), work at least data length.
   function Describe_Sample
     (Data : Vector; Confidence : Real; Work : in out Vector)
      return Sample_Summary;
   --  Welch comparison and large-sample normal interval of Hedges g.
   function Compare_Two_Groups
     (X, Y : Vector; Confidence : Real) return Group_Comparison;
   --  After minus Before; normal approximate interval of paired effect dz.
   function Compare_Paired
     (Before, After : Vector; Confidence : Real) return Paired_Comparison;
end Ricemath_Descriptive_Stats.Whole_Task;
