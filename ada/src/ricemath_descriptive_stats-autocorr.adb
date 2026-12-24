package body Ricemath_Descriptive_Stats.Autocorr
  with
    SPARK_Mode => Off  --  Floating arithmetic is not modeled by proof tools.
is
   use Support;

   procedure Prepare
     (Data       : Vector;
      Max_Lag    : Natural;
      Out_Length : Natural;
      Mean       : out Long_Float;
      N          : out Long_Float;
      Fault      : out Error);
   procedure Prepare
     (Data       : Vector;
      Max_Lag    : Natural;
      Out_Length : Natural;
      Mean       : out Long_Float;
      N          : out Long_Float;
      Fault      : out Error)
   is
      Lo    : Real;
      Hi    : Real;
      Total : Long_Float := 0.0;
      Dev   : Long_Float := 0.0;
      M0    : Long_Float;
   begin
      Mean := 0.0;
      N := 0.0;
      Fault := Check_Data (Data, 1);
      if Fault.Kind /= Ok then
         return;
      elsif Max_Lag >= Data'Length then
         Fault := Invalid ("max_lag", "must be below the length of data");
         return;
      elsif Out_Length < Max_Lag + 1 then
         Fault := Invalid ("out", "is too short");
         return;
      end if;
      Lo := Data (Data'First);
      Hi := Lo;
      for V of Data loop
         Lo := Real'Min (Lo, V);
         Hi := Real'Max (Hi, V);
      end loop;
      if Hi <= Lo then
         Fault := No_Value_Error ("the data are constant");
         return;
      end if;
      N := Long_Float (Data'Length);
      for V of Data loop
         Total := Total + Long_Float (V);
      end loop;
      M0 := Total / N;
      for V of Data loop
         Dev := Dev + (Long_Float (V) - M0);
      end loop;
      Mean := M0 + Dev / N;
   end Prepare;

   function Lag_Sum
     (Data : Vector; Mean : Long_Float; K : Natural) return Long_Float;
   function Lag_Sum
     (Data : Vector; Mean : Long_Float; K : Natural) return Long_Float
   is
      Total : Long_Float := 0.0;
   begin
      for I in Data'First .. Data'Last - K loop
         Total :=
           Total
           + (Long_Float (Data (I)) - Mean)
             * (Long_Float (Data (I + K)) - Mean);
      end loop;
      return Total;
   end Lag_Sum;

   function Divisor
     (Length, K : Natural; Biased : Boolean; N : Long_Float) return Long_Float
   is (if Biased then N else Long_Float (Length - K));

   procedure Covariances
     (Data    : Vector;
      Max_Lag : Natural;
      Output  : in out Vector;
      Biased  : Boolean;
      Scale   : Boolean;
      Fault   : out Error);
   procedure Covariances
     (Data    : Vector;
      Max_Lag : Natural;
      Output  : in out Vector;
      Biased  : Boolean;
      Scale   : Boolean;
      Fault   : out Error)
   is
      Mean : Long_Float;
      N    : Long_Float;
      C0   : Long_Float;
      C    : Long_Float;
      R    : Result;
   begin
      Prepare (Data, Max_Lag, Output'Length, Mean, N, Fault);
      if Fault.Kind /= Ok then
         return;
      end if;
      C0 := Lag_Sum (Data, Mean, 0) / Divisor (Data'Length, 0, Biased, N);
      if Scale and then C0 <= 0.0 then
         Fault := No_Value_Error ("the variance is 0");
         return;
      end if;
      for K in 0 .. Max_Lag loop
         C := Lag_Sum (Data, Mean, K) / Divisor (Data'Length, K, Biased, N);
         if Scale then
            C := C / C0;
         end if;
         R := Finite_Value (Real (C));
         if R.Fault.Kind /= Ok then
            Fault := R.Fault;
            return;
         end if;
         Output (Output'First + K) := R.Value;
      end loop;
   end Covariances;

   procedure Autocovariance_Biased
     (Data    : Vector;
      Max_Lag : Natural;
      Output  : in out Vector;
      Fault   : out Error) is
   begin
      Covariances (Data, Max_Lag, Output, True, False, Fault);
   end Autocovariance_Biased;

   procedure Autocovariance_Unbiased
     (Data    : Vector;
      Max_Lag : Natural;
      Output  : in out Vector;
      Fault   : out Error) is
   begin
      Covariances (Data, Max_Lag, Output, False, False, Fault);
   end Autocovariance_Unbiased;

   procedure Autocorrelation_Biased
     (Data    : Vector;
      Max_Lag : Natural;
      Output  : in out Vector;
      Fault   : out Error) is
   begin
      Covariances (Data, Max_Lag, Output, True, True, Fault);
   end Autocorrelation_Biased;

   procedure Autocorrelation_Unbiased
     (Data    : Vector;
      Max_Lag : Natural;
      Output  : in out Vector;
      Fault   : out Error) is
   begin
      Covariances (Data, Max_Lag, Output, False, True, Fault);
   end Autocorrelation_Unbiased;

   function Ljung_Box (Data : Vector; Max_Lag : Natural) return Result is
      Mean  : Long_Float;
      N     : Long_Float;
      Fault : Error;
      C0    : Long_Float;
      R     : Long_Float;
      Q     : Long_Float := 0.0;
   begin
      if Max_Lag = 0 then
         Fault := Check_Data (Data, 1);
         if Fault.Kind = Ok then
            Fault := Invalid ("max_lag", "must be at least 1");
         end if;
         return (Fault => Fault, Value => 0.0);
      end if;
      Prepare (Data, Max_Lag, Max_Lag + 1, Mean, N, Fault);
      if Fault.Kind /= Ok then
         return (Fault => Fault, Value => 0.0);
      end if;
      C0 := Lag_Sum (Data, Mean, 0);
      if C0 <= 0.0 then
         return (Fault => No_Value_Error ("the variance is 0"), Value => 0.0);
      end if;
      for K in 1 .. Max_Lag loop
         R := Lag_Sum (Data, Mean, K) / C0;
         Q := Q + R * R / (N - Long_Float (K));
      end loop;
      return Finite_Value (Real (N * (N + 2.0) * Q));
   end Ljung_Box;
end Ricemath_Descriptive_Stats.Autocorr;
