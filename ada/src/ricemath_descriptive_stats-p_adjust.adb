with Ricemath_Descriptive_Stats.Float_Ops;

package body Ricemath_Descriptive_Stats.P_Adjust
  with
    SPARK_Mode => Off  --  Floating arithmetic is not modeled by proof tools.
is
   package Ops is new Ricemath_Descriptive_Stats.Float_Ops (Real);
   package Ops64 is new Ricemath_Descriptive_Stats.Float_Ops (Long_Float);
   subtype F64 is Long_Float;

   function Check_P (P : Vector) return Error;
   function Check_P (P : Vector) return Error is
   begin
      if P'Length = 0 then
         return Invalid ("p", "has too few values");
      end if;
      for V of P loop
         if not Ops.Is_Finite (V) or else V < 0.0 or else V > 1.0 then
            return Invalid ("p", "must be finite, at least 0 and at most 1");
         end if;
      end loop;
      return (Kind => Ok);
   end Check_P;

   function Harmonic (M : Natural) return F64;
   function Harmonic (M : Natural) return F64 is
      Total : F64 := 0.0;
   begin
      for I in 1 .. M loop
         Total := Total + 1.0 / F64 (I);
      end loop;
      return Total;
   end Harmonic;

   --  Ascending indices of P in Work (1 .. M); ties keep the input order.
   procedure Sort_Indices (P : Vector; Work : in out Index_Vector);
   procedure Sort_Indices (P : Vector; Work : in out Index_Vector) is
      M   : constant Natural := P'Length;
      Key : Natural;
      J   : Integer;
   begin
      for I in 1 .. M loop
         Key := I;
         J := I - 1;
         while J >= 1
           and then Ops.Total_Cmp
                      (P (P'First + Work (J) - 1), P (P'First + Key - 1))
                    > 0
         loop
            Work (J + 1) := Work (J);
            J := J - 1;
         end loop;
         Work (J + 1) := Key;
      end loop;
   end Sort_Indices;

   function Log1p (X : F64) return F64;
   function Log1p (X : F64) return F64 is
      U : constant F64 := 1.0 + X;
   begin
      return (if U = 1.0 then X else Ops64.Ln (U) * X / (U - 1.0));
   end Log1p;
   function Expm1 (X : F64) return F64;
   function Expm1 (X : F64) return F64 is
      U : constant F64 := Ops64.Exp (X);
   begin
      if U = 1.0 then
         return X;
      elsif U - 1.0 = -1.0 then
         return -1.0;
      end if;
      return (U - 1.0) * X / Ops64.Ln (U);
   end Expm1;

   function Raw (How : Adjust_Method; M, J, Pv, Cm : F64) return F64;
   function Raw (How : Adjust_Method; M, J, Pv, Cm : F64) return F64 is
      function Capped (V : F64) return F64
      is (Ops64.Min (V, 1.0));
   begin
      return
        (case How is
           when Bonferroni          => Capped (M * Pv),
           when Sidak               => Capped (-Expm1 (M * Log1p (-Pv))),
           when Holm | Hochberg     => Capped ((M - J + 1.0) * Pv),
           when Holm_Sidak          =>
             Capped (-Expm1 ((M - J + 1.0) * Log1p (-Pv))),
           when Benjamini_Hochberg  => Capped (M * Pv / J),
           when Benjamini_Yekutieli => Capped (M * Cm * Pv / J));
   end Raw;

   function Adjust
     (P      : Vector;
      How    : Adjust_Method;
      Result : in out Vector;
      Work   : in out Index_Vector) return Error
   is
      E       : constant Error := Check_P (P);
      M       : constant Natural := P'Length;
      Cm      : constant F64 :=
        (if How = Benjamini_Yekutieli then Harmonic (M) else 1.0);
      Running : F64;
      Raw_V   : F64;
      K       : Natural;
   begin
      if E.Kind /= Ok then
         return E;
      elsif Result'Length < M then
         return Invalid ("out", "is too short");
      elsif Work'Length < M then
         return Invalid ("work", "is too short");
      end if;
      Sort_Indices (P, Work);
      case How is
         when Holm | Holm_Sidak                                   =>
            Running := 0.0;
            for I in 1 .. M loop
               K := Work (I);
               Raw_V :=
                 Raw (How, F64 (M), F64 (I), F64 (P (P'First + K - 1)), Cm);
               Running := Ops64.Max (Running, Raw_V);
               Result (Result'First + K - 1) := Real (Running);
            end loop;

         when Hochberg | Benjamini_Hochberg | Benjamini_Yekutieli =>
            Running := 1.0;
            for I in reverse 1 .. M loop
               K := Work (I);
               Raw_V :=
                 Raw (How, F64 (M), F64 (I), F64 (P (P'First + K - 1)), Cm);
               Running := Ops64.Min (Running, Raw_V);
               Result (Result'First + K - 1) := Real (Running);
            end loop;

         when Bonferroni | Sidak                                  =>
            for I in 1 .. M loop
               Result (Result'First + I - 1) :=
                 Real (Raw (How, F64 (M), 1.0, F64 (P (P'First + I - 1)), Cm));
            end loop;
      end case;
      return (Kind => Ok);
   end Adjust;

   function Reject
     (P      : Vector;
      Alpha  : Real;
      How    : Adjust_Method;
      Result : in out Flags;
      Work   : in out Index_Vector;
      Count  : out Natural) return Error
   is
      E  : constant Error := Check_P (P);
      M  : constant Natural := P'Length;
      A  : constant F64 := F64 (Alpha);
      Mf : constant F64 := F64 (M);

      function Threshold (K : Natural) return F64;
      function Threshold (K : Natural) return F64 is
         Kf : constant F64 := F64 (K);
      begin
         return
           (case How is
              when Bonferroni          => A / Mf,
              when Sidak               => -Expm1 (Log1p (-A) / Mf),
              when Holm_Sidak          =>
                -Expm1 (Log1p (-A) / (Mf + 1.0 - Kf)),
              when Holm | Hochberg     => A / (Mf + 1.0 - Kf),
              when Benjamini_Hochberg  => Kf * A / Mf,
              when Benjamini_Yekutieli => Kf * A / (Mf * Harmonic (M)));
      end Threshold;
      Step_Down : constant Boolean := How in Holm | Holm_Sidak;
   begin
      Count := 0;
      if E.Kind /= Ok then
         return E;
      elsif not Ops.Is_Finite (Alpha) or else Alpha <= 0.0 or else Alpha >= 1.0
      then
         return Invalid ("alpha", "must be above 0 and below 1");
      elsif Result'Length < M then
         return Invalid ("out_flags", "is too short");
      elsif Work'Length < M then
         return Invalid ("work", "is too short");
      end if;
      Sort_Indices (P, Work);
      for K in 1 .. M loop
         if F64 (P (P'First + Work (K) - 1)) <= Threshold (K) then
            Count := K;
         elsif Step_Down then
            exit;
         end if;
      end loop;
      for R in 1 .. M loop
         Result (Result'First + Work (R) - 1) := R <= Count;
      end loop;
      return (Kind => Ok);
   end Reject;
end Ricemath_Descriptive_Stats.P_Adjust;
