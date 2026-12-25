with Ricemath_Descriptive_Stats.Float_Ops;
with Ricemath_Descriptive_Stats.Sums;

package body Ricemath_Descriptive_Stats.Fisher
  with
    SPARK_Mode => Off  --  Floating arithmetic is not modeled by proof tools.
is
   use type Interfaces.Unsigned_64;
   package Ops is new Ricemath_Descriptive_Stats.Float_Ops (Real);
   package Sums is new Ricemath_Descriptive_Stats.Sums (Real);
   use Sums;
   type Hypergeometric is record
      R1, R2, C1 : Real;
   end record;
   function Ratio (H : Hypergeometric; T : Real; Up : Boolean) return Real
   is (if Up
       then ((H.R1 - T) * (H.C1 - T)) / ((T + 1.0) * (H.R2 - (H.C1 - T) + 1.0))
       else (T * (H.R2 - (H.C1 - T))) / ((H.R1 - T + 1.0) * (H.C1 - T + 1.0)));
   function Check_Table (Cells : Table) return Error;
   function Check_Table (Cells : Table) return Error is
      Total : Interfaces.Unsigned_64 := 0;
   begin
      for Cell of Cells loop
         if Cell > Interfaces.Unsigned_64'Last - Total then
            return Invalid ("table", "the total overflows u64");
         end if;
         Total := Total + Cell;
      end loop;
      return
        (if Total >= 2**Real'Machine_Mantissa
         then Invalid ("table", "the total must be below 2^MANTISSA_DIGITS")
         else (Kind => Ok));
   end Check_Table;
   function Fisher_Exact (Cells : Table; Alt : Alternative) return Result is
      E                                            : constant Error :=
        Check_Table (Cells);
      A, B, C, D, N                                : Real;
      Low, High, Mode, Observed, T, Weight, Cutoff : Real;
      H                                            : Hypergeometric;
      Total, Selected                              : Sum;
      Cutoff_C64                                   : constant Long_Float :=
        1.0 + 1.0E-7;
      Minimum                                      : constant Real :=
        Real'Scaling (1.0, Real'Machine_Emin - 1);
      procedure Accumulate (Position, W : Real);
      procedure Accumulate (Position, W : Real) is
      begin
         Add (Total, W);
         if (case Alt is
               when Less      => Position <= A,
               when Greater   => Position >= A,
               when Two_Sided => W <= Cutoff)
         then
            Add (Selected, W);
         end if;
      end Accumulate;
   begin
      if E.Kind /= Ok then
         return (Fault => E, others => <>);
      end if;
      A := Real (Cells (1));
      B := Real (Cells (2));
      C := Real (Cells (3));
      D := Real (Cells (4));
      N := Real (Cells (1) + Cells (2) + Cells (3) + Cells (4));
      H := (R1 => A + B, R2 => C + D, C1 => A + C);
      Low := Real'Max (H.C1 - H.R2, 0.0);
      High := Real'Min (H.R1, H.C1);
      Mode :=
        Real'Min
          (Real'Max (Ops.Floor ((H.R1 + 1.0) * (H.C1 + 1.0) / (N + 2.0)), Low),
           High);
      Observed := 1.0;
      T := Mode;
      while T /= A loop
         Observed := Observed * Ratio (H, T, T < A);
         T := (if T < A then T + 1.0 else T - 1.0);
         exit when Observed < Minimum;
      end loop;
      Cutoff := Observed * Real (Cutoff_C64);
      Accumulate (Mode, 1.0);
      for Up in Boolean loop
         T := Mode;
         Weight := 1.0;
         while T /= (if Up then High else Low) loop
            Weight := Weight * Ratio (H, T, Up);
            T := (if Up then T + 1.0 else T - 1.0);
            exit when Weight < Minimum;
            Accumulate (T, Weight);
         end loop;
      end loop;
      return
        (Fault     => (Kind => Ok),
         Statistic => (A * D) / (B * C),
         P_Value   => Real'Min (Value (Selected) / Value (Total), 1.0));
   end Fisher_Exact;

   --  Conditional odds ratio code. All arithmetic is Long_Float.
   package LOps is new Ricemath_Descriptive_Stats.Float_Ops (Long_Float);
   package LSums is new Ricemath_Descriptive_Stats.Sums (Long_Float);
   type Tail_Kind is (Mean, Tail_Down, Tail_Up);
   type Margins is record
      R1, R2, C1 : Long_Float;
   end record;
   function LRatio
     (H : Margins; T : Long_Float; Up : Boolean) return Long_Float
   is (if Up
       then ((H.R1 - T) * (H.C1 - T)) / ((T + 1.0) * (H.R2 - (H.C1 - T) + 1.0))
       else (T * (H.R2 - (H.C1 - T))) / ((H.R1 - T + 1.0) * (H.C1 - T + 1.0)));

   function Equation
     (H : Margins; Theta, A, Low, High : Long_Float; Kind : Tail_Kind)
      return Long_Float
;

   function Equation
     (H : Margins; Theta, A, Low, High : Long_Float; Kind : Tail_Kind)
      return Long_Float
   is
      Left      : Long_Float := Low;
      Right     : Long_Float := High;
      Middle    : Long_Float;
      Mode      : Long_Float;
      Total     : LSums.Sum;
      Selected  : LSums.Sum;
      T, Weight : Long_Float;
      Minimum   : constant Long_Float :=
        Long_Float'Scaling (1.0, Long_Float'Machine_Emin - 1);
      procedure Add (Position, W : Long_Float);

      procedure Add (Position, W : Long_Float) is
         V : constant Long_Float :=
           (case Kind is
              when Mean      => Position - A,
              when Tail_Up   => (if Position >= A then 1.0 else 0.0),
              when Tail_Down => (if Position <= A then 1.0 else 0.0));
      begin
         LSums.Add (Total, W);
         LSums.Add (Selected, W * V);
      end Add;
   begin
      while Left < Right loop
         Middle := Left + LOps.Floor ((Right - Left) * 0.5);
         if LOps.Ln (LRatio (H, Middle, True)) + Theta > 0.0 then
            Left := Middle + 1.0;
         else
            Right := Middle;
         end if;
      end loop;
      Mode := Left;
      Add (Mode, 1.0);
      for Up in Boolean loop
         T := Mode;
         Weight := 1.0;
         while (if Up then T < High else T > Low) loop
            Weight :=
              Weight
              * LOps.Exp
                  (LOps.Ln (LRatio (H, T, Up))
                   + (if Up then Theta else -Theta));
            T := (if Up then T + 1.0 else T - 1.0);
            exit when Weight < Minimum;
            Add (T, Weight);
         end loop;
      end loop;
      return LSums.Value (Selected) / LSums.Value (Total);
   end Equation;

   function Solve
     (H            : Margins;
      A, Low, High : Long_Float;
      Kind         : Tail_Kind;
      Target       : Long_Float) return Long_Float
;

   function Solve
     (H            : Margins;
      A, Low, High : Long_Float;
      Kind         : Tail_Kind;
      Target       : Long_Float) return Long_Float
   is
      Left   : Long_Float := -1024.0;
      Right  : Long_Float := 1024.0;
      Middle : Long_Float;
      Resid  : Long_Float;
   begin
      loop
         Middle := Left * 0.5 + Right * 0.5;
         if Middle <= Left or else Middle >= Right then
            return LOps.Exp (Middle);
         end if;
         Resid := Equation (H, Middle, A, Low, High, Kind) - Target;
         if (Resid < 0.0) = (Kind = Tail_Down) then
            Right := Middle;
         else
            Left := Middle;
         end if;
      end loop;
   end Solve;

   function Fisher_Conditional_Odds_Ratio
     (Cells : Table) return Estimate_Result
   is
      E               : constant Error := Check_Table (Cells);
      H               : Margins;
      A, Low, High, R : Long_Float;
   begin
      if E.Kind /= Ok then
         return (Fault => E, others => <>);
      end if;
      H :=
        (R1 => Long_Float (Cells (1) + Cells (2)),
         R2 => Long_Float (Cells (3) + Cells (4)),
         C1 => Long_Float (Cells (1) + Cells (3)));
      A := Long_Float (Cells (1));
      Low := Long_Float'Max (H.C1 - H.R2, 0.0);
      High := Long_Float'Min (H.R1, H.C1);
      if Low >= High then
         R := LOps.NaN;
      elsif A <= Low then
         R := 0.0;
      elsif A >= High then
         R := LOps.Infinity;
      else
         R := Solve (H, A, Low, High, Mean, 0.0);
      end if;
      return (Fault => (Kind => Ok), Value => Ops.From_F64 (R));
   end Fisher_Conditional_Odds_Ratio;

   function Fisher_Odds_Ratio_Interval
     (Cells : Table; Confidence : Real; Alt : Alternative)
      return Interval_Result
   is
      E                           : constant Error := Check_Table (Cells);
      H                           : Margins;
      A, Low, High, Alpha, Lo, Up : Long_Float;
   begin
      if E.Kind /= Ok then
         return (Fault => E, others => <>);
      end if;
      if not Ops.Is_Finite (Confidence)
        or else Confidence <= 0.0
        or else Confidence >= 1.0
      then
         return
           (Fault  => Invalid ("confidence", "must be finite and in (0, 1)"),
            others => <>);
      end if;
      H :=
        (R1 => Long_Float (Cells (1) + Cells (2)),
         R2 => Long_Float (Cells (3) + Cells (4)),
         C1 => Long_Float (Cells (1) + Cells (3)));
      A := Long_Float (Cells (1));
      Low := Long_Float'Max (H.C1 - H.R2, 0.0);
      High := Long_Float'Min (H.R1, H.C1);
      Alpha := 1.0 - Ops.To_F64 (Confidence);
      if Alt = Two_Sided then
         Alpha := Alpha * 0.5;
      end if;
      Lo :=
        (if A <= Low or else Alt = Less
         then 0.0
         else Solve (H, A, Low, High, Tail_Up, Alpha));
      Up :=
        (if A >= High or else Alt = Greater
         then LOps.Infinity
         else Solve (H, A, Low, High, Tail_Down, Alpha));
      return
        (Fault => (Kind => Ok),
         Lower => Ops.From_F64 (Lo),
         Upper => Ops.From_F64 (Up));
   end Fisher_Odds_Ratio_Interval;
end Ricemath_Descriptive_Stats.Fisher;
