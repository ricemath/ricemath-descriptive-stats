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
end Ricemath_Descriptive_Stats.Fisher;
