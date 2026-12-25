with Ada.Containers.Generic_Array_Sort;
with Ada.Numerics;
with Ada.Numerics.Long_Elementary_Functions;
with Ricemath_Descriptive_Stats.Float_Ops;

package body Ricemath_Descriptive_Stats.Ecdf
  with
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
            when 1      =>
               T := Ops.Exp (-2.0 * J * J * X2);

            when 2      =>
               O := 2.0 * J - 1.0;
               T := Ops.Exp (-O * O * Pi * Pi / (8.0 * X2));

            when 3      =>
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
         return
           (Fault => (Kind => Ok), Value => Clamp01 (2.0 * Series (1, X2)));
      elsif Ops.Exp (-Pi * Pi / (8.0 * X2)) = 0.0 then
         return (Fault => (Kind => Ok), Value => 1.0);
      else
         return
           (Fault => (Kind => Ok),
            Value => Clamp01 (1.0 - Ops.Sqrt (2.0 * Pi) / X * Series (2, X2)));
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
         return
           (Fault => (Kind => Ok), Value => Clamp01 (2.0 * Series (3, X2)));
      elsif Ops.Exp (-Pi * Pi / (2.0 * X2)) = 0.0 then
         return (Fault => (Kind => Ok), Value => 1.0);
      else
         return
           (Fault => (Kind => Ok),
            Value =>
              Clamp01
                (1.0
                 - Ops.Sqrt (2.0 * Pi) * Pi * Pi / (X2 * X) * Series (4, X2)));
      end if;
   end Kuiper_Sf;

   function Matrix_Len (K : Natural) return Natural
   is (if K = 0 then 0 else 3 * (2 * K - 1) * (2 * K - 1));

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
     (N : Natural; D : Real; Scratch : in out Vector) return Support.Result
   is
      E  : constant Error := Exact_Fault (N, D);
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
                 Real
                   (Long_Float (Scratch (Cell (Base, Size - 1, J - 1)))
                    - Term);
            end loop;
            if G > 0.0 then
               Term := 1.0;
               for T in 1 .. Size loop
                  Term := Term * G / Long_Float (T);
               end loop;
               Scratch (Cell (Base, Size - 1, 0)) :=
                 Real (Long_Float (Scratch (Cell (Base, Size - 1, 0))) + Term);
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
                     S :=
                       S
                       + Long_Float (Scratch (Cell (A, I, T)))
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
               Max :=
                 Long_Float'Max
                   (Max, abs Long_Float (Scratch (Scratch'First + Off + I)));
            end loop;
            if Max = 0.0 then
               return 0.0;
            end if;
            Ex := Long_Float'Exponent (Max);
            for I in 0 .. Sq - 1 loop
               Scratch (Scratch'First + Off + I) :=
                 Real
                   (Long_Float'Scaling
                      (Long_Float (Scratch (Scratch'First + Off + I)), -Ex));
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
            Ln_Scale :=
              Ln_Scale + Elem.Log (Long_Float (T)) - Elem.Log (Long_Float (N));
         end loop;
         return
           (Fault => (Kind => Ok),
            Value =>
              Clamp01
                (Real
                   (1.0
                    - Elem.Exp
                        (Ln_Scale
                         + Elem.Log (Kk)
                         + Acc_Exp * Elem.Log (2.0)))));
      end;
   end Kolmogorov_Exact_Sf;

   procedure Sort is new
     Ada.Containers.Generic_Array_Sort
       (Index_Type   => Positive,
        Element_Type => Real,
        Array_Type   => Vector);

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
     (Cdf_Values : in out Vector; How : Method; Scratch : in out Vector)
      return Outcome
   is
      E         : constant Error := Prepare (Cdf_Values);
      Dp, Dm, D : Real;
      P         : Support.Result;
   begin
      if E.Kind /= Ok then
         return (Fault => E, others => <>);
      end if;
      One_Sample_D (Cdf_Values, Dp, Dm);
      D := Ops.Max (Dp, Dm);
      case How is
         when Asymptotic =>
            P := Kolmogorov_Sf (Ops.Sqrt (Real (Cdf_Values'Length)) * D);

         when Exact      =>
            P := Kolmogorov_Exact_Sf (Cdf_Values'Length, D, Scratch);
      end case;
      if P.Fault.Kind /= Ok then
         return (Fault => P.Fault, others => <>);
      end if;
      return
        (Fault => (Kind => Ok), Value => (Statistic => D, P_Value => P.Value));
   end Ks_One_Sample;

   function Kuiper_One_Sample (Cdf_Values : in out Vector) return Outcome is
      E         : constant Error := Prepare (Cdf_Values);
      Dp, Dm, V : Real;
      P         : Support.Result;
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
      return
        (Fault => (Kind => Ok), Value => (Statistic => V, P_Value => P.Value));
   end Kuiper_One_Sample;

   --  Two-sample support. Sorted copies of X and Y are put in Scratch.
   type Walk is record
      C, Up, Down : Long_Long_Integer := 0;
   end record;

   function Rename (E : Error; Name : String) return Error
   is (if E.Kind = Invalid_Input then Invalid (Name, Image (E.Reason)) else E);

   function Load_Two
     (X, Y : Vector; Extra : Natural; Scratch : in out Vector) return Error;
   function Load_Two
     (X, Y : Vector; Extra : Natural; Scratch : in out Vector) return Error
   is
      Ex   : constant Error := Rename (Support.Check_Data (X, 1), "x");
      Ey   : constant Error := Rename (Support.Check_Data (Y, 1), "y");
      Need : constant Natural := X'Length + Y'Length + Extra;
   begin
      if Ex.Kind /= Ok then
         return Ex;
      elsif Ey.Kind /= Ok then
         return Ey;
      elsif Scratch'Length < Need then
         return Invalid ("scratch", "is too short");
      end if;
      for I in 1 .. X'Length loop
         Scratch (Scratch'First + I - 1) := X (X'First + I - 1);
      end loop;
      for I in 1 .. Y'Length loop
         Scratch (Scratch'First + X'Length + I - 1) := Y (Y'First + I - 1);
      end loop;
      Sort (Scratch (Scratch'First .. Scratch'First + X'Length - 1));
      Sort
        (Scratch
           (Scratch'First
            + X'Length
            .. Scratch'First + X'Length + Y'Length - 1));
      return (Kind => Ok);
   end Load_Two;

   function Two_Sample_Walk (M, N : Natural; Scratch : Vector) return Walk;
   function Two_Sample_Walk (M, N : Natural; Scratch : Vector) return Walk is
      F    : constant Natural := Scratch'First;
      I, J : Natural := 0;
      R    : Walk;
      T    : Real;
      A, B : Long_Long_Integer;
      function Xs (K : Positive) return Real
      is (Scratch (F + K - 1));
      function Ys (K : Positive) return Real
      is (Scratch (F + M + K - 1));
   begin
      while I < M or else J < N loop
         if I < M and then J < N then
            T := Ops.Min (Xs (I + 1), Ys (J + 1));
         elsif I < M then
            T := Xs (I + 1);
         else
            T := Ys (J + 1);
         end if;
         while I < M and then Xs (I + 1) = T loop
            I := I + 1;
         end loop;
         while J < N and then Ys (J + 1) = T loop
            J := J + 1;
         end loop;
         A := Long_Long_Integer (I) * Long_Long_Integer (N);
         B := Long_Long_Integer (J) * Long_Long_Integer (M);
         R.Up := Long_Long_Integer'Max (R.Up, A - B);
         R.Down := Long_Long_Integer'Max (R.Down, B - A);
      end loop;
      R.C := Long_Long_Integer'Max (R.Up, R.Down);
      return R;
   end Two_Sample_Walk;

   --  Number of orderings of M and N values, or -1 above the type limit.
   function Exact_Orders (M, N : Natural) return Long_Long_Integer;
   function Exact_Orders (M, N : Natural) return Long_Long_Integer is
      Limit : constant Long_Long_Integer := 2**(Real'Machine_Mantissa - 2);
      Count : Long_Long_Integer := 1;
      Num   : Long_Long_Integer;
   begin
      for I in 1 .. M loop
         Num := Long_Long_Integer (N + I);
         if Num > Long_Long_Integer'Last / Count then
            return -1;
         end if;
         Count := Count * Num / Long_Long_Integer (I);
         if Count > Limit then
            return -1;
         end if;
      end loop;
      return Count;
   end Exact_Orders;

   function Tie_Between (M, N : Natural; Scratch : Vector) return Boolean;
   function Tie_Between (M, N : Natural; Scratch : Vector) return Boolean is
      F : constant Natural := Scratch'First;
   begin
      for I in 0 .. M - 1 loop
         if I + 1 < M and then Scratch (F + I) = Scratch (F + I + 1) then
            return True;
         end if;
         for J in 0 .. N - 1 loop
            if Scratch (F + I) = Scratch (F + M + J) then
               return True;
            end if;
         end loop;
      end loop;
      for J in 0 .. N - 2 loop
         if Scratch (F + M + J) = Scratch (F + M + J + 1) then
            return True;
         end if;
      end loop;
      return False;
   end Tie_Between;

   function Ks_Two_Sample
     (X, Y : Vector; How : Method; Scratch : in out Vector) return Outcome
   is
      M     : constant Natural := X'Length;
      N     : constant Natural := Y'Length;
      Extra : constant Natural := (if How = Exact then N + 1 else 0);
      E     : constant Error := Load_Two (X, Y, Extra, Scratch);
      W     : Walk;
      D, P  : Real;
      Mr    : constant Real := Real (M);
      Nr    : constant Real := Real (N);
   begin
      if E.Kind /= Ok then
         return (Fault => E, others => <>);
      end if;
      W := Two_Sample_Walk (M, N, Scratch);
      D := Real (W.C) / (Mr * Nr);
      if How = Asymptotic then
         declare
            R : constant Support.Result :=
              Kolmogorov_Sf (Ops.Sqrt (Mr * Nr / (Mr + Nr)) * D);
         begin
            if R.Fault.Kind /= Ok then
               return (Fault => R.Fault, others => <>);
            end if;
            P := R.Value;
         end;
      else
         declare
            Total  : constant Long_Long_Integer := Exact_Orders (M, N);
            F      : constant Natural := Scratch'First + M + N;
            Row    : Real;
            Inside : Real;
         begin
            if Total < 0 then
               return
                 (Fault  =>
                    Invalid
                      ("method", "exact null counts exceed the type's limit"),
                  others => <>);
            elsif Tie_Between (M, N, Scratch) then
               return
                 (Fault  =>
                    Invalid ("method", "exact tests require no pooled ties"),
                  others => <>);
            end if;
            for I in 0 .. M loop
               for J in 0 .. N loop
                  declare
                     A       : constant Long_Long_Integer :=
                       Long_Long_Integer (I) * Long_Long_Integer (N);
                     B       : constant Long_Long_Integer :=
                       Long_Long_Integer (J) * Long_Long_Integer (M);
                     In_Band : constant Boolean := abs (A - B) < W.C;
                     Up      : constant Real :=
                       (if I > 0 then Scratch (F + J) else 0.0);
                     Left    : constant Real :=
                       (if J > 0 then Scratch (F + J - 1) else 0.0);
                  begin
                     if I = 0 and then J = 0 then
                        Row := 1.0;
                     elsif In_Band then
                        Row := Up + Left;
                     else
                        Row := 0.0;
                     end if;
                     Scratch (F + J) := Row;
                  end;
               end loop;
            end loop;
            Inside := Scratch (F + N);
            P := (Real (Total) - Inside) / Real (Total);
         end;
      end if;
      return (Fault => (Kind => Ok), Value => (Statistic => D, P_Value => P));
   end Ks_Two_Sample;

   function Kuiper_Two_Sample
     (X, Y : Vector; Scratch : in out Vector) return Outcome
   is
      M  : constant Natural := X'Length;
      N  : constant Natural := Y'Length;
      E  : constant Error := Load_Two (X, Y, 0, Scratch);
      Mr : constant Real := Real (M);
      Nr : constant Real := Real (N);
      W  : Walk;
      V  : Real;
      R  : Support.Result;
   begin
      if E.Kind /= Ok then
         return (Fault => E, others => <>);
      end if;
      W := Two_Sample_Walk (M, N, Scratch);
      V := Real (W.Up + W.Down) / (Mr * Nr);
      R := Kuiper_Sf (Ops.Sqrt (Mr * Nr / (Mr + Nr)) * V);
      if R.Fault.Kind /= Ok then
         return (Fault => R.Fault, others => <>);
      end if;
      return
        (Fault => (Kind => Ok), Value => (Statistic => V, P_Value => R.Value));
   end Kuiper_Two_Sample;
end Ricemath_Descriptive_Stats.Ecdf;
