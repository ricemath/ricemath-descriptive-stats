with Ada.Numerics;
with Ada.Numerics.Generic_Elementary_Functions;
with Ricemath_Descriptive_Stats.Float_Ops;

package body Ricemath_Descriptive_Stats.Correlation
  with
    SPARK_Mode => Off  --  Floating arithmetic is not modeled by proof tools.
is
   package Ops is new Ricemath_Descriptive_Stats.Float_Ops (Real);
   package Math64 is new
     Ada.Numerics.Generic_Elementary_Functions (Long_Float);
   type Sum is record
      S, C : Real := 0.0;
   end record;
   procedure Add (S : in out Sum; X : Real);
   function Bounded (R : Real) return Result;
   function Check_Data
     (Name : String; X : Vector; Minimum : Positive) return Error;
   function Check_Pair (X, Y : Vector) return Error;
   function Center (X : Vector) return Real;
   function Check_Scratch (N, Room : Natural) return Error;
   procedure Pair_Sort (X, Y : in out Vector);
   function Rank_Of (Sorted : Vector; V : Real) return Real;
   function Pair_Count (N : Natural) return Result;
   function Ratio (Numerator, FX, FY : Real) return Result;
   function Tied (X, Y : Vector; Joint : Boolean) return Real;
   function Inversions (X, Buffer : in out Vector) return Real;
   function Log_Gamma (Z : Long_Float) return Long_Float;
   function Beta_Lower (A, B, X : Long_Float) return Long_Float;
   function Test_Tail
     (R : Result; N : Natural; Alt : Alternative) return Result;
   procedure Add (S : in out Sum; X : Real) is
      T : constant Real := S.S + X;
   begin
      S.C := S.C + (if abs S.S >= abs X then (S.S - T) + X else (X - T) + S.S);
      S.S := T;
   end Add;
   function Value (S : Sum) return Real
   is (S.S + S.C);
   function Fail (E : Error) return Result
   is (Fault => E, others => <>);
   function Bounded (R : Real) return Result is
   begin
      if not Ops.Is_Finite (R) then
         return
           Fail
             (No_Value_Error ("the result is not a finite value of the type"));
      end if;
      return
        (Fault     => (Kind => Ok),
         Statistic => Real'Min (1.0, Real'Max (-1.0, R)),
         P_Value   => 0.0);
   end Bounded;
   function Check_Data
     (Name : String; X : Vector; Minimum : Positive) return Error is
   begin
      if X'Length < Minimum then
         return Invalid (Name, "has too few values");
      end if;
      for V of X loop
         if not Ops.Is_Finite (V) then
            return
              Invalid
                (Name, "every value must be finite (no NaN, no infinity)");
         end if;
      end loop;
      if Long_Long_Integer (X'Length) >= 2**Real'Machine_Mantissa then
         return Invalid (Name, "has too many values for this type");
      end if;
      return (Kind => Ok);
   end Check_Data;
   function Check_Pair (X, Y : Vector) return Error is
      E : constant Error := Check_Data ("x", X, 2);
   begin
      if E.Kind /= Ok then
         return E;
      end if;
      if X'Length /= Y'Length then
         return Invalid ("y", "must have the same length as x");
      end if;
      return Check_Data ("y", Y, 2);
   end Check_Pair;
   function Center (X : Vector) return Real is
      S, Correction : Sum;
      Mean          : Real;
   begin
      for V of X loop
         Add (S, V);
      end loop;
      Mean := Value (S) / Real (X'Length);
      for V of X loop
         Add (Correction, V - Mean);
      end loop;
      return Mean + Value (Correction) / Real (X'Length);
   end Center;
   function Pearson (X, Y : Vector) return Result is
      E                   : constant Error := Check_Pair (X, Y);
      Cross, XX, YY       : Sum;
      MX, MY, DX, DY, Den : Real;
   begin
      if E.Kind /= Ok then
         return Fail (E);
      end if;
      MX := Center (X);
      MY := Center (Y);
      for I in 0 .. X'Length - 1 loop
         DX := X (X'First + I) - MX;
         DY := Y (Y'First + I) - MY;
         Add (Cross, DX * DY);
         Add (XX, DX * DX);
         Add (YY, DY * DY);
      end loop;
      if Value (XX) = 0.0 or Value (YY) = 0.0 then
         return Fail (No_Value_Error ("zero variance"));
      end if;
      Den :=
        (if Value (XX) = Value (YY)
         then Value (XX)
         else Ops.Sqrt (Value (XX)) * Ops.Sqrt (Value (YY)));
      return Bounded (Value (Cross) / Den);
   end Pearson;
   function Check_Scratch (N, Room : Natural) return Error is
   begin
      if N > Natural'Last / 3 then
         return Invalid ("scratch", "length overflow");
      elsif Room < 3 * N then
         return Invalid ("scratch", "is too short");
      end if;
      return (Kind => Ok);
   end Check_Scratch;
   --  Sort paired arrays lexicographically. Equal signed zeros are ties.
   procedure Pair_Sort (X, Y : in out Vector) is
      N : constant Natural := X'Length;
      function Less_At (I, J : Natural) return Boolean
      is (X (X'First + I) < X (X'First + J)
          or else (X (X'First + I) = X (X'First + J)
                   and then Y (Y'First + I) < Y (Y'First + J)));
      procedure Swap (I, J : Natural);
      procedure Sift (Start, Last : Natural);
      procedure Swap (I, J : Natural) is
         A : constant Real := X (X'First + I);
         B : constant Real := Y (Y'First + I);
      begin
         X (X'First + I) := X (X'First + J);
         X (X'First + J) := A;
         Y (Y'First + I) := Y (Y'First + J);
         Y (Y'First + J) := B;
      end Swap;
      procedure Sift (Start, Last : Natural) is
         Root  : Natural := Start;
         Child : Natural;
      begin
         while Root < Last / 2 loop
            Child := 2 * Root + 1;
            if Child + 1 < Last and then Less_At (Child, Child + 1) then
               Child := Child + 1;
            end if;
            exit when not Less_At (Root, Child);
            Swap (Root, Child);
            Root := Child;
         end loop;
      end Sift;
   begin
      for Root in reverse 0 .. N / 2 - 1 loop
         Sift (Root, N);
      end loop;
      for Last in reverse 1 .. N - 1 loop
         Swap (0, Last);
         Sift (0, Last);
      end loop;
   end Pair_Sort;
   function Rank_Of (Sorted : Vector; V : Real) return Real is
      function Partition (Upper : Boolean) return Natural;
      function Partition (Upper : Boolean) return Natural is
         L : Natural := 0;
         H : Natural := Sorted'Length;
         M : Natural;
      begin
         while L < H loop
            M := L + (H - L) / 2;
            if Sorted (Sorted'First + M) < V
              or else (Upper and then Sorted (Sorted'First + M) = V)
            then
               L := M + 1;
            else
               H := M;
            end if;
         end loop;
         return L;
      end Partition;
   begin
      return (Real (Partition (False)) + Real (Partition (True)) + 1.0) * 0.5;
   end Rank_Of;
   function Spearman (X, Y : Vector; Scratch : in out Vector) return Result is
      E : Error := Check_Pair (X, Y);
      N : constant Natural := X'Length;
      B : constant Positive := Scratch'First;
   begin
      if E.Kind /= Ok then
         return Fail (E);
      end if;
      E := Check_Scratch (N, Scratch'Length);
      if E.Kind /= Ok then
         return Fail (E);
      end if;
      Scratch (B .. B + N - 1) := X;
      Scratch (B + N .. B + 2 * N - 1) := X;
      Pair_Sort (Scratch (B .. B + N - 1), Scratch (B + N .. B + 2 * N - 1));
      for I in 0 .. N - 1 loop
         Scratch (B + N + I) :=
           Rank_Of (Scratch (B .. B + N - 1), X (X'First + I));
      end loop;
      Scratch (B .. B + N - 1) := Y;
      Scratch (B + 2 * N .. B + 3 * N - 1) := Y;
      Pair_Sort
        (Scratch (B .. B + N - 1), Scratch (B + 2 * N .. B + 3 * N - 1));
      for I in 0 .. N - 1 loop
         Scratch (B + 2 * N + I) :=
           Rank_Of (Scratch (B .. B + N - 1), Y (Y'First + I));
      end loop;
      return
        Pearson
          (Scratch (B + N .. B + 2 * N - 1),
           Scratch (B + 2 * N .. B + 3 * N - 1));
   end Spearman;
   function Pair_Count (N : Natural) return Result is
      A : constant Long_Long_Integer := Long_Long_Integer (N);
      P : constant Long_Long_Integer := A * (A - 1) / 2;
   begin
      if P >= 2**Real'Machine_Mantissa then
         return Fail (Invalid ("x", "pair count is not exact in this type"));
      end if;
      return (Fault => (Kind => Ok), Statistic => Real (P), P_Value => 0.0);
   end Pair_Count;
   function Ratio (Numerator, FX, FY : Real) return Result is
      Den : Real;
   begin
      if FX = 0.0 or FY = 0.0 then
         return Fail (No_Value_Error ("all pairs tied in an input"));
      end if;
      Den := (if FX = FY then FX else Ops.Sqrt (FX) * Ops.Sqrt (FY));
      return Bounded (Numerator / Den);
   end Ratio;
   function Kendall_Tau_B (X, Y : Vector) return Result is
      E              : constant Error := Check_Pair (X, Y);
      P              : Result;
      NC, ND, N1, N2 : Real := 0.0;
   begin
      if E.Kind /= Ok then
         return Fail (E);
      end if;
      P := Pair_Count (X'Length);
      if P.Fault.Kind /= Ok then
         return P;
      end if;
      for I in 0 .. X'Length - 1 loop
         for J in I + 1 .. X'Length - 1 loop
            declare
               XI : constant Real := X (X'First + I);
               XJ : constant Real := X (X'First + J);
               YI : constant Real := Y (Y'First + I);
               YJ : constant Real := Y (Y'First + J);
            begin
               if XI = XJ then
                  N1 := N1 + 1.0;
               end if;
               if YI = YJ then
                  N2 := N2 + 1.0;
               end if;
               if XI /= XJ and YI /= YJ then
                  if (XI < XJ) = (YI < YJ) then
                     NC := NC + 1.0;
                  else
                     ND := ND + 1.0;
                  end if;
               end if;
            end;
         end loop;
      end loop;
      return Ratio (NC - ND, P.Statistic - N1, P.Statistic - N2);
   end Kendall_Tau_B;
   function Tied (X, Y : Vector; Joint : Boolean) return Real is
      Run, Total : Real := 0.0;
   begin
      for I in 0 .. X'Length - 1 loop
         if I > 0
           and then X (X'First + I) = X (X'First + I - 1)
           and then (not Joint or else Y (Y'First + I) = Y (Y'First + I - 1))
         then
            Total := Total + Run;
            Run := Run + 1.0;
         else
            Run := 1.0;
         end if;
      end loop;
      return Total;
   end Tied;
   function Inversions (X, Buffer : in out Vector) return Real is
      N                      : constant Natural := X'Length;
      Width                  : Positive := 1;
      Start, Last, Mid, I, J : Natural;
      Total                  : Real := 0.0;
   begin
      while Width < N loop
         Start := 0;
         while Start < N loop
            Last := Natural'Min (Start + 2 * Width, N);
            Mid := Natural'Min (Start + Width, Last);
            I := Start;
            J := Mid;
            for K in Start .. Last - 1 loop
               if J < Last
                 and then (I >= Mid or else X (X'First + J) < X (X'First + I))
               then
                  Total := Total + Real (Mid - I);
                  Buffer (Buffer'First + K) := X (X'First + J);
                  J := J + 1;
               else
                  Buffer (Buffer'First + K) := X (X'First + I);
                  I := I + 1;
               end if;
            end loop;
            Start := Start + 2 * Width;
         end loop;
         X := Buffer;
         Width := Width * 2;
      end loop;
      return Total;
   end Inversions;
   function Kendall_Tau_B_Merge
     (X, Y : Vector; Scratch : in out Vector) return Result
   is
      E              : Error := Check_Pair (X, Y);
      P              : Result;
      N              : constant Natural := X'Length;
      B              : constant Positive := Scratch'First;
      N1, N2, N3, ND : Real;
   begin
      if E.Kind /= Ok then
         return Fail (E);
      end if;
      P := Pair_Count (N);
      if P.Fault.Kind /= Ok then
         return P;
      end if;
      E := Check_Scratch (N, Scratch'Length);
      if E.Kind /= Ok then
         return Fail (E);
      end if;
      declare
         SX     : Vector renames Scratch (B .. B + N - 1);
         SY     : Vector renames Scratch (B + N .. B + 2 * N - 1);
         Buffer : Vector renames Scratch (B + 2 * N .. B + 3 * N - 1);
      begin
         SX := X;
         SY := Y;
         Pair_Sort (SX, SY);
         N1 := Tied (SX, SY, False);
         N3 := Tied (SX, SY, True);
         ND := Inversions (SY, Buffer);
         N2 := Tied (SY, SY, False);
      end;
      return
        Ratio
          (P.Statistic - N1 - N2 + N3 - 2.0 * ND,
           P.Statistic - N1,
           P.Statistic - N2);
   end Kendall_Tau_B_Merge;
   --  All gamma arguments are positive integers or half integers.
   --  Gamma(z+1)=z Gamma(z), Gamma(1)=1, Gamma(1/2)=sqrt(pi).
   function Log_Gamma (Z : Long_Float) return Long_Float is
      X : Long_Float := Z;
      S : Long_Float := 0.0;
   begin
      while X > 1.0 loop
         X := X - 1.0;
         S := S + Math64.Log (X);
      end loop;
      return S + (if X = 0.5 then 0.5 * Math64.Log (Ada.Numerics.Pi) else 0.0);
   end Log_Gamma;
   function Beta_Lower (A, B, X : Long_Float) return Long_Float is
      Tiny                   : constant Long_Float :=
        2.0**(-1022) / Long_Float'Model_Epsilon;
      function Protect (V : Long_Float) return Long_Float
      is (if abs V < Tiny then (if V < 0.0 then -Tiny else Tiny) else V);
      C                      : Long_Float := 1.0;
      D                      : Long_Float :=
        1.0 / Protect (1.0 - (A + B) * X / (A + 1.0));
      H                      : Long_Float := D;
      M, Twice, Even, Odd, L : Long_Float;
      type Numerators is array (1 .. 2) of Long_Float;
   begin
      for K in 1 .. 10_000 loop
         M := Long_Float (K);
         Twice := 2.0 * M;
         Even := M * (B - M) * X / ((A + Twice - 1.0) * (A + Twice));
         Odd := -(A + M) * (A + B + M) * X / ((A + Twice) * (A + Twice + 1.0));
         for V of Numerators'[Even, Odd] loop
            D := 1.0 / Protect (1.0 + V * D);
            C := Protect (1.0 + V / C);
            H := H * (D * C);
         end loop;
         if abs (D * C - 1.0) <= 4.0 * Long_Float'Model_Epsilon then
            L :=
              Log_Gamma (A + B)
              - Log_Gamma (A)
              - Log_Gamma (B)
              + A * Math64.Log (X)
              + B * Math64.Log (1.0 - X);
            return Math64.Exp (L) * H / A;
         end if;
      end loop;
      return Long_Float (Ops.NaN);
   end Beta_Lower;
   function Test_Tail
     (R : Result; N : Natural; Alt : Alternative) return Result
   is
      R64    : constant Long_Float := Long_Float (R.Statistic);
      A      : constant Long_Float := (Long_Float (N) - 2.0) * 0.5;
      W      : constant Long_Float := (1.0 - R64) * (1.0 + R64);
      Two, P : Long_Float;
      Answer : Result := R;
   begin
      if R.Fault.Kind /= Ok then
         return R;
      end if;
      if W = 0.0 then
         Two := 0.0;
      elsif R64 = 0.0 then
         Two := 1.0;
      elsif W > A / (A + 0.5) then
         Two := 1.0 - Beta_Lower (0.5, A, R64 * R64);
      else
         Two := Beta_Lower (A, 0.5, W);
      end if;
      if Two /= Two then
         return Fail (No_Value_Error ("incomplete beta did not converge"));
      end if;
      P := Two * 0.5;
      if Alt = Two_Sided then
         P := Two;
      elsif (Alt = Greater and R64 < 0.0) or (Alt = Less and R64 > 0.0) then
         P := 1.0 - P;
      end if;
      Answer.P_Value := Real (Long_Float'Min (1.0, Long_Float'Max (0.0, P)));
      return Answer;
   end Test_Tail;
   function Pearson_Test (X, Y : Vector; Alt : Alternative) return Result is
      E : constant Error := Check_Data ("x", X, 3);
   begin
      if E.Kind /= Ok then
         return Fail (E);
      end if;
      return Test_Tail (Pearson (X, Y), X'Length, Alt);
   end Pearson_Test;
   function Spearman_Test
     (X, Y : Vector; Alt : Alternative; Scratch : in out Vector) return Result
   is
      E : constant Error := Check_Data ("x", X, 3);
   begin
      if E.Kind /= Ok then
         return Fail (E);
      end if;
      return Test_Tail (Spearman (X, Y, Scratch), X'Length, Alt);
   end Spearman_Test;
end Ricemath_Descriptive_Stats.Correlation;
