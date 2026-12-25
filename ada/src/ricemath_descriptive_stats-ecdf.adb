with Ada.Containers.Generic_Array_Sort;
with Ada.Numerics;
with Ada.Numerics.Long_Elementary_Functions;
with Ricemath_Descriptive_Stats.Float_Ops;

package body Ricemath_Descriptive_Stats.Ecdf with
    SPARK_Mode => Off  --  Floating arithmetic is not modeled by proof tools.
is
   package Ops is new Ricemath_Descriptive_Stats.Float_Ops (Real);
   package Elem renames Ada.Numerics.Long_Elementary_Functions;

   Pi : constant Real := Real (Ada.Numerics.Pi);

   function Clamp01 (V : Real) return Real
   is (Ops.Max (Ops.Min (V, 1.0), 0.0));

   function Failure (E : Error) return Support.Result
   is (Fault => E, Value => 0.0);

   --  Sum of a series with the stopping rule of the Rust code: stop at the
   --  first term at or below epsilon times the sum. Form 1: Kolmogorov, x at
   --  least 1 (alternating). 2: Kolmogorov, x below 1. 3: Kuiper, x at least
   --  1. 4: Kuiper, x below 1.
   function Series (Form : Positive; X2 : Real) return Real;
   function Series (Form : Positive; X2 : Real) return Real is
      Sum  : Real := 0.0;
      Sign : Real := 1.0;
      J    : Real := 1.0;
      T    : Real;
      O    : Real;
   begin
      for Count in 1 .. 10_000 loop
         case Form is
            when 1 =>
               T := Ops.Exp (-2.0 * J * J * X2);
            when 2 =>
               O := 2.0 * J - 1.0;
               T := Ops.Exp (-O * O * Pi * Pi / (8.0 * X2));
            when 3 =>
               T := (4.0 * J * J * X2 - 1.0) * Ops.Exp (-2.0 * J * J * X2);
            when others =>
               T := J * J * Ops.Exp (-Pi * Pi * J * J / (2.0 * X2));
         end case;
         Sum := Sum + Sign * T;
         exit when abs T <= Real'Model_Epsilon * abs Sum;
         if Form = 1 then
            Sign := -Sign;
         end if;
         J := J + 1.0;
      end loop;
      return Sum;
   end Series;

   function Check_X (X : Real) return Error
   is (if Ops.Is_Finite (X) and then X >= 0.0
       then (Kind => Ok)
       else Invalid ("x", "must be finite and at least 0"));

   function Kolmogorov_Sf (X : Real) return Support.Result is
      E  : constant Error := Check_X (X);
      X2 : constant Real := X * X;
   begin
      if E.Kind /= Ok then
         return Failure (E);
      elsif X = 0.0 then
         return (Fault => (Kind => Ok), Value => 1.0);
      elsif X >= 1.0 then
         return (Fault => (Kind => Ok),
                 Value => Clamp01 (2.0 * Series (1, X2)));
      elsif Ops.Exp (-Pi * Pi / (8.0 * X2)) = 0.0 then
         return (Fault => (Kind => Ok), Value => 1.0);
      else
         return (Fault => (Kind => Ok),
                 Value => Clamp01
                   (1.0 - Ops.Sqrt (2.0 * Pi) / X * Series (2, X2)));
      end if;
   end Kolmogorov_Sf;

   function Kuiper_Sf (X : Real) return Support.Result is
      E  : constant Error := Check_X (X);
      X2 : constant Real := X * X;
   begin
      if E.Kind /= Ok then
         return Failure (E);
      elsif X = 0.0 then
         return (Fault => (Kind => Ok), Value => 1.0);
      elsif X >= 1.0 then
         return (Fault => (Kind => Ok),
                 Value => Clamp01 (2.0 * Series (3, X2)));
      elsif Ops.Exp (-Pi * Pi / (2.0 * X2)) = 0.0 then
         return (Fault => (Kind => Ok), Value => 1.0);
      else
         return (Fault => (Kind => Ok),
                 Value => Clamp01
                   (1.0 - Ops.Sqrt (2.0 * Pi) * Pi * Pi / (X2 * X)
                    * Series (4, X2)));
      end if;
   end Kuiper_Sf;

   function Matrix_Len (K : Natural) return Natural
   is (if K = 0 then 0
       else 3 * (2 * K - 1) * (2 * K - 1));

   function Ks_One_Sample_Work_Len (N : Natural) return Natural
   is (Matrix_Len (N));

   function Exact_Fault (N : Natural; D : Real) return Error
   is (if N = 0
       then Invalid ("n", "must be at least 1")
       elsif Long_Long_Integer (N) >= 2**Real'Machine_Mantissa
       then Invalid ("n", "is too large for this type")
       elsif not Ops.Is_Finite (D) or else D < 0.0
       then Invalid ("d", "must be finite and at least 0")
       else (Kind => Ok));

   function Kolmogorov_Exact_Sf
     (N : Natural; D : Real; Scratch : in out Vector)
      return Support.Result
   is
      E : constant Error := Exact_Fault (N, D);
      Nf : constant Real := Real (N);
      Nd : constant Real := Nf * D;
      K  : Natural := 1;
      Kf : Real := 1.0;
   begin
      if E.Kind /= Ok then
         return Failure (E);
      elsif D >= 1.0 then
         return (Fault => (Kind => Ok), Value => 0.0);
      end if;
      while K < N and then Kf <= Nd loop
         K := K + 1;
         Kf := Kf + 1.0;
      end loop;
      if Scratch'Length < Matrix_Len (K) then
         return Failure (Invalid ("scratch", "is too short"));
      end if;
      declare
         Size : constant Natural := 2 * K - 1;
         Sq   : constant Natural := Size * Size;
         Base : constant Natural := 0;
         Acc  : constant Natural := Sq;
         Tmp  : constant Natural := 2 * Sq;
         H    : constant Long_Float := Long_Float (Kf - Nd);

         function Cell (Off, I, J : Natural) return Natural
         is (Scratch'First + Off + I * Size + J);

         procedure Build_H;
         procedure Build_H is
            F    : Long_Float;
            Pow  : Long_Float := 1.0;
            Term : Long_Float;
            G    : constant Long_Float := 2.0 * H - 1.0;
         begin
            for I in 0 .. Size - 1 loop
               for J in 0 .. Size - 1 loop
                  F := 0.0;
                  if I + 1 >= J then
                     F := 1.0;
                     for T in 1 .. I + 1 - J loop
                        F := F / Long_Float (T);
                     end loop;
                  end if;
                  Scratch (Cell (Base, I, J)) := Real (F);
               end loop;
            end loop;
            for I in 1 .. Size loop
               Pow := Pow * H / Long_Float (I);
               Scratch (Cell (Base, I - 1, 0)) :=
                 Real (Long_Float (Scratch (Cell (Base, I - 1, 0))) - Pow);
            end loop;
            for J in 1 .. Size loop
               Term := 1.0;
               for T in 1 .. Size + 1 - J loop
                  Term := Term * H / Long_Float (T);
               end loop;
               Scratch (Cell (Base, Size - 1, J - 1)) :=
                 Real (Long_Float (Scratch (Cell (Base, Size - 1, J - 1)))
                       - Term);
            end loop;
            if G > 0.0 then
               Term := 1.0;
               for T in 1 .. Size loop
                  Term := Term * G / Long_Float (T);
               end loop;
               Scratch (Cell (Base, Size - 1, 0)) :=
                 Real (Long_Float (Scratch (Cell (Base, Size - 1, 0)))
                       + Term);
            end if;
         end Build_H;

         procedure Matmul (A, B, Dest : Natural);
         procedure Matmul (A, B, Dest : Natural) is
            S : Long_Float;
         begin
            for I in 0 .. Size - 1 loop
               for J in 0 .. Size - 1 loop
                  S := 0.0;
                  for T in 0 .. Size - 1 loop
                     S := S + Long_Float (Scratch (Cell (A, I, T)))
                       * Long_Float (Scratch (Cell (B, T, J)));
                  end loop;
                  Scratch (Cell (Dest, I, J)) := Real (S);
               end loop;
            end loop;
         end Matmul;

         procedure Copy (From, To : Natural);
         procedure Copy (From, To : Natural) is
         begin
            for I in 0 .. Sq - 1 loop
               Scratch (Scratch'First + To + I) :=
                 Scratch (Scratch'First + From + I);
            end loop;
         end Copy;

         --  Scale by a power of 2 so the largest element is in [0.5, 1).
         function Normalize (Off : Natural) return Long_Float;
         function Normalize (Off : Natural) return Long_Float is
            Max : Long_Float := 0.0;
            Ex  : Integer;
         begin
            for I in 0 .. Sq - 1 loop
               Max := Long_Float'Max
                 (Max, abs Long_Float (Scratch (Scratch'First + Off + I)));
            end loop;
            if Max = 0.0 then
               return 0.0;
            end if;
            Ex := Long_Float'Exponent (Max);
            for I in 0 .. Sq - 1 loop
               Scratch (Scratch'First + Off + I) :=
                 Real (Long_Float'Scaling
                         (Long_Float (Scratch (Scratch'First + Off + I)),
                          -Ex));
            end loop;
            return Long_Float (Ex);
         end Normalize;

         Base_Exp : Long_Float := 0.0;
         Acc_Exp  : Long_Float := 0.0;
         First    : Boolean := True;
         Ex       : Natural := N;
         Kk       : Long_Float;
         Ln_Scale : Long_Float := 0.0;
      begin
         Build_H;
         while Ex > 0 loop
            if Ex mod 2 = 1 then
               if First then
                  Copy (Base, Acc);
                  Acc_Exp := Base_Exp;
                  First := False;
               else
                  Matmul (Acc, Base, Tmp);
                  Acc_Exp := Acc_Exp + Base_Exp + Normalize (Tmp);
                  Copy (Tmp, Acc);
               end if;
            end if;
            Ex := Ex / 2;
            if Ex > 0 then
               Matmul (Base, Base, Tmp);
               Base_Exp := 2.0 * Base_Exp + Normalize (Tmp);
               Copy (Tmp, Base);
            end if;
         end loop;
         Kk := Long_Float (Scratch (Cell (Acc, K - 1, K - 1)));
         if Kk <= 0.0 then
            return (Fault => (Kind => Ok), Value => 1.0);
         end if;
         --  ln (n!/n^n) as a sum of logs.
         for T in 1 .. N loop
            Ln_Scale := Ln_Scale + Elem.Log (Long_Float (T))
              - Elem.Log (Long_Float (N));
         end loop;
         return
           (Fault => (Kind => Ok),
            Value => Clamp01
              (Real (1.0 - Elem.Exp
                 (Ln_Scale + Elem.Log (Kk) + Acc_Exp * Elem.Log (2.0)))));
      end;
   end Kolmogorov_Exact_Sf;

   procedure Sort is new Ada.Containers.Generic_Array_Sort
     (Index_Type => Positive, Element_Type => Real, Array_Type => Vector);

   --  Checks and sorts CDF values; N is the count as a Real.
   function Prepare (U : in out Vector) return Error;
   function Prepare (U : in out Vector) return Error is
      E : Error := Support.Check_Data (U, 1);
   begin
      if E.Kind = Invalid_Input then
         E := Invalid ("cdf_values", Image (E.Reason));
      elsif (for some V of U => V < 0.0 or else V > 1.0) then
         E := Invalid ("cdf_values", "every value must be from 0 to 1");
      end if;
      if E.Kind = Ok then
         Sort (U);
      end if;
      return E;
   end Prepare;

   procedure One_Sample_D (U : Vector; Dp, Dm : out Real);
   procedure One_Sample_D (U : Vector; Dp, Dm : out Real) is
      N : constant Real := Real (U'Length);
      I : Real := 0.0;
   begin
      Dp := 0.0;
      Dm := 0.0;
      for V of U loop
         Dm := Ops.Max (Dm, V - I / N);
         I := I + 1.0;
         Dp := Ops.Max (Dp, I / N - V);
      end loop;
   end One_Sample_D;

   function Ks_One_Sample
     (Cdf_Values : in out Vector;
      How        : Method;
      Scratch    : in out Vector) return Outcome
   is
      E : constant Error := Prepare (Cdf_Values);
      Dp, Dm, D : Real;
      P : Support.Result;
   begin
      if E.Kind /= Ok then
         return (Fault => E, others => <>);
      end if;
      One_Sample_D (Cdf_Values, Dp, Dm);
      D := Ops.Max (Dp, Dm);
      case How is
         when Asymptotic =>
            P := Kolmogorov_Sf (Ops.Sqrt (Real (Cdf_Values'Length)) * D);
         when Exact =>
            P := Kolmogorov_Exact_Sf (Cdf_Values'Length, D, Scratch);
      end case;
      if P.Fault.Kind /= Ok then
         return (Fault => P.Fault, others => <>);
      end if;
      return (Fault => (Kind => Ok),
              Value => (Statistic => D, P_Value => P.Value));
   end Ks_One_Sample;

   function Kuiper_One_Sample (Cdf_Values : in out Vector) return Outcome is
      E : constant Error := Prepare (Cdf_Values);
      Dp, Dm, V : Real;
      P : Support.Result;
   begin
      if E.Kind /= Ok then
         return (Fault => E, others => <>);
      end if;
      One_Sample_D (Cdf_Values, Dp, Dm);
      V := Dp + Dm;
      P := Kuiper_Sf (Ops.Sqrt (Real (Cdf_Values'Length)) * V);
      if P.Fault.Kind /= Ok then
         return (Fault => P.Fault, others => <>);
      end if;
      return (Fault => (Kind => Ok),
              Value => (Statistic => V, P_Value => P.Value));
   end Kuiper_One_Sample;
end Ricemath_Descriptive_Stats.Ecdf;
