with Ricemath_Descriptive_Stats.Float_Ops;
with Ricemath_Descriptive_Stats.Sums;

package body Ricemath_Descriptive_Stats.Moments
  with
    SPARK_Mode => Off  --  Floating arithmetic is not modeled by proof tools.
is
   use Support;
   package Ops is new Ricemath_Descriptive_Stats.Float_Ops (Real);
   package Sums is new Ricemath_Descriptive_Stats.Sums (Real);
   use Sums;
   type Moment_Set is record
      Fault      : Error;
      M2, M3, M4 : Real := 0.0;
   end record;
   function Scaled (Data : Vector; Minimum : Natural) return Moment_Set;
   function Scaled (Data : Vector; Minimum : Natural) return Moment_Set is
      E : constant Error := Check_Data (Data, Minimum);
      N : constant Real := Real (Data'Length);
   begin
      if E.Kind /= Ok then
         return (Fault => E, others => <>);
      elsif (for all V of Data => V = Data (Data'First)) then
         return (Fault => No_Value_Error ("zero variance"), others => <>);
      end if;
      declare
         M            : constant Real := Center (Data);
         Scale        : Real := 0.0;
         S2, S3, S4   : Sum;
      begin
         for X of Data loop
            Scale := Real'Max (Scale, abs (X - M));
         end loop;
         for X of Data loop
            declare
               U  : constant Real := (X - M) / Scale;
               Sq : constant Real := U * U;
            begin
               Add (S2, Sq);
               Add (S3, Sq * U);
               Add (S4, Sq * Sq);
            end;
         end loop;
         return
           (Fault => (Kind => Ok),
            M2    => Value (S2) / N,
            M3    => Value (S3) / N,
            M4    => Value (S4) / N);
      end;
   end Scaled;
   function Skewness (Data : Vector; Mode : Bias) return Result is
      S : constant Moment_Set :=
        Scaled (Data, (if Mode = Corrected then 3 else 1));
      N : constant Real := Real (Data'Length);
   begin
      if S.Fault.Kind /= Ok then
         return (Fault => S.Fault, others => <>);
      end if;
      declare
         G1 : constant Real := S.M3 / (S.M2 * Ops.Sqrt (S.M2));
      begin
         return
           Finite_Value
             (if Mode = Corrected
              then G1 * Ops.Sqrt (N * (N - 1.0)) / (N - 2.0)
              else G1);
      end;
   end Skewness;
   function Kurtosis (Data : Vector; Mode : Bias) return Result is
      S : constant Moment_Set :=
        Scaled (Data, (if Mode = Corrected then 4 else 1));
      N : constant Real := Real (Data'Length);
   begin
      if S.Fault.Kind /= Ok then
         return (Fault => S.Fault, others => <>);
      end if;
      declare
         G2 : constant Real := (S.M4 / S.M2) / S.M2 - 3.0;
      begin
         return
           Finite_Value
             (if Mode = Corrected
              then ((N + 1.0) * G2 + 6.0) * (N - 1.0) / ((N - 2.0) * (N - 3.0))
              else G2);
      end;
   end Kurtosis;
end Ricemath_Descriptive_Stats.Moments;
