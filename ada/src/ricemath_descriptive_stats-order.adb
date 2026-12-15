with Ada.Containers.Generic_Array_Sort;
with Ricemath_Descriptive_Stats.Float_Ops;

package body Ricemath_Descriptive_Stats.Order
  with
    SPARK_Mode => Off  --  Floating arithmetic is not modeled by proof tools.
is
   use Support;
   package Ops is new Ricemath_Descriptive_Stats.Float_Ops (Real);
   function Before (A, B : Real) return Boolean
   is (Ops.Total_Cmp (A, B) < 0);
   procedure Sort is new
     Ada.Containers.Generic_Array_Sort (Positive, Real, Vector, Before);
   procedure Sort_Values (Data : in out Vector; Fault : out Error) is
   begin
      Fault := Check_Data (Data, 0);
      if Fault.Kind = Ok then
         Sort (Data);
      end if;
   end Sort_Values;
   function Median (Data : in out Vector) return Result is
      E   : constant Error := Check_Data (Data, 1);
      Mid : constant Natural := Data'Length / 2;
   begin
      if E.Kind /= Ok then
         return (Fault => E, others => <>);
      end if;
      Sort (Data);
      return
        (Fault => (Kind => Ok),
         Value =>
           (if Data'Length mod 2 = 1
            then Data (Data'First + Mid)
            else
              Midpoint
                (Data (Data'First + Mid - 1), Data (Data'First + Mid))));
   end Median;
   procedure Rank
     (Data     : Vector;
      Method   : Tie_Method;
      Work     : in out Positions;
      Out_Data : in out Vector;
      Fault    : out Error)
   is
      N           : constant Natural := Data'Length;
      function Item (I : Natural) return Real
      is (Data (Data'First + I));
      function Before (I, J : Natural) return Boolean
      is (Item (I) < Item (J) or else (Item (I) = Item (J) and then I < J));
      procedure Sort_Positions is new
        Ada.Containers.Generic_Array_Sort
          (Positive,
           Natural,
           Positions,
           Before);
      Start, Stop : Natural := 0;
      Dense_Rank  : Real := 0.0;
   begin
      Fault := Check_Data (Data, 1);
      if Fault.Kind /= Ok then
         return;
      elsif Work'Length < N then
         Fault := Invalid ("order", "is too short");
         return;
      elsif Out_Data'Length < N then
         Fault := Invalid ("out", "is too short");
         return;
      end if;
      for I in 0 .. N - 1 loop
         Work (Work'First + I) := I;
      end loop;
      Sort_Positions (Work (Work'First .. Work'First + (N - 1)));
      while Start < N loop
         Stop := Start + 1;
         while Stop < N
           and then Item (Work (Work'First + Stop))
                    <= Item (Work (Work'First + Start))
         loop
            Stop := Stop + 1;
         end loop;
         Dense_Rank := Dense_Rank + 1.0;
         for J in Start .. Stop - 1 loop
            Out_Data (Out_Data'First + Work (Work'First + J)) :=
              (case Method is
                 when Average => (Real (Start) + 1.0 + Real (Stop)) * 0.5,
                 when Min     => Real (Start) + 1.0,
                 when Max     => Real (Stop),
                 when Dense   => Dense_Rank,
                 when Ordinal => Real (J) + 1.0);
         end loop;
         Start := Stop;
      end loop;
   end Rank;
end Ricemath_Descriptive_Stats.Order;
