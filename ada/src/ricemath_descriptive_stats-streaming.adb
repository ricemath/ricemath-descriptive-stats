with Ricemath_Descriptive_Stats.Float_Ops;

package body Ricemath_Descriptive_Stats.Streaming
  with
    SPARK_Mode => Off  --  Floating arithmetic is not modeled by proof tools.
is
   package Ops is new Ricemath_Descriptive_Stats.Float_Ops (Real);
   Limit : constant Count := 2**Real'Machine_Mantissa;
   function Failed (E : Error) return Result
   is (Fault => E, others => <>);
   function Too_Few return Result
   is (Failed (Invalid ("data", "has too few values")));
   function Too_Many return Error
   is (Invalid ("data", "has too many values for this type"));
   function Not_Finite (Name : String) return Error
   is (Invalid (Name, "every value must be finite (no NaN, no infinity)"));
   function Zero_Spread return Result
   is (Failed (No_Value_Error ("zero variance")));
   procedure Two_Sum (A, B : Real; S, E : out Real);
   procedure Two_Sum (A, B : Real; S, E : out Real) is
      Bb : Real;
   begin
      S := A + B;
      Bb := S - A;
      E := (A - (S - Bb)) + (B - Bb);
   end Two_Sum;
   --  Adds Step to the pair (Mean, Low) and renormalizes it.
   procedure Add_To_Mean (Mean, Low : in out Real; Step : Real);
   procedure Add_To_Mean (Mean, Low : in out Real; Step : Real) is
      S, E, T, U : Real;
   begin
      Two_Sum (Mean, Step, S, E);
      Two_Sum (S, Low + E, T, U);
      Mean := T;
      Low := U;
   end Add_To_Mean;

   procedure Push (S : in out Running_Moments; X : Real; Fault : out Error) is
      N               : constant Count := S.N + 1;
      Nf              : constant Real := Real (N);
      D, Sd, S2, Term : Real;
      Old2, Old3      : Real;
   begin
      Fault := (Kind => Ok);
      if not Ops.Is_Finite (X) then
         Fault := Not_Finite ("x");
      elsif N >= Limit then
         Fault := Too_Many;
      elsif S.N = 0 then
         S := (N => 1, Mean => X, Smallest => X, Largest => X, others => 0.0);
      else
         D := (X - S.Mean) - S.Low;
         Sd := D / Nf;
         S2 := Sd * Sd;
         Term := D * Sd * (Nf - 1.0);
         Old2 := S.M2;
         Old3 := S.M3;
         S.M4 :=
           S.M4
           - 4.0 * Sd * Old3
           + 6.0 * S2 * Old2
           + Term * S2 * (Nf * Nf - 3.0 * Nf + 3.0);
         S.M3 := S.M3 - 3.0 * Sd * Old2 + Term * Sd * (Nf - 2.0);
         S.M2 := Old2 + Term;
         Add_To_Mean (S.Mean, S.Low, Sd);
         S.Smallest := Ops.Min (S.Smallest, X);
         S.Largest := Ops.Max (S.Largest, X);
         S.N := N;
      end if;
   end Push;

   procedure Push_Slice
     (S : in out Running_Moments; Xs : Vector; Fault : out Error) is
   begin
      Fault := (Kind => Ok);
      for X of Xs loop
         if not Ops.Is_Finite (X) then
            Fault := Not_Finite ("x");
            return;
         end if;
      end loop;
      if S.N + Count (Xs'Length) >= Limit then
         Fault := Too_Many;
         return;
      end if;
      for X of Xs loop
         Push (S, X, Fault);
      end loop;
   end Push_Slice;

   procedure Merge
     (S : in out Running_Moments; Other : Running_Moments; Fault : out Error)
   is
      Total          : Count;
      N, Na, Nb      : Real;
      Shift, P, Q    : Real;
      P2, Q2         : Real;
      A2, A3, B2, B3 : Real;
   begin
      Fault := (Kind => Ok);
      if Other.N = 0 then
         return;
      elsif S.N = 0 then
         S := Other;
         return;
      end if;
      Total := S.N + Other.N;
      if Total >= Limit then
         Fault := Too_Many;
         return;
      end if;
      N := Real (Total);
      Na := Real (S.N);
      Nb := Real (Other.N);
      Shift := (Other.Mean - S.Mean) + (Other.Low - S.Low);
      P := Shift * (Nb / N);
      Q := Shift * (Na / N);
      P2 := P * P;
      Q2 := Q * Q;
      A2 := S.M2;
      A3 := S.M3;
      B2 := Other.M2;
      B3 := Other.M3;
      S.M4 :=
        S.M4
        + Other.M4
        + 4.0 * (Q * B3 - P * A3)
        + 6.0 * (P2 * A2 + Q2 * B2)
        + (Na * P2 * P2 + Nb * Q2 * Q2);
      S.M3 := A3 + B3 + 3.0 * (Q * B2 - P * A2) + (Nb * Q2 * Q - Na * P2 * P);
      S.M2 := A2 + B2 + Na * P2 + Nb * Q2;
      Add_To_Mean (S.Mean, S.Low, P);
      S.Smallest := Ops.Min (S.Smallest, Other.Smallest);
      S.Largest := Ops.Max (S.Largest, Other.Largest);
      S.N := Total;
   end Merge;

   function Mean (S : Running_Moments) return Result
   is (if S.N < 1 then Too_Few else Support.Finite_Value (S.Mean));

   function Variance (S : Running_Moments) return Result
   is (if S.N < 2
       then Too_Few
       else Support.Finite_Value (S.M2 / (Real (S.N) - 1.0)));

   function Variance_Population (S : Running_Moments) return Result
   is (if S.N < 1 then Too_Few else Support.Finite_Value (S.M2 / Real (S.N)));

   function Standard_Deviation (S : Running_Moments) return Result is
      V : constant Result := Variance (S);
   begin
      if V.Fault.Kind /= Ok then
         return V;
      end if;
      return (Fault => (Kind => Ok), Value => Ops.Sqrt (V.Value));
   end Standard_Deviation;

   function Standard_Error (S : Running_Moments) return Result is
      V : constant Result := Variance (S);
   begin
      if V.Fault.Kind /= Ok then
         return V;
      end if;
      return Support.Finite_Value (Ops.Sqrt (V.Value / Real (S.N)));
   end Standard_Error;

   function Skewness (S : Running_Moments; Mode : Bias) return Result is
      N, M2, M3, G1 : Real;
   begin
      if S.N < (if Mode = Corrected then 3 else 1) then
         return Too_Few;
      elsif S.M2 <= 0.0 then
         return Zero_Spread;
      end if;
      N := Real (S.N);
      M2 := S.M2 / N;
      M3 := S.M3 / N;
      G1 := M3 / (M2 * Ops.Sqrt (M2));
      if Mode = Corrected then
         G1 := G1 * Ops.Sqrt (N * (N - 1.0)) / (N - 2.0);
      end if;
      return Support.Finite_Value (G1);
   end Skewness;

   function Kurtosis (S : Running_Moments; Mode : Bias) return Result is
      N, M2, M4, G2 : Real;
   begin
      if S.N < (if Mode = Corrected then 4 else 1) then
         return Too_Few;
      elsif S.M2 <= 0.0 then
         return Zero_Spread;
      end if;
      N := Real (S.N);
      M2 := S.M2 / N;
      M4 := S.M4 / N;
      G2 := (M4 / M2) / M2 - 3.0;
      if Mode = Corrected then
         G2 := ((N + 1.0) * G2 + 6.0) * (N - 1.0) / ((N - 2.0) * (N - 3.0));
      end if;
      return Support.Finite_Value (G2);
   end Kurtosis;

   function Minimum (S : Running_Moments) return Result
   is (if S.N < 1
       then Too_Few
       else (Fault => (Kind => Ok), Value => S.Smallest));

   function Maximum (S : Running_Moments) return Result
   is (if S.N < 1
       then Too_Few
       else (Fault => (Kind => Ok), Value => S.Largest));

   procedure Reset (S : out Running_Moments) is
   begin
      S := (others => <>);
   end Reset;

   procedure Push (S : in out Running_Weighted; X, W : Real; Fault : out Error)
   is
      N             : constant Count := S.N + 1;
      Sw, Sw2, D, M : Real;
   begin
      Fault := (Kind => Ok);
      if not Ops.Is_Finite (X) then
         Fault := Not_Finite ("x");
         return;
      elsif not Ops.Is_Finite (W) or else W <= 0.0 then
         Fault := Invalid ("w", "must be finite and above 0");
         return;
      elsif N >= Limit then
         Fault := Too_Many;
         return;
      end if;
      Sw := S.Sum_Weights + W;
      Sw2 := S.Sum_Weights2 + W * W;
      if not Ops.Is_Finite (Sw) or else not Ops.Is_Finite (Sw2) then
         Fault := No_Value_Error ("the sum of weights is not a finite value");
         return;
      end if;
      D := X - S.Mean;
      M := S.Mean + D * (W / Sw);
      S.M2 := S.M2 + W * D * (X - M);
      S.Mean := M;
      S.Sum_Weights := Sw;
      S.Sum_Weights2 := Sw2;
      S.N := N;
   end Push;

   procedure Merge
     (S : in out Running_Weighted; Other : Running_Weighted; Fault : out Error)
   is
      Total : Count;
      Sw    : Real;
      Shift : Real;
   begin
      Fault := (Kind => Ok);
      if Other.N = 0 then
         return;
      elsif S.N = 0 then
         S := Other;
         return;
      end if;
      Total := S.N + Other.N;
      Sw := S.Sum_Weights + Other.Sum_Weights;
      if Total >= Limit then
         Fault := Too_Many;
         return;
      elsif not Ops.Is_Finite (Sw) then
         Fault := No_Value_Error ("the sum of weights is not a finite value");
         return;
      end if;
      Shift := Other.Mean - S.Mean;
      S.M2 :=
        S.M2
        + Other.M2
        + Shift * Shift * (S.Sum_Weights * (Other.Sum_Weights / Sw));
      S.Mean := S.Mean + Shift * (Other.Sum_Weights / Sw);
      S.Sum_Weights2 := S.Sum_Weights2 + Other.Sum_Weights2;
      S.Sum_Weights := Sw;
      S.N := Total;
   end Merge;

   function Mean (S : Running_Weighted) return Result
   is (if S.N < 1 then Too_Few else Support.Finite_Value (S.Mean));

   function Variance (S : Running_Weighted) return Result
   is (if S.N < 1
       then Too_Few
       else Support.Finite_Value (S.M2 / S.Sum_Weights));

   procedure Reset (S : out Running_Weighted) is
   begin
      S := (others => <>);
   end Reset;

   procedure Push
     (S : in out Running_Covariance; X, Y : Real; Fault : out Error)
   is
      N      : constant Count := S.N + 1;
      Nf     : constant Real := Real (N);
      Dx, Dy : Real;
   begin
      Fault := (Kind => Ok);
      if not Ops.Is_Finite (X) then
         Fault := Not_Finite ("x");
      elsif not Ops.Is_Finite (Y) then
         Fault := Not_Finite ("y");
      elsif N >= Limit then
         Fault := Too_Many;
      else
         Dx := X - S.Mx;
         Dy := Y - S.My;
         S.Mx := S.Mx + Dx / Nf;
         S.My := S.My + Dy / Nf;
         S.Sxx := S.Sxx + Dx * (X - S.Mx);
         S.Syy := S.Syy + Dy * (Y - S.My);
         S.Sxy := S.Sxy + Dx * (Y - S.My);
         S.N := N;
      end if;
   end Push;

   procedure Merge
     (S     : in out Running_Covariance;
      Other : Running_Covariance;
      Fault : out Error)
   is
      Total        : Count;
      N, Na, Nb, F : Real;
      Dx, Dy       : Real;
   begin
      Fault := (Kind => Ok);
      if Other.N = 0 then
         return;
      elsif S.N = 0 then
         S := Other;
         return;
      end if;
      Total := S.N + Other.N;
      if Total >= Limit then
         Fault := Too_Many;
         return;
      end if;
      N := Real (Total);
      Na := Real (S.N);
      Nb := Real (Other.N);
      Dx := Other.Mx - S.Mx;
      Dy := Other.My - S.My;
      F := Na * (Nb / N);
      S.Sxx := S.Sxx + Other.Sxx + Dx * Dx * F;
      S.Syy := S.Syy + Other.Syy + Dy * Dy * F;
      S.Sxy := S.Sxy + Other.Sxy + Dx * Dy * F;
      S.Mx := S.Mx + Dx * (Nb / N);
      S.My := S.My + Dy * (Nb / N);
      S.N := Total;
   end Merge;

   function Covariance (S : Running_Covariance) return Result
   is (if S.N < 2
       then Too_Few
       else Support.Finite_Value (S.Sxy / (Real (S.N) - 1.0)));

   function Correlation (S : Running_Covariance) return Result is
      R : Real;
   begin
      if S.N < 2 then
         return Too_Few;
      elsif S.Sxx <= 0.0 or else S.Syy <= 0.0 then
         return
           Failed
             (No_Value_Error ("a correlation needs two inputs that vary"));
      end if;
      R := S.Sxy / (Ops.Sqrt (S.Sxx) * Ops.Sqrt (S.Syy));
      return Support.Finite_Value (Ops.Max (Ops.Min (R, 1.0), -1.0));
   end Correlation;

   function Slope (S : Running_Covariance) return Result
   is (if S.N < 2
       then Too_Few
       elsif S.Sxx <= 0.0
       then Failed (No_Value_Error ("a slope needs x values that vary"))
       else Support.Finite_Value (S.Sxy / S.Sxx));

   function Intercept (S : Running_Covariance) return Result is
      B : constant Result := Slope (S);
   begin
      if B.Fault.Kind /= Ok then
         return B;
      end if;
      return Support.Finite_Value (S.My - B.Value * S.Mx);
   end Intercept;

   procedure Reset (S : out Running_Covariance) is
   begin
      S := (others => <>);
   end Reset;

   procedure Create
     (S : out Exponential_Moments; Alpha : Real; Fault : out Error) is
   begin
      S := (others => <>);
      Fault := (Kind => Ok);
      if not Ops.Is_Finite (Alpha) or else Alpha <= 0.0 or else Alpha > 1.0
      then
         Fault := Invalid ("alpha", "must be finite, above 0 and at most 1");
      else
         S.Alpha := Alpha;
      end if;
   end Create;

   procedure Push (S : in out Exponential_Moments; X : Real; Fault : out Error)
   is
      D : Real;
   begin
      Fault := (Kind => Ok);
      if not Ops.Is_Finite (X) then
         Fault := Not_Finite ("x");
      elsif S.N + 1 >= Limit then
         Fault := Too_Many;
      else
         if S.N = 0 then
            S.Mean := X;
            S.Var := 0.0;
         else
            D := X - S.Mean;
            S.Mean := S.Mean + S.Alpha * D;
            S.Var := (1.0 - S.Alpha) * (S.Var + S.Alpha * D * D);
         end if;
         S.N := S.N + 1;
      end if;
   end Push;

   function Mean (S : Exponential_Moments) return Result
   is (if S.N < 1 then Too_Few else Support.Finite_Value (S.Mean));

   function Variance (S : Exponential_Moments) return Result
   is (if S.N < 1 then Too_Few else Support.Finite_Value (S.Var));

   function Standard_Deviation (S : Exponential_Moments) return Result is
      V : constant Result := Variance (S);
   begin
      if V.Fault.Kind /= Ok then
         return V;
      end if;
      return (Fault => (Kind => Ok), Value => Ops.Sqrt (V.Value));
   end Standard_Deviation;

   procedure Reset (S : in out Exponential_Moments) is
   begin
      S.N := 0;
      S.Mean := 0.0;
      S.Var := 0.0;
   end Reset;
   procedure Push_Slice
     (S : in out Running_Covariance; Xs, Ys : Vector; Fault : out Error)
   is
      Copy : Running_Covariance := S;
   begin
      Fault := (Kind => Ok);
      if Xs'Length /= Ys'Length then
         Fault := Invalid ("y", "must have the length of x");
         return;
      end if;
      for I in 0 .. Xs'Length - 1 loop
         Push (Copy, Xs (Xs'First + I), Ys (Ys'First + I), Fault);
         if Fault.Kind /= Ok then
            return;
         end if;
      end loop;
      S := Copy;
   end Push_Slice;

   procedure Push_Slice
     (S : in out Exponential_Moments; Xs : Vector; Fault : out Error)
   is
      Copy : Exponential_Moments := S;
   begin
      Fault := (Kind => Ok);
      for X of Xs loop
         Push (Copy, X, Fault);
         if Fault.Kind /= Ok then
            return;
         end if;
      end loop;
      S := Copy;
   end Push_Slice;
   procedure Push_Slice
     (S : in out Running_Weighted; Xs, Weights : Vector; Fault : out Error) is
   begin
      Fault := (Kind => Ok);
      if Xs'Length /= Weights'Length then
         Fault := Invalid ("weights", "must have the length of data");
         return;
      end if;
      for I in Xs'Range loop
         Push (S, Xs (I), Weights (Weights'First + I - Xs'First), Fault);
         exit when Fault.Kind /= Ok;
      end loop;
   end Push_Slice;
end Ricemath_Descriptive_Stats.Streaming;
