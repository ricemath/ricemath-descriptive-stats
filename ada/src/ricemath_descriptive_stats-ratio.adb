with Ada.Numerics;
with Ada.Numerics.Generic_Elementary_Functions;
with Ricemath_Descriptive_Stats.Float_Ops;
with Ricemath_Descriptive_Stats.Sums;

package body Ricemath_Descriptive_Stats.Ratio
  with
    SPARK_Mode => Off  --  Floating arithmetic is not modeled by proof tools.
is
   package Ops is new Ricemath_Descriptive_Stats.Float_Ops (Real);
   package Acc is new Ricemath_Descriptive_Stats.Sums (Real);
   package Math64 is new
     Ada.Numerics.Generic_Elementary_Functions (Long_Float);

   --  Standard errors of the means, their correlation, the degrees of freedom.
   type Parts is record
      Mx, My, Sx, Sy, Rho, DF : Real;
   end record;
   type Roots is record
      Small, Large : Real;
   end record;

   function Fail (E : Error) return Result;
   function Fail (E : Error) return Result
   is (Kind => Failed, Fault => E, others => <>);

   --  ln Gamma(z) for z > 0: recurrence up to 15, then the Stirling series.
   function Log_Gamma (Z : Long_Float) return Long_Float;
   function Log_Gamma (Z : Long_Float) return Long_Float is
      X   : Long_Float := Z;
      S   : Long_Float := 0.0;
      Inv : Long_Float;
      I2  : Long_Float;
   begin
      while X < 15.0 loop
         S := S + Math64.Log (X);
         X := X + 1.0;
      end loop;
      Inv := 1.0 / X;
      I2 := Inv * Inv;
      return
        (X - 0.5)
        * Math64.Log (X)
        - X
        + 0.5 * Math64.Log (2.0 * Ada.Numerics.Pi)
        + Inv
          * (1.0
             / 12.0
             - I2 * (1.0 / 360.0 - I2 * (1.0 / 1260.0 - I2 / 1680.0)))
        - S;
   end Log_Gamma;

   function Cf_Eval (A, B, X : Long_Float; Terms : Positive) return Long_Float;
   function Cf_Eval (A, B, X : Long_Float; Terms : Positive) return Long_Float
   is
      G : Long_Float := 1.0;
      M : Long_Float;
      C : Long_Float;
   begin
      for K in reverse 1 .. Terms loop
         M := Long_Float (K / 2);
         if K mod 2 = 0 then
            C := M * (B - M) * X / ((A + M + M - 1.0) * (A + M + M));
         else
            C :=
              -((A + M) * (A + B + M) * X) / ((A + M + M) * (A + M + M + 1.0));
         end if;
         G := 1.0 + C / G;
      end loop;
      return 1.0 / G;
   end Cf_Eval;

   function Cf_Value (A, B, X : Long_Float) return Long_Float;
   function Cf_Value (A, B, X : Long_Float) return Long_Float is
      Terms : Positive := 16;
      Prev  : Long_Float := Cf_Eval (A, B, X, Terms);
      Cur   : Long_Float;
   begin
      while Terms < 16_384 loop
         Terms := Terms * 2;
         Cur := Cf_Eval (A, B, X, Terms);
         exit when
           abs (Cur - Prev) <= 4.0 * Long_Float'Model_Epsilon * abs Cur;
         Prev := Cur;
      end loop;
      return (if Terms >= 16_384 then Prev else Cur);
   end Cf_Value;

   --  Regularized incomplete beta I_x(a, b); xc = 1 - x is given exactly.
   function Inc_Beta (A, B, X, Xc : Long_Float) return Long_Float;
   function Inc_Beta (A, B, X, Xc : Long_Float) return Long_Float is
      Front : Long_Float;
   begin
      if X <= 0.0 then
         return 0.0;
      elsif Xc <= 0.0 then
         return 1.0;
      end if;
      Front :=
        Math64.Exp
          ((Log_Gamma (A + B) - Log_Gamma (A) - Log_Gamma (B))
           + A * Math64.Log (X)
           + B * Math64.Log (Xc));
      if X < (A + 1.0) / (A + B + 2.0) then
         return Front / A * Cf_Value (A, B, X);
      end if;
      return 1.0 - Front / B * Cf_Value (B, A, Xc);
   end Inc_Beta;

   function Student_Two_Sided_P (T, DF : Long_Float) return Long_Float;
   function Student_Two_Sided_P (T, DF : Long_Float) return Long_Float is
      T2 : constant Long_Float := T * T;
      S  : constant Long_Float := DF + T2;
   begin
      if T2 = 0.0 then
         return 1.0;
      end if;
      return Inc_Beta (DF * 0.5, 0.5, DF / S, T2 / S);
   end Student_Two_Sided_P;

   --  The t with P(|T| > t) = 1 - Level: doubling, then bisection.
   function Student_Quantile (DF, Level : Long_Float) return Long_Float;
   function Student_Quantile (DF, Level : Long_Float) return Long_Float is
      Target : constant Long_Float := 1.0 - Level;
      Lo     : Long_Float := 0.0;
      Hi     : Long_Float := 1.0;
      Mid    : Long_Float;
   begin
      for Step in 1 .. 1_100 loop
         exit when Student_Two_Sided_P (Hi, DF) < Target;
         Lo := Hi;
         Hi := Hi * 2.0;
      end loop;
      for Step in 1 .. 200 loop
         Mid := Lo / 2.0 + Hi / 2.0;
         exit when Mid <= Lo or else Mid >= Hi;
         if Student_Two_Sided_P (Mid, DF) < Target then
            Hi := Mid;
         else
            Lo := Mid;
         end if;
      end loop;
      return Lo / 2.0 + Hi / 2.0;
   end Student_Quantile;

   --  The roots of a r**2 - 2 b r + c as (small, large), without cancellation.
   function Quadratic_Roots (A, B, C, Root_D : Real) return Roots;
   function Quadratic_Roots (A, B, C, Root_D : Real) return Roots is
      Q      : constant Real := (if B < 0.0 then B - Root_D else B + Root_D);
      R1, R2 : Real;
   begin
      if Q = 0.0 then
         return (0.0, 0.0);
      end if;
      R1 := Q / A;
      R2 := C / Q;
      return (if R1 <= R2 then (R1, R2) else (R2, R1));
   end Quadratic_Roots;

   function Fieller (P : Parts; Confidence : Real) return Result;
   function Fieller (P : Parts; Confidence : Real) return Result is
      Ratio, T, S, Mx, My, Sx, Sy, C, T2, A, B, Cc, Q, Det, Dh : Real;
      R                                                        : Roots;
   begin
      if P.My = 0.0 then
         return
           Fail
             (No_Value_Error
                ("the mean of y is zero, so the ratio is not defined"));
      end if;
      Ratio := P.Mx / P.My;
      if not Ops.Is_Finite (Ratio) then
         return Fail (No_Value_Error ("the ratio is not finite"));
      end if;
      T :=
        Real (Student_Quantile (Long_Float (P.DF), Long_Float (Confidence)));
      if not Ops.Is_Finite (T) then
         return Fail (No_Value_Error ("the t quantile is not finite"));
      end if;
      if P.Sx = 0.0 and then P.Sy = 0.0 then
         return
           (Kind       => Bounded,
            Fault      => (Kind => Ok),
            Ratio      => Ratio,
            DF         => P.DF,
            T_Quantile => T,
            Lower      => Ratio,
            Upper      => Ratio);
      end if;
      S := Ops.Max (Ops.Max (abs P.Mx, abs P.My), Ops.Max (P.Sx, P.Sy));
      Mx := P.Mx / S;
      My := P.My / S;
      Sx := P.Sx / S;
      Sy := P.Sy / S;
      C := P.Rho * Sx * Sy;
      T2 := T * T;
      A := (My - T * Sy) * (My + T * Sy);
      B := Mx * My - T2 * C;
      Cc := (Mx - T * Sx) * (Mx + T * Sx);
      Q := Sx * Sx * My * My - 2.0 * C * Mx * My + Sy * Sy * Mx * Mx;
      Det := (1.0 - P.Rho) * (1.0 + P.Rho) * Sx * Sx * Sy * Sy;
      Dh := Q - T2 * Det;
      if A > 0.0 then
         R := Quadratic_Roots (A, B, Cc, T * Ops.Sqrt (Ops.Max (Dh, 0.0)));
         return
           (Kind       => Bounded,
            Fault      => (Kind => Ok),
            Ratio      => Ratio,
            DF         => P.DF,
            T_Quantile => T,
            Lower      => R.Small,
            Upper      => R.Large);
      elsif A < 0.0 then
         if Dh <= 0.0 then
            return
              (Kind       => Unlimited,
               Fault      => (Kind => Ok),
               Ratio      => Ratio,
               DF         => P.DF,
               T_Quantile => T);
         end if;
         R := Quadratic_Roots (A, B, Cc, T * Ops.Sqrt (Dh));
         return
           (Kind       => Outside,
            Fault      => (Kind => Ok),
            Ratio      => Ratio,
            DF         => P.DF,
            T_Quantile => T,
            Lower      => R.Small,
            Upper      => R.Large);
      elsif B > 0.0 then
         return
           (Kind           => At_Least,
            Fault          => (Kind => Ok),
            Ratio          => Ratio,
            DF             => P.DF,
            T_Quantile     => T,
            At_Least_Value => Cc / (2.0 * B));
      elsif B < 0.0 then
         return
           (Kind          => At_Most,
            Fault         => (Kind => Ok),
            Ratio         => Ratio,
            DF            => P.DF,
            T_Quantile    => T,
            At_Most_Value => Cc / (2.0 * B));
      elsif Cc <= 0.0 then
         return
           (Kind       => Unlimited,
            Fault      => (Kind => Ok),
            Ratio      => Ratio,
            DF         => P.DF,
            T_Quantile => T);
      end if;
      return Fail (No_Value_Error ("no ratio is accepted"));
   end Fieller;

   --  Welch degrees of freedom at the estimated ratio, from standard errors.
   function Welch_DF (Sx, Sy_Scaled, N1, N2 : Real) return Real;
   function Welch_DF (Sx, Sy_Scaled, N1, N2 : Real) return Real is
      M                       : constant Real := Ops.Max (Sx, Sy_Scaled);
      U, W, A, B, Tot, Wa, Wb : Real;
   begin
      if M = 0.0 then
         return N1 + N2 - 2.0;
      end if;
      U := Sx / M;
      W := Sy_Scaled / M;
      A := U * U;
      B := W * W;
      Tot := A + B;
      Wa := A / Tot;
      Wb := B / Tot;
      return 1.0 / (Wa * Wa / (N1 - 1.0) + Wb * Wb / (N2 - 1.0));
   end Welch_DF;

   function Summary_Core
     (Mean1, SD1, N1, Mean2, SD2, N2 : Real;
      Variance                       : Variances;
      Confidence                     : Real) return Result;
   function Summary_Core
     (Mean1, SD1, N1, Mean2, SD2, N2 : Real;
      Variance                       : Variances;
      Confidence                     : Real) return Result
   is
      Sx, Sy, DF, M, Sp, U, W : Real;
   begin
      if Variance = Welch then
         Sx := SD1 / Ops.Sqrt (N1);
         Sy := SD2 / Ops.Sqrt (N2);
         DF :=
           (if Mean2 = 0.0
            then N1 + N2 - 2.0
            else Welch_DF (Sx, abs (Mean1 / Mean2) * Sy, N1, N2));
      else
         DF := N1 + N2 - 2.0;
         M := Ops.Max (SD1, SD2);
         Sp := 0.0;
         if M /= 0.0 then
            U := SD1 / M;
            W := SD2 / M;
            Sp :=
              M * Ops.Sqrt (((N1 - 1.0) * U * U + (N2 - 1.0) * W * W) / DF);
         end if;
         Sx := Sp / Ops.Sqrt (N1);
         Sy := Sp / Ops.Sqrt (N2);
      end if;
      return
        Fieller
          ((Mx  => Mean1,
            My  => Mean2,
            Sx  => Sx,
            Sy  => Sy,
            Rho => 0.0,
            DF  => DF),
           Confidence);
   end Summary_Core;

   --  Two passes, compensated; divisor n - 1.
   procedure Mean_SD (V : Vector; N : Real; Mean, SD : out Real);
   procedure Mean_SD (V : Vector; N : Real; Mean, SD : out Real) is
      S, Q, C : Acc.Sum;
   begin
      for A of V loop
         Acc.Add (S, A);
      end loop;
      Mean := Acc.Value (S) / N;
      for A of V loop
         Acc.Add (Q, (A - Mean) * (A - Mean));
         Acc.Add (C, A - Mean);
      end loop;
      SD :=
        Ops.Sqrt
          (Ops.Max
             ((Acc.Value (Q) - Acc.Value (C) * Acc.Value (C) / N) / (N - 1.0),
              0.0));
   end Mean_SD;

   function Check_Sample (Name : String; V : Vector) return Error;
   function Check_Sample (Name : String; V : Vector) return Error is
   begin
      if V'Length < 2 then
         return Invalid (Name, "has too few values");
      end if;
      for A of V loop
         if not Ops.Is_Finite (A) then
            return
              Invalid
                (Name, "every value must be finite (no NaN, no infinity)");
         end if;
      end loop;
      if Long_Long_Integer (V'Length) >= 2**(Real'Machine_Mantissa) then
         return Invalid (Name, "has too many values for this type");
      end if;
      return (Kind => Ok);
   end Check_Sample;

   function Check_Confidence (C : Real) return Error;
   function Check_Confidence (C : Real) return Error
   is (if Ops.Is_Finite (C) and then C > 0.0 and then C < 1.0
       then (Kind => Ok)
       else Invalid ("confidence", "must be finite, above 0 and below 1"));

   function Ratio_Of_Means
     (X, Y : Vector; Variance : Variances; Confidence : Real) return Result
   is
      Fault          : Error := Check_Sample ("x", X);
      N1             : constant Real := Real (X'Length);
      N2             : constant Real := Real (Y'Length);
      M1, S1, M2, S2 : Real;
   begin
      if Fault.Kind = Ok then
         Fault := Check_Sample ("y", Y);
      end if;
      if Fault.Kind = Ok then
         Fault := Check_Confidence (Confidence);
      end if;
      if Fault.Kind /= Ok then
         return Fail (Fault);
      end if;
      Mean_SD (X, N1, M1, S1);
      Mean_SD (Y, N2, M2, S2);
      return Summary_Core (M1, S1, N1, M2, S2, N2, Variance, Confidence);
   end Ratio_Of_Means;

   function Ratio_Of_Means_From_Summary
     (Mean1      : Real;
      SD1        : Real;
      N1         : Natural;
      Mean2      : Real;
      SD2        : Real;
      N2         : Natural;
      Variance   : Variances;
      Confidence : Real) return Result
   is
      function Check_Value (Name : String; V : Real; Sd : Boolean) return Error
      is (if not Ops.Is_Finite (V)
          then Invalid (Name, "must be finite")
          elsif Sd and then V < 0.0
          then Invalid (Name, "must be finite and not negative")
          else (Kind => Ok));
      function Check_Count (Name : String; N : Natural) return Error
      is (if N < 2
          then Invalid (Name, "has too few values (at least 2)")
          elsif Long_Long_Integer (N) >= 2**(Real'Machine_Mantissa)
          then Invalid (Name, "has too many values for this type")
          else (Kind => Ok));
      Checks : constant array (1 .. 7) of Error :=
        [Check_Value ("mean1", Mean1, False),
         Check_Value ("sd1", SD1, True),
         Check_Count ("n1", N1),
         Check_Value ("mean2", Mean2, False),
         Check_Value ("sd2", SD2, True),
         Check_Count ("n2", N2),
         Check_Confidence (Confidence)];
   begin
      for E of Checks loop
         if E.Kind /= Ok then
            return Fail (E);
         end if;
      end loop;
      return
        Summary_Core
          (Mean1, SD1, Real (N1), Mean2, SD2, Real (N2), Variance, Confidence);
   end Ratio_Of_Means_From_Summary;

   function Ratio_Of_Means_Paired
     (X, Y : Vector; Confidence : Real) return Result
   is
      Fault                     : Error := Check_Sample ("x", X);
      N                         : constant Real := Real (X'Length);
      Mx, Sdx, My, Sdy, Rho, Rn : Real;
      Cov                       : Acc.Sum;
   begin
      if Fault.Kind = Ok then
         Fault := Check_Sample ("y", Y);
      end if;
      if Fault.Kind = Ok and then X'Length /= Y'Length then
         Fault := Invalid ("y", "must have the length of x");
      end if;
      if Fault.Kind = Ok then
         Fault := Check_Confidence (Confidence);
      end if;
      if Fault.Kind /= Ok then
         return Fail (Fault);
      end if;
      Mean_SD (X, N, Mx, Sdx);
      Mean_SD (Y, N, My, Sdy);
      for K in 0 .. X'Length - 1 loop
         Acc.Add (Cov, (X (X'First + K) - Mx) * (Y (Y'First + K) - My));
      end loop;
      Rho := 0.0;
      if Sdx > 0.0 and then Sdy > 0.0 then
         Rho :=
           Ops.Max
             (-1.0, Ops.Min (1.0, Acc.Value (Cov) / (N - 1.0) / Sdx / Sdy));
      end if;
      Rn := Ops.Sqrt (N);
      return
        Fieller
          ((Mx  => Mx,
            My  => My,
            Sx  => Sdx / Rn,
            Sy  => Sdy / Rn,
            Rho => Rho,
            DF  => N - 1.0),
           Confidence);
   end Ratio_Of_Means_Paired;
end Ricemath_Descriptive_Stats.Ratio;
