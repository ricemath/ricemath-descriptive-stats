with Ada.Containers.Generic_Array_Sort;
with Ricemath_Descriptive_Stats.Float_Ops;
with Ricemath_Descriptive_Stats.Sums;
with Ricemath_Descriptive_Stats.Wilcoxon;

package body Ricemath_Descriptive_Stats.Censored
  with
    SPARK_Mode => Off  --  Floating arithmetic is not modeled by proof tools.
is
   package Ops is new Ricemath_Descriptive_Stats.Float_Ops (Real);
   package Sums is new Ricemath_Descriptive_Stats.Sums (Real);
   package W is new Ricemath_Descriptive_Stats.Wilcoxon (Real);
   package W64 is new Ricemath_Descriptive_Stats.Wilcoxon (Long_Float);
   use Sums;

   function Cnt (N : Natural) return Real
   is (Real (N));

   function Check_Named
     (Name : String; V : Vector; Minimum : Natural) return Error
   is (if V'Length < Minimum
       then Invalid (Name, "has too few values")
       elsif (for some E of V => not Ops.Is_Finite (E))
       then Invalid (Name, "every value must be finite (no NaN, no infinity)")
       elsif Long_Long_Integer (V'Length) >= 2**Real'Machine_Mantissa
       then Invalid (Name, "has too many values for this type")
       else (Kind => Ok));

   function Check_Flags
     (Values, Detected : Natural; Name : String) return Error
   is (if Values = Detected
       then (Kind => Ok)
       else Invalid (Name, "must have the length of the values"));

   --  One pooled sample: the first M entries are the x sample.
   type Pool (Total : Natural) is record
      M    : Natural;
      Vals : Vector (1 .. Total);
      Det  : Flags (1 .. Total);
   end record;

   function Make (X : Vector; XD : Flags; Y : Vector; YD : Flags) return Pool
;

   function Make (X : Vector; XD : Flags; Y : Vector; YD : Flags) return Pool
   is
      P : Pool (X'Length + Y'Length);
   begin
      P.M := X'Length;
      P.Vals (1 .. X'Length) := X;
      P.Vals (X'Length + 1 .. P.Total) := Y;
      P.Det (1 .. X'Length) := XD;
      P.Det (X'Length + 1 .. P.Total) := YD;
      return P;
   end Make;

   type Step is record
      Y              : Real;
      N1, N2, D1, D2 : Natural;
   end record;

   --  Write the pooled positions 1 .. Total in ascending order of value,
   --  then position, into Order (from its first slot).
   procedure Sort_Pool (P : Pool; Order : in out Order_Array);

   procedure Sort_Pool (P : Pool; Order : in out Order_Array) is
      F : constant Positive := Order'First;
      function Before (A, B : Natural) return Boolean
      is (P.Vals (A) < P.Vals (B)
          or else (P.Vals (A) = P.Vals (B) and then A < B));
      procedure Sort is new
        Ada.Containers.Generic_Array_Sort
          (Positive,
           Natural,
           Order_Array,
           Before);
   begin
      for I in 1 .. P.Total loop
         Order (F + I - 1) := I;
      end loop;
      Sort (Order (F .. F + P.Total - 1));
   end Sort_Pool;

   procedure Walk
     (P     : Pool;
      Order : Order_Array;
      Left  : Boolean;
      Visit : not null access procedure (St : Step))
;

   procedure Walk
     (P     : Pool;
      Order : Order_Array;
      Left  : Boolean;
      Visit : not null access procedure (St : Step))
   is
      F                : constant Positive := Order'First;
      N                : constant Natural := P.Total;
      function At_Pos (Q : Natural) return Natural
      is (Order (F + (if Left then N - 1 - Q else Q)));
      Passed1, Passed2 : Natural := 0;
      Q, Pos           : Natural := 0;
      V                : Real;
      C1, C2, D1, D2   : Natural;
   begin
      while Pos < N loop
         V := P.Vals (At_Pos (Pos));
         C1 := 0;
         C2 := 0;
         D1 := 0;
         D2 := 0;
         Q := Pos;
         while Q < N and then P.Vals (At_Pos (Q)) = V loop
            declare
               I   : constant Natural := At_Pos (Q);
               Det : constant Natural := (if P.Det (I) then 1 else 0);
            begin
               if I <= P.M then
                  C1 := C1 + 1;
                  D1 := D1 + Det;
               else
                  C2 := C2 + 1;
                  D2 := D2 + Det;
               end if;
            end;
            Q := Q + 1;
         end loop;
         if D1 + D2 > 0 then
            Visit
              ((Y  => (if Left then -V else V),
                N1 => P.M - Passed1,
                N2 => (N - P.M) - Passed2,
                D1 => D1,
                D2 => D2));
         end if;
         Passed1 := Passed1 + C1;
         Passed2 := Passed2 + C2;
         Pos := Q;
      end loop;
   end Walk;

   function Greenwood (N, D : Natural) return Real
   is (if N = D then 0.0 else Cnt (D) / (Cnt (N) * Cnt (N - D)));

   function Single_Check (Values : Vector; Detected : Flags) return Error;

   function Single_Check (Values : Vector; Detected : Flags) return Error is
      E : constant Error := Check_Named ("values", Values, 1);
   begin
      return
        (if E.Kind /= Ok
         then E
         else Check_Flags (Values'Length, Detected'Length, "detected"));
   end Single_Check;

   function Order_Check (Order : Order_Array; Need : Natural) return Error
   is (if Order'Length >= Need
       then (Kind => Ok)
       else Invalid ("order", "is too short"));

   function Kaplan_Meier
     (Values       : Vector;
      Detected     : Flags;
      Kind         : Censoring;
      Order        : in out Order_Array;
      Out_Values   : in out Vector;
      Out_Cdf      : in out Vector;
      Out_Variance : in out Vector) return Step_Result
   is
      E       : Error := Single_Check (Values, Detected);
      Is_Left : constant Boolean := Kind = Left;
      R       : Natural := 0;
      S       : Real := 1.0;
      G       : Real := 0.0;
      K       : Natural := 0;
      procedure Count (Unused : Step);

      procedure Count (Unused : Step) is
      begin
         R := R + 1;
      end Count;
      procedure Fill (St : Step);

      procedure Fill (St : Step) is
      begin
         if Is_Left then
            declare
               J : constant Natural := R - 1 - K;
            begin
               Out_Values (Out_Values'First + J) := -St.Y;
               Out_Cdf (Out_Cdf'First + J) := S;
               Out_Variance (Out_Variance'First + J) := S * S * G;
            end;
         end if;
         S := S * (1.0 - Cnt (St.D1) / Cnt (St.N1));
         G := G + Greenwood (St.N1, St.D1);
         if not Is_Left then
            Out_Values (Out_Values'First + K) := St.Y;
            Out_Cdf (Out_Cdf'First + K) := 1.0 - S;
            Out_Variance (Out_Variance'First + K) := S * S * G;
         end if;
         K := K + 1;
      end Fill;
   begin
      if E.Kind = Ok then
         E := Order_Check (Order, Values'Length);
      end if;
      if E.Kind /= Ok then
         return (Fault => E, others => <>);
      end if;
      declare
         P : constant Pool :=
           Make (Values, Detected, [1 .. 0 => 0.0], [1 .. 0 => False]);
      begin
         Sort_Pool (P, Order);
         Walk (P, Order, Is_Left, Count'Access);
         if R = 0 then
            return
              (Fault => No_Value_Error ("no value is detected"), others => <>);
         elsif Out_Values'Length < R then
            return
              (Fault => Invalid ("out_values", "is too short"), others => <>);
         elsif Out_Cdf'Length < R then
            return
              (Fault => Invalid ("out_cdf", "is too short"), others => <>);
         elsif Out_Variance'Length < R then
            return
              (Fault  => Invalid ("out_variance", "is too short"),
               others => <>);
         end if;
         Walk (P, Order, Is_Left, Fill'Access);
         return
           (Fault                => (Kind => Ok),
            Steps                => R,
            Below_First          => (if Is_Left then S else 0.0),
            Below_First_Variance => (if Is_Left then S * S * G else 0.0));
      end;
   end Kaplan_Meier;

   function Check_Steps (Values, Cdf : Vector; Below : Real) return Error;

   function Check_Steps (Values, Cdf : Vector; Below : Real) return Error is
      E : Error := Check_Named ("steps_values", Values, 1);
   begin
      if E.Kind = Ok then
         E := Check_Flags (Values'Length, Cdf'Length, "steps_cdf");
      end if;
      if E.Kind = Ok then
         E := Check_Named ("steps_cdf", Cdf, 1);
      end if;
      if E.Kind = Ok and then not Ops.Is_Finite (Below) then
         E := Invalid ("below_first", "must be finite");
      end if;
      return E;
   end Check_Steps;

   function Kaplan_Meier_At
     (T : Real; Steps_Values, Steps_Cdf : Vector; Below_First : Real)
      return Value_Result
   is
      E : Error;
      K : Natural := 0;
   begin
      if not Ops.Is_Finite (T) then
         return (Fault => Invalid ("t", "must be finite"), others => <>);
      end if;
      E := Check_Steps (Steps_Values, Steps_Cdf, Below_First);
      if E.Kind /= Ok then
         return (Fault => E, others => <>);
      end if;
      for V of Steps_Values loop
         exit when V > T;
         K := K + 1;
      end loop;
      return
        (Fault => (Kind => Ok),
         Value =>
           (if K = 0
            then Below_First
            else Steps_Cdf (Steps_Cdf'First + K - 1)));
   end Kaplan_Meier_At;

   function Kaplan_Meier_Quantile
     (P : Real; Steps_Values, Steps_Cdf : Vector; Below_First : Real)
      return Value_Result
   is
      E : Error;
   begin
      if not (P > 0.0 and then P < 1.0) then
         return
           (Fault  => Invalid ("p", "must be above 0 and below 1"),
            others => <>);
      end if;
      E := Check_Steps (Steps_Values, Steps_Cdf, Below_First);
      if E.Kind /= Ok then
         return (Fault => E, others => <>);
      elsif P <= Below_First then
         return
           (Fault  =>
              No_Value_Error ("the quantile lies among the upper limits"),
            others => <>);
      end if;
      for J in 0 .. Steps_Cdf'Length - 1 loop
         if Steps_Cdf (Steps_Cdf'First + J) >= P then
            return
              (Fault => (Kind => Ok),
               Value => Steps_Values (Steps_Values'First + J));
         end if;
      end loop;
      return
        (Fault  => No_Value_Error ("the quantile lies among the lower limits"),
         others => <>);
   end Kaplan_Meier_Quantile;

   --  One pass over the step terms; Pass_Two accumulates the variance.
   procedure Terms
     (P        : Pool;
      Order    : Order_Array;
      Left     : Boolean;
      Top      : Real;
      Pass_Two : Boolean;
      Total    : Real;
      Acc      : in out Sum;
      First    : out Real;
      Last_S   : out Real;
      Found    : out Boolean)
;

   procedure Terms
     (P        : Pool;
      Order    : Order_Array;
      Left     : Boolean;
      Top      : Real;
      Pass_Two : Boolean;
      Total    : Real;
      Acc      : in out Sum;
      First    : out Real;
      Last_S   : out Real;
      Found    : out Boolean)
   is
      S          : Real := 1.0;
      Part       : Real := 0.0;
      Pending    : Boolean := False;
      PY, PS, PH : Real := 0.0;
      procedure Emit (Sv, Width, H : Real);

      procedure Emit (Sv, Width, H : Real) is
         A : constant Real := Total - Part;
      begin
         if Pass_Two then
            Add (Acc, A * A * H);
            Part := Part + Sv * Width;
         else
            Add (Acc, Sv * Width);
         end if;
      end Emit;
      procedure Visit (St : Step);

      procedure Visit (St : Step) is
      begin
         S := S * (1.0 - Cnt (St.D1) / Cnt (St.N1));
         if not Found then
            First := St.Y;
            Found := True;
         end if;
         if Pending then
            Emit (PS, St.Y - PY, PH);
         end if;
         Pending := True;
         PY := St.Y;
         PS := S;
         PH := Greenwood (St.N1, St.D1);
      end Visit;
   begin
      First := 0.0;
      Found := False;
      Walk (P, Order, Left, Visit'Access);
      if Pending then
         Emit (PS, Top - PY, PH);
      end if;
      Last_S := S;
   end Terms;

   function Kaplan_Meier_Mean
     (Values   : Vector;
      Detected : Flags;
      Kind     : Censoring;
      Order    : in out Order_Array) return Mean_Result
   is
      E                                       : Error :=
        Single_Check (Values, Detected);
      Is_Left                                 : constant Boolean :=
        Kind = Left;
      Top                                     : Real := -Ops.Infinity;
      Tot, Var                                : Sum;
      First, Last_S, Ignored_First, Ignored_S : Real;
      Found, Ignored_Found                    : Boolean;
   begin
      if E.Kind = Ok then
         E := Order_Check (Order, Values'Length);
      end if;
      if E.Kind /= Ok then
         return (Fault => E, others => <>);
      end if;
      declare
         P      : constant Pool :=
           Make (Values, Detected, [1 .. 0 => 0.0], [1 .. 0 => False]);
         T      : Real;
         Mean   : Real;
         R1, R2 : Support.Result;
      begin
         Sort_Pool (P, Order);
         for V of Values loop
            Top := Ops.Max (Top, (if Is_Left then -V else V));
         end loop;
         Terms (P, Order, Is_Left, Top, False, 0.0, Tot, First, Last_S, Found);
         if not Found then
            return
              (Fault => No_Value_Error ("no value is detected"), others => <>);
         end if;
         T := Value (Tot);
         Terms
           (P,
            Order,
            Is_Left,
            Top,
            True,
            T,
            Var,
            Ignored_First,
            Ignored_S,
            Ignored_Found);
         Mean := First + T;
         R1 := Support.Finite_Value (Mean);
         if R1.Fault.Kind /= Ok then
            return (Fault => R1.Fault, others => <>);
         end if;
         R2 := Support.Finite_Value (Value (Var));
         if R2.Fault.Kind /= Ok then
            return (Fault => R2.Fault, others => <>);
         end if;
         return
           (Fault      => (Kind => Ok),
            Mean       => (if Is_Left then -Mean else Mean),
            Variance   => R2.Value,
            Restricted => Last_S > 0.0);
      end;
   end Kaplan_Meier_Mean;

   --  Upper normal point z with P(Z > z) = Q, by bisection in Long_Float.
   function Normal_Upper_Point (Q : Long_Float) return Long_Float;

   function Normal_Upper_Point (Q : Long_Float) return Long_Float is
      Lo  : Long_Float := 0.0;
      Hi  : Long_Float := 40.0;
      Mid : Long_Float;
   begin
      for I in 1 .. 200 loop
         Mid := (Lo + Hi) / 2.0;
         if W64.Normal_Sf (Mid) > Q then
            Lo := Mid;
         else
            Hi := Mid;
         end if;
      end loop;
      return (Lo + Hi) / 2.0;
   end Normal_Upper_Point;

   function Kaplan_Meier_Interval
     (Cdf, Variance : Real; Kind : Censoring; Level : Real)
      return Interval_Result
   is
      Is_Right                     : constant Boolean := Kind = Right;
      P, Z, Ln_P, U, Shrunk, Grown : Real;
   begin
      if not (Ops.Is_Finite (Cdf) and then Cdf >= 0.0 and then Cdf <= 1.0) then
         return
           (Fault  =>
              Invalid ("cdf", "must be finite, at least 0 and at most 1"),
            others => <>);
      elsif not (Ops.Is_Finite (Variance) and then Variance >= 0.0) then
         return
           (Fault  => Invalid ("variance", "must be finite and not negative"),
            others => <>);
      elsif not (Level > 0.0 and then Level < 1.0) then
         return
           (Fault  => Invalid ("level", "must be above 0 and below 1"),
            others => <>);
      end if;
      P := (if Is_Right then 1.0 - Cdf else Cdf);
      if not (P > 0.0 and then P < 1.0) then
         return
           (Fault => No_Value_Error ("the estimate is 0 or 1"), others => <>);
      end if;
      Z :=
        Ops.From_F64 (Normal_Upper_Point (Ops.To_F64 ((1.0 - Level) * 0.5)));
      Ln_P := Ops.Ln (P);
      U := Z * Ops.Sqrt (Variance) / (P * abs Ln_P);
      Shrunk := Ops.Exp (Ops.Exp (U) * Ln_P);
      Grown := Ops.Exp (Ops.Exp (-U) * Ln_P);
      return
        (Fault => (Kind => Ok),
         Low   => (if Is_Right then 1.0 - Grown else Shrunk),
         High  => (if Is_Right then 1.0 - Shrunk else Grown));
   end Kaplan_Meier_Interval;

   function Tail (Z : Real; Alt : Alternative) return Real
   is (case Alt is
         when Greater   => W.Normal_Sf (Z),
         when Less      => W.Normal_Sf (-Z),
         when Two_Sided => Ops.Min (2.0 * W.Normal_Sf (abs Z), 1.0));

   function Logrank_Test
     (X, Y                   : Vector;
      X_Detected, Y_Detected : Flags;
      Kind                   : Censoring;
      How                    : Weight;
      Alt                    : Alternative;
      Order                  : in out Order_Array) return Logrank_Result
   is
      E               : Error := Check_Named ("x", X, 1);
      Score, Variance : Sum;
      Any             : Boolean := False;
      procedure Visit (St : Step);

      procedure Visit (St : Step) is
         N1 : constant Real := Cnt (St.N1);
         N2 : constant Real := Cnt (St.N2);
         D1 : constant Real := Cnt (St.D1);
         D  : constant Real := Cnt (St.D1 + St.D2);
         N  : constant Real := N1 + N2;
         Wt : constant Real := (if How = Gehan then N else 1.0);
      begin
         Any := True;
         Add (Score, Wt * (D1 - D * N1 / N));
         if N > 1.0 then
            Add
              (Variance,
               Wt * Wt * D * (N1 / N) * (N2 / N) * (N - D) / (N - 1.0));
         end if;
      end Visit;
   begin
      if E.Kind = Ok then
         E := Check_Flags (X'Length, X_Detected'Length, "x_detected");
      end if;
      if E.Kind = Ok then
         E := Check_Named ("y", Y, 1);
      end if;
      if E.Kind = Ok then
         E := Check_Flags (Y'Length, Y_Detected'Length, "y_detected");
      end if;
      if E.Kind = Ok then
         E := Order_Check (Order, X'Length + Y'Length);
      end if;
      if E.Kind /= Ok then
         return (Fault => E, others => <>);
      end if;
      declare
         P : constant Pool := Make (X, X_Detected, Y, Y_Detected);
      begin
         Sort_Pool (P, Order);
         Walk (P, Order, Kind = Left, Visit'Access);
         declare
            L : constant Real := Value (Score);
            V : constant Real := Value (Variance);
         begin
            if not Any or else Ops.Is_NaN (V) or else V <= 0.0 then
               return
                 (Fault  =>
                    No_Value_Error
                      ("no value is detected or the variance is zero"),
                  others => <>);
            end if;
            declare
               Root : constant Real := Ops.Sqrt (V);
               Stat : constant Real :=
                 (if Kind = Right then -L / Root else L / Root);
            begin
               return
                 (Fault     => (Kind => Ok),
                  Score     => L,
                  Variance  => V,
                  Statistic => Stat,
                  P_Value   => Tail (Stat, Alt));
            end;
         end;
      end;
   end Logrank_Test;

   function Generalized_Kendall
     (X, Y                   : Vector;
      X_Detected, Y_Detected : Flags;
      X_Kind, Y_Kind         : Censoring;
      Alt                    : Alternative) return Kendall_Result
   is
      E                                : Error := Check_Named ("x", X, 3);
      function Certain
        (V : Vector; D : Flags; Left : Boolean; I, J : Natural) return Real
;

      function Certain
        (V : Vector; D : Flags; Left : Boolean; I, J : Natural) return Real
      is
         function Flag (K : Natural) return Boolean
         is (D (D'First + K));
         function Smaller (A, B : Natural) return Boolean
         is (V (V'First + A) < V (V'First + B)
             and then Flag (if Left then B else A));
         S1 : constant Boolean := Smaller (I, J);
         S2 : constant Boolean := Smaller (J, I);
      begin
         return
           (if S1 and then not S2
            then 1.0
            elsif S2 and then not S1
            then -1.0
            else 0.0);
      end Certain;
      S, A2, B2, A3, B3                : Sum;
      N, N1, Score, Variance, Stat     : Real;
      A, B, RA, RB, SA2, SB2, SA3, SB3 : Real;
   begin
      if E.Kind = Ok then
         E := Check_Flags (X'Length, X_Detected'Length, "x_detected");
      end if;
      if E.Kind = Ok then
         E := Check_Named ("y", Y, 3);
      end if;
      if E.Kind = Ok then
         E := Check_Flags (X'Length, Y'Length, "y");
      end if;
      if E.Kind = Ok then
         E := Check_Flags (Y'Length, Y_Detected'Length, "y_detected");
      end if;
      if E.Kind /= Ok then
         return (Fault => E, others => <>);
      end if;
      N := Cnt (X'Length);
      for I in 0 .. X'Length - 1 loop
         RA := 0.0;
         RB := 0.0;
         for J in 0 .. X'Length - 1 loop
            A := Certain (X, X_Detected, X_Kind = Left, I, J);
            B := Certain (Y, Y_Detected, Y_Kind = Left, I, J);
            Add (S, A * B);
            Add (A2, A * A);
            Add (B2, B * B);
            RA := RA + A;
            RB := RB + B;
         end loop;
         Add (A3, RA * RA);
         Add (B3, RB * RB);
      end loop;
      SA2 := Value (A2);
      SB2 := Value (B2);
      SA3 := Value (A3) - SA2;
      SB3 := Value (B3) - SB2;
      if not (SA2 > 0.0 and then SB2 > 0.0) then
         return
           (Fault  =>
              No_Value_Error ("no pair of x or of y has a known order"),
            others => <>);
      end if;
      Score := Value (S);
      N1 := N - 1.0;
      Variance :=
        4.0 * SA3 * SB3 / (N * N1 * (N - 2.0)) + 2.0 * SA2 * SB2 / (N * N1);
      if Ops.Is_NaN (Variance) or else Variance <= 0.0 then
         return
           (Fault  => No_Value_Error ("the variance of the score is zero"),
            others => <>);
      end if;
      Stat := Score / Ops.Sqrt (Variance);
      return
        (Fault     => (Kind => Ok),
         Tau       => Score / Ops.Sqrt (SA2 * SB2),
         Score     => Score,
         Variance  => Variance,
         Statistic => Stat,
         P_Value   => Tail (Stat, Alt));
   end Generalized_Kendall;
end Ricemath_Descriptive_Stats.Censored;
