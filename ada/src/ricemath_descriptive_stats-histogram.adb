with Ada.Numerics;
with Ada.Numerics.Long_Elementary_Functions;
with Ricemath_Descriptive_Stats.Float_Ops;

package body Ricemath_Descriptive_Stats.Histogram
  with
    SPARK_Mode => Off  --  Floating arithmetic is not modeled by proof tools.
is
   use Support;
   use Ada.Numerics.Long_Elementary_Functions;
   package Ops64 is new Ricemath_Descriptive_Stats.Float_Ops (Long_Float);
   function Failed (E : Error) return Result
   is (Fault => E, others => <>);
   function Constant_Data (Data : Vector) return Boolean
   is (for all V of Data => V = Data (Data'First));
   --  Sample standard deviation in Long_Float, with a second pass.
   procedure Spread (Data : Vector; S, N : out Long_Float; E : out Error);
   procedure Spread (Data : Vector; S, N : out Long_Float; E : out Error) is
      M0, Sum, Corr, Sq : Long_Float := 0.0;
   begin
      S := 0.0;
      N := 0.0;
      E := Check_Data (Data, 2);
      if E.Kind /= Ok then
         return;
      elsif Constant_Data (Data) then
         E := No_Value_Error ("the data are constant");
         return;
      end if;
      N := Long_Float (Data'Length);
      for V of Data loop
         Sum := Sum + Long_Float (V);
      end loop;
      M0 := Sum / N;
      for V of Data loop
         Corr := Corr + (Long_Float (V) - M0);
      end loop;
      M0 := M0 + Corr / N;
      for V of Data loop
         Sq := Sq + (Long_Float (V) - M0) * (Long_Float (V) - M0);
      end loop;
      S := Ops64.Sqrt (Sq / (N - 1.0));
   end Spread;
   function Bin_Width_Sturges (Data : Vector) return Result is
      E      : constant Error := Check_Data (Data, 1);
      Lo, Hi : Long_Float;
      K      : Long_Float := 1.0;
      Power  : Long_Float := 1.0;
   begin
      if E.Kind /= Ok then
         return Failed (E);
      elsif Constant_Data (Data) then
         return Failed (No_Value_Error ("the data are constant"));
      end if;
      Lo := Long_Float (Data (Data'First));
      Hi := Lo;
      for V of Data loop
         Lo := Long_Float'Min (Lo, Long_Float (V));
         Hi := Long_Float'Max (Hi, Long_Float (V));
      end loop;
      while Power < Long_Float (Data'Length) loop
         Power := Power * 2.0;
         K := K + 1.0;
      end loop;
      return Finite_Value (Real ((Hi - Lo) / K));
   end Bin_Width_Sturges;
   function Bin_Width_Scott (Data : Vector) return Result is
      S, N : Long_Float;
      E    : Error;
   begin
      Spread (Data, S, N, E);
      if E.Kind /= Ok then
         return Failed (E);
      end if;
      return
        Finite_Value
          (Real
             ((24.0 * Ops64.Sqrt (Ada.Numerics.Pi))
              **(1.0 / 3.0)
              * S
              / N**(1.0 / 3.0)));
   end Bin_Width_Scott;
   function Bin_Width_Freedman_Diaconis (Data : in out Vector) return Result is
      E : constant Error := Check_Data (Data, 2);
   begin
      if E.Kind /= Ok then
         return Failed (E);
      end if;
      declare
         Q : constant Result := Quantile_Ops.Iqr (Data, Type_7);
      begin
         if Q.Fault.Kind /= Ok then
            return Q;
         elsif Q.Value <= 0.0 then
            return Failed (No_Value_Error ("the interquartile range is 0"));
         end if;
         return
           Finite_Value
             (Real
                (2.0
                 * Long_Float (Q.Value)
                 / Long_Float (Data'Length)**(1.0 / 3.0)));
      end;
   end Bin_Width_Freedman_Diaconis;
   function Bandwidth_Scott (Data : Vector) return Result is
      S, N : Long_Float;
      E    : Error;
   begin
      Spread (Data, S, N, E);
      if E.Kind /= Ok then
         return Failed (E);
      end if;
      return Finite_Value (Real (S * N**(-0.2)));
   end Bandwidth_Scott;
   function Bandwidth_Silverman (Data : Vector) return Result is
      S, N : Long_Float;
      E    : Error;
   begin
      Spread (Data, S, N, E);
      if E.Kind /= Ok then
         return Failed (E);
      end if;
      return Finite_Value (Real ((4.0 / 3.0)**0.2 * S * N**(-0.2)));
   end Bandwidth_Silverman;
end Ricemath_Descriptive_Stats.Histogram;
