with Ada.Containers.Generic_Array_Sort;
with Ada.Numerics;
with Ricemath_Descriptive_Stats.Float_Ops;
with Ricemath_Descriptive_Stats.Sums;

package body Ricemath_Descriptive_Stats.Wilcoxon
  with
    SPARK_Mode => Off  --  Floating arithmetic is not modeled by proof tools.
is
   use Support;
   package Ops is new Ricemath_Descriptive_Stats.Float_Ops (Real);
   package Ops64 is new Ricemath_Descriptive_Stats.Float_Ops (Long_Float);
   package Sums is new Ricemath_Descriptive_Stats.Sums (Real);
   use Sums;
   function Before (A, B : Real) return Boolean
   is (Ops.Total_Cmp (A, B) < 0);
   procedure Sort is new
     Ada.Containers.Generic_Array_Sort (Positive, Real, Vector, Before);
   function Failed (E : Error) return Outcome
   is (Fault => E, others => <>);
   --  erfc(x) in Long_Float: a series below 1/2, else a continued fraction.
   function Erfc_Pos (X : Long_Float) return Long_Float;
   function Erfc_Pos (X : Long_Float) return Long_Float is
      Root_Pi : constant Long_Float := Ops64.Sqrt (Ada.Numerics.Pi);
      X2      : constant Long_Float := X * X;
      Term    : Long_Float := X;
      Total   : Long_Float := X;
      T       : Long_Float := X;
   begin
      if X > 40.0 then
         return 0.0;
      elsif X < 0.5 then
         for N in 0 .. 60 loop
            Term := Term * (2.0 * X2) / Long_Float (2 * N + 3);
            Total := Total + Term;
         end loop;
         return 1.0 - 2.0 / Root_Pi * Ops64.Exp (-X2) * Total;
      end if;
      for K in reverse 1 .. 1_000 loop
         T := X + (Long_Float (K) / 2.0) / T;
      end loop;
      return Ops64.Exp (-X2) / Root_Pi / T;
   end Erfc_Pos;
   function Erfc (X : Long_Float) return Long_Float
   is (if X < 0.0 then 2.0 - Erfc_Pos (-X) else Erfc_Pos (X));
   function Normal_Sf (Z : Real) return Real
   is (0.5 * Real (Erfc (Long_Float (Z * Real (Ops64.Sqrt (2.0) / 2.0)))));
   --  Count of values of the sorted slice below V (or at most V).
   function Count_Of
     (Sorted : Vector; V : Real; Equal : Boolean) return Natural;
   function Count_Of
     (Sorted : Vector; V : Real; Equal : Boolean) return Natural
   is
      Count : Natural := 0;
   begin
      for S of Sorted loop
         if S < V or else (Equal and then S = V) then
            Count := Count + 1;
         end if;
      end loop;
      return Count;
   end Count_Of;
   --  Average rank (from 1) of V in the sorted slice.
   function Sorted_Rank (Sorted : Vector; V : Real) return Real
   is ((Real (Count_Of (Sorted, V, False))
        + Real (Count_Of (Sorted, V, True))
        + 1.0)
       * 0.5);
   --  Tie sum of t^3 - t over the groups of equal sorted values.
   function Tie_Sum (Sorted : Vector) return Real;
   function Tie_Sum (Sorted : Vector) return Real is
      Total : Sum;
      T     : Real := 0.0;
   begin
      for I in Sorted'Range loop
         if I > Sorted'First and then Sorted (I - 1) >= Sorted (I) then
            T := T + 1.0;
         else
            Add (Total, T * T * T - T);
            T := 1.0;
         end if;
      end loop;
      Add (Total, T * T * T - T);
      return Value (Total);
   end Tie_Sum;
   --  P(T <= Limit), or by symmetry 1 - P(T <= Rank_Sum - Limit - 1).
   function Cdf (Limit, Rank_Sum, Total : Real; Freq : Vector) return Real;
   function Cdf (Limit, Rank_Sum, Total : Real; Freq : Vector) return Real is
      Complement : constant Boolean := Limit > Rank_Sum * 0.5;
      Cutoff     : constant Real :=
        (if Complement then Rank_Sum - Limit - 1.0 else Limit);
      S          : Sum;
      K          : Real := 0.0;
   begin
      for F of Freq loop
         exit when K > Cutoff;
         Add (S, F);
         K := K + 1.0;
      end loop;
      return
        (if Complement then 1.0 - Value (S) / Total else Value (S) / Total);
   end Cdf;
   function Exact_P
     (Stat : Real; R : Natural; Alt : Alternative; Freq : in out Vector)
      return Real;
   function Exact_P
     (Stat : Real; R : Natural; Alt : Alternative; Freq : in out Vector)
      return Real
   is
      F     : constant Positive := Freq'First;
      Total : Real := 1.0;
   begin
      Freq := [others => 0.0];
      Freq (F) := 1.0;
      for I in 1 .. R loop
         for K in reverse F + I .. Freq'Last loop
            Freq (K) := Freq (K) + Freq (K - I);
         end loop;
         Total := Total * 2.0;
      end loop;
      declare
         Count  : constant Real := Real (R);
         Sum_R  : constant Real := Count * (Count + 1.0) * 0.5;
         Low_P  : constant Real := Cdf (Stat, Sum_R, Total, Freq);
         High_P : constant Real := Cdf (Sum_R - Stat, Sum_R, Total, Freq);
      begin
         return
           (case Alt is
              when Less      => Low_P,
              when Greater   => High_P,
              when Two_Sided => Ops.Min (2.0 * Ops.Min (Low_P, High_P), 1.0));
      end;
   end Exact_P;
   procedure Approximate
     (Stat, R, N0, Ties : Real;
      Alt               : Alternative;
      Continuity        : Boolean;
      P                 : out Real;
      Good              : out Boolean);
   procedure Approximate
     (Stat, R, N0, Ties : Real;
      Alt               : Alternative;
      Continuity        : Boolean;
      P                 : out Real;
      Good              : out Boolean)
   is
      Mean     : constant Real := (R * (R + 1.0) - N0 * (N0 + 1.0)) / 4.0;
      Variance : constant Real :=
        (R * (R + 1.0) * (2.0 * R + 1.0) - N0 * (N0 + 1.0) * (2.0 * N0 + 1.0))
        / 24.0
        - Ties / 48.0;
   begin
      P := 0.0;
      Good := Variance > 0.0;
      if Good then
         declare
            Sigma : constant Real := Ops.Sqrt (Variance);
            C     : constant Real := (if Continuity then 0.5 else 0.0);
            Diff  : constant Real := Stat - Mean;
         begin
            P :=
              (case Alt is
                 when Less      => Normal_Sf (-(Diff + C) / Sigma),
                 when Greater   => Normal_Sf ((Diff - C) / Sigma),
                 when Two_Sided =>
                   Ops.Min (2.0 * Normal_Sf ((abs Diff - C) / Sigma), 1.0));
         end;
      end if;
   end Approximate;
   --  Copy the absolute values that take part (zeros dropped for Wilcox).
   procedure Fill_Ranks
     (Data : Vector; Zero : Zero_Method; Ranks : out Vector);
   procedure Fill_Ranks (Data : Vector; Zero : Zero_Method; Ranks : out Vector)
   is
      Slot : Natural := 0;
   begin
      goto Here;
      <<Here>>
      for V of Data loop
         if Zero /= Wilcox or else V /= 0.0 then
            Ranks (Ranks'First + Slot) := abs V;
            Slot := Slot + 1;
         end if;
      end loop;
   end Fill_Ranks;
   --  True when the sorted ranks cannot give an exact test.
   function Exact_Unfit (Ranks : Vector; R : Natural) return Boolean;
   function Exact_Unfit (Ranks : Vector; R : Natural) return Boolean
   is (R >= Real'Machine_Mantissa
       or else Ranks (Ranks'First) = 0.0
       or else (for some I in Ranks'First + 1 .. Ranks'First + (R - 1) =>
                  Ranks (I - 1) = Ranks (I)));
   function Wilcoxon
     (Data       : Vector;
      Zero       : Zero_Method;
      Alt        : Alternative;
      How        : Method;
      Continuity : Boolean;
      Scratch    : in out Vector) return Outcome
   is
      E     : constant Error := Check_Data (Data, 1);
      Zeros : constant Natural :=
        Count_Of (Data, 0.0, True) - Count_Of (Data, 0.0, False);
      R     : constant Natural :=
        (if Zero = Wilcox then Data'Length - Zeros else Data'Length);
      Need  : constant Long_Long_Integer :=
        (if How = Exact
         then Long_Long_Integer (R) * (Long_Long_Integer (R) + 1) / 4 + 1
         else Long_Long_Integer (R));
      F     : constant Positive := Scratch'First;
      Pos   : Sum;
      P     : Real;
      Good  : Boolean := True;
   begin
      if E.Kind /= Ok then
         return Failed (E);
      elsif Scratch'Length < Data'Length
        or else Long_Long_Integer (Scratch'Length) < Need
      then
         return Failed (Invalid ("scratch", "is too short"));
      elsif R = 0 then
         return Failed (No_Value_Error ("no nonzero differences"));
      end if;
      declare
         Ranks : Vector renames Scratch (F .. F + (R - 1));
      begin
         Fill_Ranks (Data, Zero, Ranks);
         Sort (Ranks);
         if How = Exact and then Exact_Unfit (Ranks, R) then
            return
              Failed
                (Invalid
                   ("method",
                    "exact requires distinct nonzero ranks"
                    & " and an exact count"));
         end if;
         for V of Data loop
            if V > 0.0 then
               Add (Pos, Sorted_Rank (Ranks, abs V));
            elsif V = 0.0 and then Zero = Zsplit then
               Add (Pos, Sorted_Rank (Ranks, 0.0) * 0.5);
            end if;
         end loop;
         declare
            Stat : constant Real := Value (Pos);
         begin
            if How = Exact then
               P :=
                 Exact_P
                   (Stat, R, Alt, Scratch (F .. F + (Natural (Need) - 1)));
            else
               Approximate
                 (Stat,
                  Real (R),
                  (if Zero = Pratt then Real (Zeros) else 0.0),
                  Tie_Sum
                    (if Zero = Pratt
                     then Ranks (F + Zeros .. F + (R - 1))
                     else Ranks),
                  Alt,
                  Continuity,
                  P,
                  Good);
               if not Good then
                  return Failed (No_Value_Error ("normal variance is zero"));
               end if;
            end if;
            return
              (Fault => (Kind => Ok),
               Value => (Statistic => Stat, P_Value => P));
         end;
      end;
   end Wilcoxon;

   --  Exact CDF P(U <= U0) of the null counts; reflection above the middle.
   function Mw_Cdf (Freq : Vector; U, Product, Total : Real) return Real;
   function Mw_Cdf (Freq : Vector; U, Product, Total : Real) return Real is
      Reflected : constant Boolean := U > Product * 0.5;
      Cutoff    : constant Real :=
        (if Reflected then Product - U - 1.0 else U);
      S         : Sum;
      K         : Real := 0.0;
   begin
      for Frequency of Freq loop
         exit when K > Cutoff;
         Add (S, Frequency);
         K := K + 1.0;
      end loop;
      return
        (if Reflected then (Total - Value (S)) / Total else Value (S) / Total);
   end Mw_Cdf;
   --  Data checks of Rust check_data for a named sample (at least one value).
   function Check_Sample (Name : String; V : Vector) return Error;
   function Check_Sample (Name : String; V : Vector) return Error
   is (if V'Length < 1
       then Invalid (Name, "has too few values")
       elsif (for some E of V => not Ops.Is_Finite (E))
       then Invalid (Name, "every value must be finite (no NaN, no infinity)")
       elsif Long_Long_Integer (V'Length) >= 2**Real'Machine_Mantissa
       then Invalid (Name, "has too many values for this type")
       else (Kind => Ok));
   --  C(n+m, m) when it is at most 2**(mantissa-2); False when it is above.
   procedure Exact_Total (M, N : Natural; Total : out Real; Fit : out Boolean);
   procedure Exact_Total (M, N : Natural; Total : out Real; Fit : out Boolean)
   is
      Limit : constant Long_Long_Long_Integer :=
        2**(Real'Machine_Mantissa - 2);
      Count : Long_Long_Long_Integer := 1;
   begin
      Total := 0.0;
      Fit := True;
      for I in 1 .. M loop
         Count :=
           Count * Long_Long_Long_Integer (N + I) / Long_Long_Long_Integer (I);
         if Count > Limit then
            Fit := False;
            return;
         end if;
      end loop;
      Total := Real (Count);
   end Exact_Total;
   function Has_Ties (Pooled : Vector) return Boolean
   is (for some I in Pooled'First + 1 .. Pooled'Last =>
         Pooled (I - 1) = Pooled (I));
   --  Exact P value; Freq is the scratch slice for the null counts.
   function Exact_Mw_P
     (Freq  : in out Vector;
      M, N  : Natural;
      Stat  : Real;
      Total : Real;
      Alt   : Alternative) return Real;
   function Exact_Mw_P
     (Freq  : in out Vector;
      M, N  : Natural;
      Stat  : Real;
      Total : Real;
      Alt   : Alternative) return Real
   is
      F                 : constant Positive := Freq'First;
      Prod              : constant Real := Real (M) * Real (N);
      Less_P, Greater_P : Real;
   begin
      Freq := [others => 0.0];
      Freq (F) := 1.0;
      for I in 1 .. M loop
         for K in reverse F + N + I .. Freq'Last loop
            Freq (K) := Freq (K) - Freq (K - N - I);
         end loop;
         for K in F + I .. Freq'Last loop
            Freq (K) := Freq (K) + Freq (K - I);
         end loop;
      end loop;
      Less_P := Mw_Cdf (Freq, Stat, Prod, Total);
      Greater_P := Mw_Cdf (Freq, Prod - Stat, Prod, Total);
      return
        (case Alt is
           when Less      => Less_P,
           when Greater   => Greater_P,
           when Two_Sided => Ops.Min (2.0 * Ops.Min (Less_P, Greater_P), 1.0));
   end Exact_Mw_P;
   function Mann_Whitney
     (X, Y       : Vector;
      Alt        : Alternative;
      How        : Method;
      Continuity : Boolean;
      Scratch    : in out Vector) return Outcome
   is
      EX    : constant Error := Check_Sample ("x", X);
      EY    : constant Error := Check_Sample ("y", Y);
      M     : constant Natural := X'Length;
      N     : constant Natural := Y'Length;
      Size  : constant Natural := M + N;
      Half  : constant Long_Long_Integer :=
        (if How = Exact
         then Long_Long_Integer (M) * Long_Long_Integer (N) / 2 + 1
         else 0);
      F     : constant Positive := Scratch'First;
      RM    : constant Real := Real (M);
      RN    : constant Real := Real (N);
      Total : Real := 0.0;
      Fit   : Boolean := True;
      Ranks : Sum;
      P     : Real;
   begin
      if EX.Kind /= Ok then
         return Failed (EX);
      elsif EY.Kind /= Ok then
         return Failed (EY);
      elsif Scratch'Length < Size
        or else Long_Long_Integer (Scratch'Length) < Half
      then
         return Failed (Invalid ("scratch", "is too short"));
      end if;
      declare
         Pooled : Vector renames Scratch (F .. F + (Size - 1));
      begin
         Pooled (F .. F + (M - 1)) := X;
         Pooled (F + M .. F + (Size - 1)) := Y;
         Sort (Pooled);
         if How = Exact then
            if Has_Ties (Pooled) then
               return
                 Failed
                   (Invalid ("method", "exact tests require no pooled ties"));
            end if;
            Exact_Total (M, N, Total, Fit);
            if not Fit then
               return
                 Failed
                   (Invalid
                      ("method", "exact null counts exceed the type's limit"));
            end if;
         end if;
         for V of X loop
            Add (Ranks, Sorted_Rank (Pooled, V));
         end loop;
         declare
            Stat : constant Real := Value (Ranks) - RM * (RM + 1.0) * 0.5;
         begin
            if How = Exact then
               P :=
                 Exact_Mw_P
                   (Scratch (F .. F + (Natural (Half) - 1)),
                    M,
                    N,
                    Stat,
                    Total,
                    Alt);
            else
               declare
                  RS       : constant Real := Real (Size);
                  Variance : constant Real :=
                    RM
                    * RN
                    / 12.0
                    * (RS + 1.0 - Tie_Sum (Pooled) / (RS * (RS - 1.0)));
               begin
                  if Variance <= 0.0 then
                     return
                       Failed
                         (No_Value_Error
                            ("the pooled ranks have zero variance"));
                  end if;
                  declare
                     Diff  : constant Real := Stat - RM * RN * 0.5;
                     C     : constant Real :=
                       (if Continuity then 0.5 else 0.0);
                     Sigma : constant Real := Ops.Sqrt (Variance);
                  begin
                     P :=
                       (case Alt is
                          when Less      => Normal_Sf (-(Diff + C) / Sigma),
                          when Greater   => Normal_Sf ((Diff - C) / Sigma),
                          when Two_Sided =>
                            Ops.Min
                              (2.0 * Normal_Sf ((abs Diff - C) / Sigma), 1.0));
                  end;
               end;
            end if;
            return
              (Fault => (Kind => Ok),
               Value => (Statistic => Stat, P_Value => P));
         end;
      end;
   end Mann_Whitney;
end Ricemath_Descriptive_Stats.Wilcoxon;
