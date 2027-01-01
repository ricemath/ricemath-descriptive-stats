with Ada.Containers.Generic_Array_Sort;
with Ada.Numerics;
with Ada.Numerics.Generic_Elementary_Functions;

package body Ricemath_Descriptive_Stats.Hypothesis
  with
    SPARK_Mode => Off  --  Floating arithmetic is not modeled by proof tools.
is
   subtype F64 is Long_Float;
   package Math is new Ada.Numerics.Generic_Elementary_Functions (F64);

   Eps  : constant F64 := F64'Model_Epsilon;
   Tiny : constant F64 := 2.0**(-1022) / Eps;
   Pi   : constant F64 := Ada.Numerics.Pi;

   function Finite (V : F64) return Boolean
   is (V = V and then abs V <= F64'Last);

   function Fail (E : Error) return T_Result
   is (Fault => E, others => <>);

   --  Sum with a running compensation (Neumaier).
   type Sum is record
      S, C : F64 := 0.0;
   end record;

   procedure Add (A : in out Sum; X : F64);
   procedure Add (A : in out Sum; X : F64) is
      T : constant F64 := A.S + X;
   begin
      if abs A.S >= abs X then
         A.C := A.C + ((A.S - T) + X);
      else
         A.C := A.C + ((X - T) + A.S);
      end if;
      A.S := T;
   end Add;

   function Value (A : Sum) return F64
   is (A.S + A.C);

   --  ln Gamma (X) for X > 0: shift above 15, then the Stirling series.
   function Ln_Gamma (X : F64) return F64;
   function Ln_Gamma (X : F64) return F64 is
      Y    : F64 := X;
      Prod : F64 := 1.0;
   begin
      while Y < 15.0 loop
         Prod := Prod * Y;
         Y := Y + 1.0;
      end loop;
      declare
         Y2     : constant F64 := Y * Y;
         Series : constant F64 :=
           1.0
           / (12.0 * Y)
           - 1.0 / (360.0 * Y * Y2)
           + 1.0 / (1260.0 * Y * Y2 * Y2)
           - 1.0 / (1680.0 * Y * Y2 * Y2 * Y2)
           + 1.0 / (1188.0 * Y * Y2 * Y2 * Y2 * Y2);
      begin
         return
           (Y - 0.5)
           * Math.Log (Y)
           - Y
           + 0.5 * Math.Log (2.0 * Pi)
           + Series
           - Math.Log (Prod);
      end;
   end Ln_Gamma;

   function Protect (V : F64) return F64
   is (if abs V < Tiny then (if V < 0.0 then -Tiny else Tiny) else V);

   --  Regularized incomplete beta I_x (A, B), XC = 1 - x given exactly.
   function Inc_Beta (A, B, X, XC : F64) return F64;
   function Inc_Beta (A, B, X, XC : F64) return F64 is
      function Fraction (P, Q, Z : F64) return F64;
      function Fraction (P, Q, Z : F64) return F64 is
         C              : F64 := 1.0;
         D              : F64 := 1.0 / Protect (1.0 - (P + Q) * Z / (P + 1.0));
         H              : F64 := D;
         M, Twice, Term : F64;
      begin
         for K in 1 .. 100_000 loop
            M := F64 (K);
            Twice := 2.0 * M;
            Term := M * (Q - M) * Z / ((P + Twice - 1.0) * (P + Twice));
            D := 1.0 / Protect (1.0 + Term * D);
            C := Protect (1.0 + Term / C);
            H := H * (D * C);
            Term :=
              -(P + M) * (P + Q + M) * Z / ((P + Twice) * (P + Twice + 1.0));
            D := 1.0 / Protect (1.0 + Term * D);
            C := Protect (1.0 + Term / C);
            H := H * (D * C);
            exit when abs (D * C - 1.0) <= 4.0 * Eps;
         end loop;
         return H;
      end Fraction;
      Front : F64;
   begin
      if X <= 0.0 then
         return 0.0;
      elsif XC <= 0.0 then
         return 1.0;
      end if;
      Front :=
        Math.Exp
          (Ln_Gamma (A + B)
           - Ln_Gamma (A)
           - Ln_Gamma (B)
           + A * Math.Log (X)
           + B * Math.Log (XC));
      if X < (A + 1.0) / (A + B + 2.0) then
         return Front / A * Fraction (A, B, X);
      else
         return 1.0 - Front / B * Fraction (B, A, XC);
      end if;
   end Inc_Beta;

   function Student_Two_Sided (T, Df : F64) return F64 is
      T2 : constant F64 := T * T;
      S  : constant F64 := Df + T2;
   begin
      if T2 = 0.0 then
         return 1.0;
      elsif not Finite (T2) then
         return 0.0;
      end if;
      return Inc_Beta (Df * 0.5, 0.5, Df / S, T2 / S);
   end Student_Two_Sided;

   function Student_Quantile (Df, Level : F64) return F64 is
      Target : constant F64 := 1.0 - Level;
      Lo     : F64 := 0.0;
      Hi     : F64 := 1.0;
      Mid    : F64;
   begin
      for Unused in 1 .. 1100 loop
         exit when Student_Two_Sided (Hi, Df) < Target;
         Lo := Hi;
         Hi := Hi * 2.0;
      end loop;
      for Unused in 1 .. 200 loop
         Mid := Lo / 2.0 + Hi / 2.0;
         exit when Mid <= Lo or else Mid >= Hi;
         if Student_Two_Sided (Mid, Df) < Target then
            Hi := Mid;
         else
            Lo := Mid;
         end if;
      end loop;
      return Lo / 2.0 + Hi / 2.0;
   end Student_Quantile;

   --  Lower and upper tails of the F distribution.
   procedure F_Tails (F, D1, D2 : F64; Lower, Upper : out F64);
   procedure F_Tails (F, D1, D2 : F64; Lower, Upper : out F64) is
      S : F64;
   begin
      if F <= 0.0 then
         Lower := 0.0;
         Upper := 1.0;
         return;
      end if;
      S := D2 + D1 * F;
      Lower := Inc_Beta (D1 * 0.5, D2 * 0.5, D1 * F / S, D2 / S);
      Upper := Inc_Beta (D2 * 0.5, D1 * 0.5, D2 / S, D1 * F / S);
   end F_Tails;

   function F_Sf (F, D1, D2 : F64) return F64;
   function F_Sf (F, D1, D2 : F64) return F64 is
      Lower, Upper : F64;
   begin
      if F <= 0.0 then
         return 1.0;
      elsif not Finite (F) then
         return 0.0;
      end if;
      F_Tails (F, D1, D2, Lower, Upper);
      return Upper;
   end F_Sf;

   --  Upper tail of the chi-square distribution.
   function Chi_Square_Sf (X0, Df : F64) return F64 is
      A     : constant F64 := Df * 0.5;
      X     : constant F64 := X0 * 0.5;
      Front : F64;
   begin
      if X0 <= 0.0 then
         return 1.0;
      end if;
      Front := Math.Exp (A * Math.Log (X) - X - Ln_Gamma (A));
      if X < A + 1.0 then
         declare
            Term  : F64 := 1.0 / A;
            Total : F64 := Term;
            N     : F64 := 0.0;
         begin
            for Unused in 1 .. 100_000 loop
               N := N + 1.0;
               Term := Term * X / (A + N);
               Total := Total + Term;
               exit when Term <= Eps * Total;
            end loop;
            return F64'Max (1.0 - Front * Total, 0.0);
         end;
      end if;
      declare
         function Eval (Terms : Positive) return F64;
         function Eval (Terms : Positive) return F64 is
            K : F64 := F64 (Terms);
            J : F64;
            T : F64 := X + K + K + 1.0 - A;
         begin
            while K > 0.0 loop
               J := K;
               K := K - 1.0;
               T := X + K + K + 1.0 - A - J * (J - A) / T;
            end loop;
            return Front / T;
         end Eval;
         Terms : Positive := 16;
         Prev  : F64 := Eval (Terms);
         Cur   : F64;
      begin
         while Terms < 16_384 loop
            Terms := Terms * 2;
            Cur := Eval (Terms);
            exit when abs (Cur - Prev) <= 4.0 * Eps * abs Cur;
            Prev := Cur;
         end loop;
         return (if Terms < 16_384 then Cur else Prev);
      end;
   end Chi_Square_Sf;

   function Clamp (V : F64) return F64
   is (F64'Min (F64'Max (V, 0.0), 1.0));

   function Check_Confidence (C : Real) return Error
   is (if Finite (F64 (C)) and then C > 0.0 and then C < 1.0
       then (Kind => Ok)
       else Invalid ("confidence", "must be finite, above 0 and below 1"));

   function Check_Values (Name : String; V : Vector) return Error;
   function Check_Values (Name : String; V : Vector) return Error is
   begin
      if V'Length < 2 then
         return Invalid (Name, "has too few values (at least 2)");
      end if;
      for E of V loop
         if not Finite (F64 (E)) then
            return Invalid (Name, "has a value that is not finite");
         end if;
      end loop;
      return (Kind => Ok);
   end Check_Values;

   --  Mean and sample variance by the corrected two-pass method.
   procedure Mean_Var (V : Vector; Mean, Var : out F64);
   procedure Mean_Var (V : Vector; Mean, Var : out F64) is
      N    : constant F64 := F64 (V'Length);
      S    : Sum;
      Q, C : Sum;
      M, D : F64;
   begin
      for E of V loop
         Add (S, F64 (E));
      end loop;
      M := Value (S) / N;
      for E of V loop
         D := F64 (E) - M;
         Add (Q, D * D);
         Add (C, D);
      end loop;
      Mean := M + Value (C) / N;
      Var := (Value (Q) - Value (C) * Value (C) / N) / (N - 1.0);
   end Mean_Var;

   function Finish
     (Est, Se, Df : F64; Confidence : Real; Null_Value : F64) return T_Result;
   function Finish
     (Est, Se, Df : F64; Confidence : Real; Null_Value : F64) return T_Result
   is
      T                              : constant F64 := (Est - Null_Value) / Se;
      Half, P_Less, P_Greater, P2, Q : F64;
   begin
      if not (Finite (T) and then Finite (Df) and then Finite (Se)) then
         return Fail (No_Value_Error ("the statistic is not finite"));
      end if;
      Half := 0.5 * Student_Two_Sided (T, Df);
      if T < 0.0 then
         P_Less := Half;
         P_Greater := 1.0 - Half;
      else
         P_Less := 1.0 - Half;
         P_Greater := Half;
      end if;
      P2 := 2.0 * (if P_Less < P_Greater then P_Less else P_Greater);
      Q := Student_Quantile (Df, F64 (Confidence));
      return
        (Fault          => (Kind => Ok),
         Statistic      => Real (T),
         DF             => Real (Df),
         P_Two_Sided    => Real (P2),
         P_Less         => Real (P_Less),
         P_Greater      => Real (P_Greater),
         Estimate       => Real (Est),
         Standard_Error => Real (Se),
         CI_Low         => Real (Est - Q * Se),
         CI_High        => Real (Est + Q * Se));
   end Finish;

   function One_Core
     (Mean, Var, N, Mu0 : F64; Confidence : Real) return T_Result;
   function One_Core
     (Mean, Var, N, Mu0 : F64; Confidence : Real) return T_Result is
   begin
      if Var <= 0.0 then
         return Fail (No_Value_Error ("the standard deviation is zero"));
      end if;
      return Finish (Mean, Math.Sqrt (Var / N), N - 1.0, Confidence, Mu0);
   end One_Core;

   function T_Test_One_Sample
     (X : Vector; Mu0, Confidence : Real) return T_Result
   is
      E    : Error := Check_Values ("x", X);
      M, V : F64;
   begin
      if E.Kind = Ok and then not Finite (F64 (Mu0)) then
         E := Invalid ("mu0", "must be finite");
      end if;
      if E.Kind = Ok then
         E := Check_Confidence (Confidence);
      end if;
      if E.Kind /= Ok then
         return Fail (E);
      end if;
      Mean_Var (X, M, V);
      return One_Core (M, V, F64 (X'Length), F64 (Mu0), Confidence);
   end T_Test_One_Sample;

   function T_Test_Paired (X, Y : Vector; Confidence : Real) return T_Result is
      E    : Error := Check_Values ("x", X);
      M, V : F64;
   begin
      if E.Kind = Ok then
         E := Check_Values ("y", Y);
      end if;
      if E.Kind = Ok and then X'Length /= Y'Length then
         E := Invalid ("y", "must have the length of x");
      end if;
      if E.Kind = Ok then
         E := Check_Confidence (Confidence);
      end if;
      if E.Kind /= Ok then
         return Fail (E);
      end if;
      declare
         D : Vector (1 .. X'Length);
      begin
         for I in D'Range loop
            D (I) :=
              Real (F64 (X (X'First + I - 1)) - F64 (Y (Y'First + I - 1)));
         end loop;
         Mean_Var (D, M, V);
      end;
      return One_Core (M, V, F64 (X'Length), 0.0, Confidence);
   end T_Test_Paired;

   function Check_Summary
     (Name_Mean, Name_Sd, Name_N : String; Mean, SD : Real; N : Natural)
      return Error;
   function Check_Summary
     (Name_Mean, Name_Sd, Name_N : String; Mean, SD : Real; N : Natural)
      return Error is
   begin
      if not Finite (F64 (Mean)) then
         return Invalid (Name_Mean, "must be finite");
      elsif not Finite (F64 (SD)) or else SD < 0.0 then
         return Invalid (Name_Sd, "must be finite and not negative");
      elsif N < 2 then
         return Invalid (Name_N, "has too few values (at least 2)");
      end if;
      return (Kind => Ok);
   end Check_Summary;

   function T_Test_One_Sample_From_Summary
     (Mean, SD : Real; N : Natural; Mu0, Confidence : Real) return T_Result
   is
      E : Error := Check_Summary ("mean", "sd", "n", Mean, SD, N);
   begin
      if E.Kind = Ok and then not Finite (F64 (Mu0)) then
         E := Invalid ("mu0", "must be finite");
      end if;
      if E.Kind = Ok then
         E := Check_Confidence (Confidence);
      end if;
      if E.Kind /= Ok then
         return Fail (E);
      end if;
      return
        One_Core
          (F64 (Mean), F64 (SD) * F64 (SD), F64 (N), F64 (Mu0), Confidence);
   end T_Test_One_Sample_From_Summary;

   function Two_Core
     (M1, V1, N1, M2, V2, N2 : F64; How : Variances; Confidence : Real)
      return T_Result;
   function Two_Core
     (M1, V1, N1, M2, V2, N2 : F64; How : Variances; Confidence : Real)
      return T_Result
   is
      Se, Df : F64;
   begin
      if V1 <= 0.0 and then V2 <= 0.0 then
         return
           Fail
             (No_Value_Error
                ("the standard deviation of every group is zero"));
      end if;
      if How = Welch then
         declare
            A : constant F64 := V1 / N1;
            B : constant F64 := V2 / N2;
            S : constant F64 := A + B;
         begin
            Se := Math.Sqrt (S);
            Df := S * S / (A * A / (N1 - 1.0) + B * B / (N2 - 1.0));
         end;
      else
         Df := N1 + N2 - 2.0;
         Se :=
           Math.Sqrt
             (((N1 - 1.0) * V1 + (N2 - 1.0) * V2)
              / Df
              * (1.0 / N1 + 1.0 / N2));
      end if;
      return Finish (M1 - M2, Se, Df, Confidence, 0.0);
   end Two_Core;

   function T_Test_Two_Sample
     (X, Y : Vector; How : Variances; Confidence : Real) return T_Result
   is
      E              : Error := Check_Values ("x", X);
      M1, V1, M2, V2 : F64;
   begin
      if E.Kind = Ok then
         E := Check_Values ("y", Y);
      end if;
      if E.Kind = Ok then
         E := Check_Confidence (Confidence);
      end if;
      if E.Kind /= Ok then
         return Fail (E);
      end if;
      Mean_Var (X, M1, V1);
      Mean_Var (Y, M2, V2);
      return
        Two_Core
          (M1, V1, F64 (X'Length), M2, V2, F64 (Y'Length), How, Confidence);
   end T_Test_Two_Sample;

   function T_Test_Two_Sample_From_Summary
     (Mean1, SD1 : Real;
      N1         : Natural;
      Mean2, SD2 : Real;
      N2         : Natural;
      How        : Variances;
      Confidence : Real) return T_Result
   is
      E : Error := Check_Summary ("mean1", "sd1", "n1", Mean1, SD1, N1);
   begin
      if E.Kind = Ok then
         E := Check_Summary ("mean2", "sd2", "n2", Mean2, SD2, N2);
      end if;
      if E.Kind = Ok then
         E := Check_Confidence (Confidence);
      end if;
      if E.Kind /= Ok then
         return Fail (E);
      end if;
      return
        Two_Core
          (F64 (Mean1),
           F64 (SD1) * F64 (SD1),
           F64 (N1),
           F64 (Mean2),
           F64 (SD2) * F64 (SD2),
           F64 (N2),
           How,
           Confidence);
   end T_Test_Two_Sample_From_Summary;

   procedure Pooled (X, Y : Vector; Diff, Sp, N1, N2 : out F64; E : out Error);
   procedure Pooled (X, Y : Vector; Diff, Sp, N1, N2 : out F64; E : out Error)
   is
      M1, V1, M2, V2, Sp2 : F64;
   begin
      Diff := 0.0;
      Sp := 1.0;
      N1 := 0.0;
      N2 := 0.0;
      E := Check_Values ("x", X);
      if E.Kind = Ok then
         E := Check_Values ("y", Y);
      end if;
      if E.Kind /= Ok then
         return;
      end if;
      N1 := F64 (X'Length);
      N2 := F64 (Y'Length);
      Mean_Var (X, M1, V1);
      Mean_Var (Y, M2, V2);
      Sp2 := ((N1 - 1.0) * V1 + (N2 - 1.0) * V2) / (N1 + N2 - 2.0);
      if Sp2 <= 0.0 then
         E := No_Value_Error ("the pooled standard deviation is zero");
         return;
      end if;
      Diff := M1 - M2;
      Sp := Math.Sqrt (Sp2);
   end Pooled;

   function Cohen_D (X, Y : Vector) return Value_Result is
      Diff, Sp, N1, N2 : F64;
      E                : Error;
   begin
      Pooled (X, Y, Diff, Sp, N1, N2, E);
      if E.Kind /= Ok then
         return (Fault => E, Value => 0.0);
      end if;
      return (Fault => (Kind => Ok), Value => Real (Diff / Sp));
   end Cohen_D;

   function Hedges_G (X, Y : Vector) return Value_Result is
      Diff, Sp, N1, N2 : F64;
      E                : Error;
   begin
      Pooled (X, Y, Diff, Sp, N1, N2, E);
      if E.Kind /= Ok then
         return (Fault => E, Value => 0.0);
      end if;
      return
        (Fault => (Kind => Ok),
         Value => Real (Diff / Sp * (1.0 - 3.0 / (4.0 * (N1 + N2) - 9.0))));
   end Hedges_G;

   function Anova_Fail (E : Error) return Anova_Result
   is (Fault => E, others => <>);

   function Anova_Finish
     (Ssb0, Ssw0 : F64; K, Total : Natural) return Anova_Result;
   function Anova_Finish
     (Ssb0, Ssw0 : F64; K, Total : Natural) return Anova_Result
   is
      Dfb  : constant F64 := F64 (K - 1);
      Dfw  : constant F64 := F64 (Total - K);
      Sst  : constant F64 := Ssb0 + Ssw0;
      Msb  : constant F64 := Ssb0 / Dfb;
      Msw  : constant F64 := Ssw0 / Dfw;
      F, P : F64;
   begin
      if not (Finite (Ssb0) and then Finite (Ssw0) and then Finite (Sst)) then
         return Anova_Fail (No_Value_Error ("the sum of squares overflows"));
      elsif Sst = 0.0 then
         return Anova_Fail (No_Value_Error ("all values are equal"));
      end if;
      if Ssw0 = 0.0 then
         F := F64'Last;
         P := 0.0;
      else
         F := Msb / Msw;
         P := Clamp (F_Sf (F, Dfb, Dfw));
      end if;
      if not (Finite (Msb) and then Finite (Msw)) then
         return Anova_Fail (No_Value_Error ("the result is not finite"));
      end if;
      return
        (Fault         => (Kind => Ok),
         SS_Between    => Real (Ssb0),
         SS_Within     => Real (Ssw0),
         SS_Total      => Real (Sst),
         DF_Between    => Real (Dfb),
         DF_Within     => Real (Dfw),
         MS_Between    => Real (Msb),
         MS_Within     => Real (Msw),
         F             => (if Ssw0 = 0.0 then Real'Last else Real (F)),
         P_Value       => Real (P),
         Eta_Squared   => Real (Ssb0 / Sst),
         Omega_Squared => Real ((Ssb0 - Dfb * Msw) / (Sst + Msw)));
   end Anova_Finish;

   function Check_Groups (Values : Vector; G : Sizes) return Error;
   function Check_Groups (Values : Vector; G : Sizes) return Error is
      Total : Natural := 0;
   begin
      if G'Length < 2 then
         return Invalid ("groups", "needs at least 2 groups");
      end if;
      for S of G loop
         if S = 0 then
            return Invalid ("groups", "a group is empty");
         end if;
         if S > Values'Length - Total then
            return Invalid ("groups", "sizes do not add up to the values");
         end if;
         Total := Total + S;
      end loop;
      if Total /= Values'Length then
         return Invalid ("groups", "sizes do not add up to the values");
      end if;
      for E of Values loop
         if not Finite (F64 (E)) then
            return Invalid ("groups", "has a value that is not finite");
         end if;
      end loop;
      return (Kind => Ok);
   end Check_Groups;

   function Anova_One_Way
     (Values : Vector; Group_Sizes : Sizes) return Anova_Result
   is
      E : constant Error := Check_Groups (Values, Group_Sizes);
   begin
      if E.Kind /= Ok then
         return Anova_Fail (E);
      elsif Values'Length <= Group_Sizes'Length then
         return
           Anova_Fail (Invalid ("groups", "needs more values than groups"));
      end if;
      declare
         Shift        : constant F64 := F64 (Values (Values'First));
         N_All        : constant F64 := F64 (Values'Length);
         S, Fix       : Sum;
         Rough, Grand : F64;
         Ssb, Ssw     : Sum;
         At_Index     : Natural := Values'First;
      begin
         for V of Values loop
            Add (S, F64 (V) - Shift);
         end loop;
         Rough := Value (S) / N_All;
         for V of Values loop
            Add (Fix, F64 (V) - Shift - Rough);
         end loop;
         Grand := Rough + Value (Fix) / N_All;
         for Size of Group_Sizes loop
            declare
               G            : Vector renames
                 Values (At_Index .. At_Index + Size - 1);
               N            : constant F64 := F64 (Size);
               Sg, Cg, Q    : Sum;
               R, Mean_I, D : F64;
            begin
               for V of G loop
                  Add (Sg, F64 (V) - Shift);
               end loop;
               R := Value (Sg) / N;
               for V of G loop
                  Add (Cg, F64 (V) - Shift - R);
               end loop;
               Mean_I := R + Value (Cg) / N;
               for V of G loop
                  D := F64 (V) - Shift - Mean_I;
                  Add (Q, D * D);
               end loop;
               Add (Ssw, Value (Q));
               D := Mean_I - Grand;
               Add (Ssb, N * D * D);
               At_Index := At_Index + Size;
            end;
         end loop;
         return
           Anova_Finish
             (Value (Ssb), Value (Ssw), Group_Sizes'Length, Values'Length);
      end;
   end Anova_One_Way;

   function Anova_One_Way_From_Summary
     (N : Sizes; Mean, SD : Vector) return Anova_Result
   is
      K     : constant Natural := N'Length;
      Total : Natural := 0;
   begin
      if K < 2 then
         return
           Anova_Fail
             (Invalid ("n", "needs at least 2 groups, each with a value"));
      end if;
      for C of N loop
         if C = 0 then
            return
              Anova_Fail
                (Invalid ("n", "needs at least 2 groups, each with a value"));
         end if;
         Total := Total + C;
      end loop;
      if Mean'Length /= K then
         return
           Anova_Fail (Invalid ("mean", "must have the same length as n"));
      elsif SD'Length /= K then
         return
           Anova_Fail
             (Invalid ("sd", "must match n in length and be at least 0"));
      end if;
      for I in 1 .. K loop
         if not Finite (F64 (Mean (Mean'First + I - 1))) then
            return Anova_Fail (Invalid ("mean", "must be finite"));
         end if;
         declare
            S : constant F64 := F64 (SD (SD'First + I - 1));
         begin
            if not Finite (S) or else S < 0.0 then
               return
                 Anova_Fail
                   (Invalid
                      ("sd", "must match n in length and be at least 0"));
            end if;
         end;
      end loop;
      if Total <= K then
         return Anova_Fail (Invalid ("n", "needs more values than groups"));
      end if;
      declare
         Shift    : constant F64 := F64 (Mean (Mean'First));
         W        : Sum;
         Ssb, Ssw : Sum;
         Grand, D : F64;
      begin
         for I in 1 .. K loop
            Add
              (W,
               F64 (N (N'First + I - 1))
               * (F64 (Mean (Mean'First + I - 1)) - Shift));
         end loop;
         Grand := Value (W) / F64 (Total);
         for I in 1 .. K loop
            declare
               C : constant F64 := F64 (N (N'First + I - 1));
               S : constant F64 := F64 (SD (SD'First + I - 1));
            begin
               D := (F64 (Mean (Mean'First + I - 1)) - Shift) - Grand;
               Add (Ssb, C * D * D);
               Add (Ssw, (C - 1.0) * S * S);
            end;
         end loop;
         return Anova_Finish (Value (Ssb), Value (Ssw), K, Total);
      end;
   end Anova_One_Way_From_Summary;

   function F_Test_Variances (X, Y : Vector) return F_Result is
      E              : Error := Check_Values ("x", X);
      M1, V1, M2, V2 : F64;
      Stat, D1, D2   : F64;
      Lower, Upper   : F64;
   begin
      if E.Kind = Ok then
         E := Check_Values ("y", Y);
      end if;
      if E.Kind /= Ok then
         return (Fault => E, others => <>);
      end if;
      Mean_Var (X, M1, V1);
      Mean_Var (Y, M2, V2);
      if V2 <= 0.0 then
         return
           (Fault  => No_Value_Error ("the variance of y is zero"),
            others => <>);
      end if;
      Stat := V1 / V2;
      if not Finite (Stat) then
         return
           (Fault  => No_Value_Error ("the statistic is not finite"),
            others => <>);
      end if;
      D1 := F64 (X'Length) - 1.0;
      D2 := F64 (Y'Length) - 1.0;
      F_Tails (Stat, D1, D2, Lower, Upper);
      return
        (Fault       => (Kind => Ok),
         Statistic   => Real (Stat),
         DF1         => Real (D1),
         DF2         => Real (D2),
         P_Less      => Real (Lower),
         P_Greater   => Real (Upper),
         P_Two_Sided => Real (F64'Min (2.0 * F64'Min (Lower, Upper), 1.0)));
   end F_Test_Variances;

   function Bartlett_Core (N : Sizes; Var : Vector) return Bartlett_Result;
   function Bartlett_Core (N : Sizes; Var : Vector) return Bartlett_Result is
      K                                   : constant Natural := N'Length;
      Total                               : Natural := 0;
      Pooled_Sum, Logs, Recips            : Sum;
      Dfi, Dfw, Numerator, Corr, Stat, Df : F64;
   begin
      for I in 1 .. K loop
         Dfi := F64 (N (N'First + I - 1)) - 1.0;
         Total := Total + N (N'First + I - 1);
         Add (Pooled_Sum, Dfi * F64 (Var (Var'First + I - 1)));
         Add (Logs, Dfi * Math.Log (F64 (Var (Var'First + I - 1))));
         Add (Recips, 1.0 / Dfi);
      end loop;
      Dfw := F64 (Total) - F64 (K);
      Numerator := Dfw * Math.Log (Value (Pooled_Sum) / Dfw) - Value (Logs);
      Corr := 1.0 + (Value (Recips) - 1.0 / Dfw) / (3.0 * (F64 (K) - 1.0));
      Stat := Numerator / Corr;
      if not Finite (Stat) then
         return
           (Fault  => No_Value_Error ("the statistic is not finite"),
            others => <>);
      end if;
      Stat := F64'Max (Stat, 0.0);
      Df := F64 (K) - 1.0;
      return
        (Fault     => (Kind => Ok),
         Statistic => Real (Stat),
         DF        => Real (Df),
         P_Value   => Real (Chi_Square_Sf (Stat, Df)));
   end Bartlett_Core;

   function Bartlett
     (Values : Vector; Group_Sizes : Sizes) return Bartlett_Result
   is
      E : constant Error := Check_Groups (Values, Group_Sizes);
   begin
      if E.Kind /= Ok then
         return (Fault => E, others => <>);
      end if;
      declare
         Var      : Vector (1 .. Group_Sizes'Length);
         At_Index : Natural := Values'First;
         M, V     : F64;
         Index    : Natural := 0;
      begin
         for Size of Group_Sizes loop
            if Size < 2 then
               return
                 (Fault  =>
                    Invalid ("groups", "has too few values (at least 2)"),
                  others => <>);
            end if;
            Mean_Var (Values (At_Index .. At_Index + Size - 1), M, V);
            if V <= 0.0 then
               return
                 (Fault  => No_Value_Error ("a group has zero variance"),
                  others => <>);
            end if;
            Index := Index + 1;
            Var (Index) := Real (V);
            At_Index := At_Index + Size;
         end loop;
         return Bartlett_Core (Group_Sizes, Var);
      end;
   end Bartlett;

   function Bartlett_From_Summary
     (N : Sizes; Variance : Vector) return Bartlett_Result is
   begin
      if N'Length < 2 then
         return
           (Fault  => Invalid ("groups", "needs at least 2 groups"),
            others => <>);
      elsif N'Length /= Variance'Length then
         return
           (Fault  => Invalid ("variance", "must have the length of n"),
            others => <>);
      end if;
      for I in 1 .. N'Length loop
         if N (N'First + I - 1) < 2 then
            return
              (Fault  => Invalid ("n", "every size must be at least 2"),
               others => <>);
         end if;
         declare
            V : constant F64 := F64 (Variance (Variance'First + I - 1));
         begin
            if not (Finite (V) and then V > 0.0) then
               return
                 (Fault  => Invalid ("variance", "must be finite and above 0"),
                  others => <>);
            end if;
         end;
      end loop;
      return Bartlett_Core (N, Variance);
   end Bartlett_From_Summary;
   function Levene
     (Values      : Vector;
      Group_Sizes : Sizes;
      How         : Centre;
      Cut         : Real;
      Work        : in out Vector) return Levene_Result
   is
      procedure Sort is new
        Ada.Containers.Generic_Array_Sort (Positive, Real, Vector);
      E     : Error := Check_Groups (Values, Group_Sizes);
      First : Positive := Values'First;
      C     : Real;
      Trim  : Natural;
      A     : Anova_Result;
   begin
      if E.Kind = Ok and then Work'Length < Values'Length then
         E := Invalid ("work", "is too short");
      end if;
      if E.Kind = Ok
        and then How = Trimmed
        and then not (Cut >= 0.0 and Cut < 0.5)
      then
         E := Invalid ("centre", "trim fraction must be in zero to one half");
      end if;
      if E.Kind /= Ok then
         return (Fault => E, others => <>);
      end if;
      declare
         Z : Vector (Values'Range) := Values;
      begin
         for N of Group_Sizes loop
            Sort (Z (First .. First + N - 1));
            C := 0.0;
            if How = Group_Median then
               C := Z (First + N / 2);
               if N mod 2 = 0 then
                  C := C / 2.0 + Z (First + N / 2 - 1) / 2.0;
               end if;
            else
               Trim :=
                 (if How = Trimmed
                  then Natural (Real'Floor (Real (N) * Cut))
                  else 0);
               for I in First + Trim .. First + N - Trim - 1 loop
                  C := C + Z (I) / Real (N - 2 * Trim);
               end loop;
            end if;
            for I in First .. First + N - 1 loop
               Work (Work'First + I - Values'First) := abs (Values (I) - C);
            end loop;
            First := First + N;
         end loop;
      end;
      A :=
        Anova_One_Way
          (Work (Work'First .. Work'First + Values'Length - 1), Group_Sizes);
      return
        (Fault     => A.Fault,
         Statistic => A.F,
         Df1       => A.DF_Between,
         Df2       => A.DF_Within,
         P         => A.P_Value);
   end Levene;

   function Brown_Forsythe
     (Values : Vector; Group_Sizes : Sizes; Work : in out Vector)
      return Levene_Result is
   begin
      return Levene (Values, Group_Sizes, Group_Median, 0.0, Work);
   end Brown_Forsythe;

   function Kruskal_Wallis
     (Values : Vector; Group_Sizes : Sizes; Work : in out Vector)
      return Kruskal_Result
   is
      E                                 : Error :=
        Check_Groups (Values, Group_Sizes);
      N                                 : constant F64 := F64 (Values'Length);
      Less, Equal                       : Natural;
      Ties, Sum_Ranks, Stat, Correction : F64 := 0.0;
      First                             : Positive := Values'First;
   begin
      if E.Kind = Ok and then Work'Length < Values'Length then
         E := Invalid ("work", "is too short");
      end if;
      if E.Kind /= Ok then
         return (Fault => E, others => <>);
      end if;
      for I in Values'Range loop
         Less := 0;
         Equal := 0;
         for V of Values loop
            if V < Values (I) then
               Less := Less + 1;
            elsif V = Values (I) then
               Equal := Equal + 1;
            end if;
         end loop;
         Work (Work'First + I - Values'First) :=
           Real (Less) + Real (Equal + 1) / 2.0;
         Ties := Ties + F64 (Equal * Equal - 1);
      end loop;
      Correction := 1.0 - Ties / (N * N * N - N);
      if Correction <= 0.0 then
         return (Fault => No_Value_Error ("all values equal"), others => <>);
      end if;
      for Count of Group_Sizes loop
         Sum_Ranks := 0.0;
         for I in First .. First + Count - 1 loop
            Sum_Ranks :=
              Sum_Ranks + F64 (Work (Work'First + I - Values'First));
         end loop;
         Stat := Stat + Sum_Ranks * Sum_Ranks / F64 (Count);
         First := First + Count;
      end loop;
      Stat :=
        F64'Max
          (0.0,
           (12.0 * Stat / (N * (N + 1.0)) - 3.0 * (N + 1.0)) / Correction);
      return
        (Fault          => (Kind => Ok),
         H              => Real (Stat),
         Df             => Real (Group_Sizes'Length - 1),
         P_Value        =>
           Real (Chi_Square_Sf (Stat, F64 (Group_Sizes'Length - 1))),
         Tie_Correction => Real (Correction));
   end Kruskal_Wallis;
end Ricemath_Descriptive_Stats.Hypothesis;
