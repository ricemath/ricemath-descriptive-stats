with Ricemath_Descriptive_Stats.Float_Ops;
with Ricemath_Descriptive_Stats.Sums;

package body Ricemath_Descriptive_Stats.Weighted
  with
    SPARK_Mode => Off  --  Floating arithmetic is not modeled by proof tools.
is
   use Support;
   package Ops is new Ricemath_Descriptive_Stats.Float_Ops (Real);
   package Sums is new Ricemath_Descriptive_Stats.Sums (Real);
   use Sums;
   function Failed (E : Error) return Result
   is (Fault => E, others => <>);
   --  Checks data then weights; Total is the compensated weight sum.
   procedure Check (Data, Weights : Vector; Total : out Real; E : out Error);
   procedure Check (Data, Weights : Vector; Total : out Real; E : out Error) is
      S : Sum;
   begin
      Total := 0.0;
      E := Check_Data (Data, 1);
      if E.Kind /= Ok then
         return;
      elsif Weights'Length /= Data'Length then
         E := Invalid ("weights", "must have the same length as data");
         return;
      end if;
      for W of Weights loop
         if not Ops.Is_Finite (W) or else W < 0.0 then
            E := Invalid ("weights", "must be finite and nonnegative");
            return;
         end if;
         Add (S, W);
      end loop;
      Total := Value (S);
      if Total <= 0.0 then
         E := Invalid ("weights", "must have a positive sum");
      end if;
   end Check;
   function Center (Data, Weights : Vector; Total : Real) return Real;
   function Center (Data, Weights : Vector; Total : Real) return Real is
      S, C : Sum;
      M0   : Real;
   begin
      for I in Data'Range loop
         Add (S, Weights (Weights'First + (I - Data'First)) * Data (I));
      end loop;
      M0 := Value (S) / Total;
      for I in Data'Range loop
         Add (C, Weights (Weights'First + (I - Data'First)) * (Data (I) - M0));
      end loop;
      return M0 + Value (C) / Total;
   end Center;
   function Constant_Data (Data : Vector) return Boolean;
   function Constant_Data (Data : Vector) return Boolean
   is (for all V of Data => V = Data (Data'First));
   function Spread
     (Data, Weights : Vector; Total, Denominator : Real) return Result;
   function Spread
     (Data, Weights : Vector; Total, Denominator : Real) return Result
   is
      M : constant Real := Center (Data, Weights, Total);
      S : Sum;
   begin
      for I in Data'Range loop
         declare
            D : constant Real := Data (I) - M;
         begin
            Add (S, Weights (Weights'First + (I - Data'First)) * D * D);
         end;
      end loop;
      return Finite_Value (Value (S) / Denominator);
   end Spread;
   function Corrected
     (Data, Weights : Vector; Total, Denominator : Real) return Result;
   function Corrected
     (Data, Weights : Vector; Total, Denominator : Real) return Result is
   begin
      if Denominator <= 0.0 or else not Ops.Is_Finite (Denominator) then
         return
           (Fault  =>
              No_Value_Error
                ("the corrected weight denominator "
                 & "must be positive and finite"),
            others => <>);
      elsif Constant_Data (Data) then
         return Finite_Value (0.0);
      end if;
      return Spread (Data, Weights, Total, Denominator);
   end Corrected;
   function Weighted_Mean (Data, Weights : Vector) return Result is
      Total : Real;
      E     : Error;
   begin
      Check (Data, Weights, Total, E);
      if E.Kind /= Ok then
         return Failed (E);
      end if;
      return Finite_Value (Center (Data, Weights, Total));
   end Weighted_Mean;
   function Weighted_Variance (Data, Weights : Vector) return Result is
      Total : Real;
      E     : Error;
   begin
      Check (Data, Weights, Total, E);
      if E.Kind /= Ok then
         return Failed (E);
      elsif Constant_Data (Data) then
         return Finite_Value (0.0);
      end if;
      return Spread (Data, Weights, Total, Total);
   end Weighted_Variance;
   function Weighted_Variance_Frequency (Data, Weights : Vector) return Result
   is
      Total : Real;
      E     : Error;
   begin
      Check (Data, Weights, Total, E);
      if E.Kind /= Ok then
         return Failed (E);
      end if;
      return Corrected (Data, Weights, Total, Total - 1.0);
   end Weighted_Variance_Frequency;
   function Weighted_Variance_Reliability
     (Data, Weights : Vector) return Result
   is
      Total : Real;
      E     : Error;
      Q     : Sum;
   begin
      Check (Data, Weights, Total, E);
      if E.Kind /= Ok then
         return Failed (E);
      end if;
      for W of Weights loop
         Add (Q, W * W);
      end loop;
      return Corrected (Data, Weights, Total, Total - Value (Q) / Total);
   end Weighted_Variance_Reliability;
end Ricemath_Descriptive_Stats.Weighted;
