with Ada.Numerics.Long_Elementary_Functions;
with Ricemath_Descriptive_Stats.Quantile;
with Ricemath_Descriptive_Stats.Streaming;
with Ricemath_Descriptive_Stats.Moments;
with Ricemath_Descriptive_Stats.Wilcoxon;

package body Ricemath_Descriptive_Stats.Whole_Task is
   package Math renames Ada.Numerics.Long_Elementary_Functions;
   package Q is new Ricemath_Descriptive_Stats.Quantile (Real);
   package S is new Ricemath_Descriptive_Stats.Streaming (Real);
   package M is new Ricemath_Descriptive_Stats.Moments (Real);

   function Normal_Quantile (Level : Real) return Long_Float;
   function Normal_Quantile (Level : Real) return Long_Float is
      package Normal is new Ricemath_Descriptive_Stats.Wilcoxon (Long_Float);
      Low  : Long_Float := 0.0;
      High : Long_Float := 40.0;
      X    : Long_Float;
   begin
      for Iteration in 1 .. 64 loop
         X := (Low + High) / 2.0;
         if 1.0 - 2.0 * Normal.Normal_Sf (X) < Long_Float (Level) then
            Low := X;
         else
            High := X;
         end if;
      end loop;
      return (Low + High) / 2.0;
   end Normal_Quantile;

   function Describe_Sample
     (Data : Vector; Confidence : Real; Work : in out Vector)
      return Sample_Summary
   is
      R      : Sample_Summary;
      State  : S.Running_Moments;
      Tr     : Tests.T_Result;
      Shape  : M.Result;
      Sorted : Q.Vector (Data'Range) := Q.Vector (Data);
      E      : Error;
   begin
      R.Fault := Q.Support.Check_Data (Sorted, 2);
      if R.Fault.Kind /= Ok then
         return R;
      elsif not (Confidence > 0.0 and Confidence < 1.0) then
         R.Fault := Invalid ("confidence", "must be in zero to one");
         return R;
      elsif Work'Length < Data'Length then
         R.Fault := Invalid ("work", "is too short");
         return R;
      end if;
      S.Push_Slice (State, S.Vector (Data), E);
      R.Fault := E;
      if E.Kind /= Ok then
         return R;
      end if;
      R.Count := Data'Length;
      R.Mean := S.Mean (State).Value;
      R.Variance := S.Variance (State).Value;
      R.Std_Dev := S.Standard_Deviation (State).Value;
      R.Std_Error := S.Standard_Error (State).Value;
      R.Mean_Low := R.Mean;
      R.Mean_High := R.Mean;
      if R.Variance > 0.0 then
         Tr := Tests.T_Test_One_Sample (Data, 0.0, Confidence);
         R.Fault := Tr.Fault;
         R.Mean_Low := Tr.CI_Low;
         R.Mean_High := Tr.CI_High;
      end if;
      Q.Order_Ops.Sort_Values (Sorted, E);
      Work (Work'First .. Work'First + Data'Length - 1) := Vector (Sorted);
      R.Smallest := Sorted (Sorted'First);
      R.Largest := Sorted (Sorted'Last);
      R.Q1 := Q.Quantile_Sorted (Sorted, 0.25, Type_7).Value;
      R.Median := Q.Quantile_Sorted (Sorted, 0.5, Type_7).Value;
      R.Q3 := Q.Quantile_Sorted (Sorted, 0.75, Type_7).Value;
      R.Iqr := R.Q3 - R.Q1;
      if Data'Length >= 3 then
         Shape := M.Skewness (M.Vector (Data), Corrected);
         R.Has_Skewness := Shape.Fault.Kind = Ok;
         R.Skewness := Shape.Value;
      end if;
      if Data'Length >= 4 then
         Shape := M.Kurtosis (M.Vector (Data), Corrected);
         R.Has_Kurtosis := Shape.Fault.Kind = Ok;
         R.Kurtosis := Shape.Value;
      end if;
      return R;
   end Describe_Sample;

   function Compare_Two_Groups
     (X, Y : Vector; Confidence : Real) return Group_Comparison
   is
      Tr              : constant Tests.T_Result :=
        Tests.T_Test_Two_Sample (X, Y, Tests.Welch, Confidence);
      R               : Group_Comparison := (Fault => Tr.Fault, others => <>);
      N1              : constant Long_Float := Long_Float (X'Length);
      N2              : constant Long_Float := Long_Float (Y'Length);
      Total, Hw, G, Z : Long_Float;
      A, B            : S.Running_Moments;
      E               : Error;
   begin
      if R.Fault.Kind /= Ok then
         return R;
      end if;
      R.Cohen_D := Tests.Cohen_D (X, Y).Value;
      R.Hedges_G := Tests.Hedges_G (X, Y).Value;
      S.Push_Slice (A, S.Vector (X), E);
      S.Push_Slice (B, S.Vector (Y), E);
      R.Mean_X := S.Mean (A).Value;
      R.Mean_Y := S.Mean (B).Value;
      Total := N1 + N2;
      G := Long_Float (R.Hedges_G);
      Z := Normal_Quantile (Confidence);
      Hw := Z * Math.Sqrt (Total / (N1 * N2) + G * G / (2.0 * Total));
      R.Count_X := X'Length;
      R.Count_Y := Y'Length;
      R.Difference := Tr.Estimate;
      R.T := Tr.Statistic;
      R.Df := Tr.DF;
      R.P_Two_Sided := Tr.P_Two_Sided;
      R.Difference_Low := Tr.CI_Low;
      R.Difference_High := Tr.CI_High;
      R.G_Low := R.Hedges_G - Real (Hw);
      R.G_High := R.Hedges_G + Real (Hw);
      return R;
   end Compare_Two_Groups;

   function Compare_Paired
     (Before, After : Vector; Confidence : Real) return Paired_Comparison
   is
      Tr               : constant Tests.T_Result :=
        Tests.T_Test_Paired (After, Before, Confidence);
      R                : Paired_Comparison :=
        (Fault => Tr.Fault, others => <>);
      N, Sd, Dz, Hw, Z : Long_Float;
   begin
      declare
         E : Error := Q.Support.Check_Data (Q.Vector (Before), 2);
      begin
         if E.Kind /= Ok then
            R.Fault := Invalid ("before", "needs at least two finite values");
            return R;
         end if;
         E := Q.Support.Check_Data (Q.Vector (After), 2);
         if E.Kind /= Ok then
            R.Fault := Invalid ("after", "needs at least two finite values");
            return R;
         elsif Before'Length /= After'Length then
            R.Fault := Invalid ("after", "must have the length of before");
            return R;
         end if;
      end;
      if R.Fault.Kind /= Ok then
         return R;
      end if;
      N := Long_Float (Before'Length);
      Sd := Long_Float (Tr.Standard_Error) * Math.Sqrt (N);
      Dz := Long_Float (Tr.Estimate) / Sd;
      Z := Normal_Quantile (Confidence);
      Hw := Z * Math.Sqrt (1.0 / N + Dz * Dz / (2.0 * N));
      R.Count := Before'Length;
      R.Mean_Difference := Tr.Estimate;
      R.Sd_Difference := Real (Sd);
      R.T := Tr.Statistic;
      R.Df := Tr.DF;
      R.P_Two_Sided := Tr.P_Two_Sided;
      R.Difference_Low := Tr.CI_Low;
      R.Difference_High := Tr.CI_High;
      R.Effect_Dz := Real (Dz);
      R.Dz_Low := Real (Dz - Hw);
      R.Dz_High := Real (Dz + Hw);
      return R;
   end Compare_Paired;
end Ricemath_Descriptive_Stats.Whole_Task;
