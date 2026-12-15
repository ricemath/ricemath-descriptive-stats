with Ada.Containers.Generic_Array_Sort;
with Ricemath_Descriptive_Stats.Float_Ops;

package body Ricemath_Descriptive_Stats.Scale
  with
    SPARK_Mode => Off  --  Floating arithmetic is not modeled by proof tools.
is
   use Support;
   package Ops is new Ricemath_Descriptive_Stats.Float_Ops (Real);
   function Before (A, B : Real) return Boolean
   is (Ops.Total_Cmp (A, B) < 0);
   procedure Sort is new
     Ada.Containers.Generic_Array_Sort (Positive, Real, Vector, Before);
   function Failed (E : Error) return Result
   is (Fault => E, others => <>);
   function Scaled (V : Real; C : Long_Float) return Result
   is (Finite_Value (Real (Long_Float (V) * C)));
   function Short (Scratch : Vector; Need : Natural) return Boolean
   is (Scratch'Length < Need);
   --  Count of unordered pairs of n values, or -1 above Natural'Last.
   function Pair_Count (N : Natural) return Long_Long_Integer;
   function Pair_Count (N : Natural) return Long_Long_Integer is
      P : constant Long_Long_Integer :=
        Long_Long_Integer (N) * (Long_Long_Integer (N) - 1) / 2;
   begin
      return (if P > Long_Long_Integer (Natural'Last) then -1 else P);
   end Pair_Count;
   function Mad (Data : in out Vector; Scratch : in out Vector) return Result
   is
      E : constant Error := Check_Data (Data, 1);
      N : constant Natural := Data'Length;
   begin
      if E.Kind /= Ok then
         return Failed (E);
      elsif Short (Scratch, N) then
         return Failed (Invalid ("scratch", "is too short"));
      end if;
      declare
         Center : constant Result := Order_Ops.Median (Data);
         Dev    : Vector renames
           Scratch (Scratch'First .. Scratch'First + (N - 1));
      begin
         for I in Dev'Range loop
            --  Saturate: more than half the distances are at most Last.
            Dev (I) :=
              Real'Min
                (abs (Data (Data'First + (I - Dev'First)) - Center.Value),
                 Real'Last);
         end loop;
         return Order_Ops.Median (Dev);
      end;
   end Mad;
   function Mad_Normal
     (Data : in out Vector; Scratch : in out Vector) return Result
   is
      Raw : constant Result := Mad (Data, Scratch);
   begin
      if Raw.Fault.Kind /= Ok then
         return Raw;
      end if;
      return Scaled (Raw.Value, Long_Float_Types.Mad_Normal_C64);
   end Mad_Normal;
   function Sn (Data : Vector; Scratch : in out Vector) return Result is
      E : constant Error := Check_Data (Data, 2);
      N : constant Natural := Data'Length;
   begin
      if E.Kind /= Ok then
         return Failed (E);
      elsif Short (Scratch, 2 * N) then
         return Failed (Invalid ("scratch", "is too short"));
      end if;
      declare
         F    : constant Positive := Scratch'First;
         Dist : Vector renames Scratch (F .. F + (N - 1));
         Meds : Vector renames Scratch (F + N .. F + (2 * N - 1));
      begin
         for I in Data'Range loop
            for J in Data'Range loop
               Dist (F + (J - Data'First)) := abs (Data (I) - Data (J));
            end loop;
            Sort (Dist);
            Meds (F + N + (I - Data'First)) := Dist (F + N / 2);
         end loop;
         Sort (Meds);
         return
           Scaled
             (Meds (F + N + (N - 1) / 2), Long_Float_Types.Sn_Normal_C64);
      end;
   end Sn;
   function Qn (Data : Vector; Scratch : in out Vector) return Result is
      E : constant Error := Check_Data (Data, 2);
      N : constant Natural := Data'Length;
      M : constant Long_Long_Integer := Pair_Count (N);
   begin
      if E.Kind /= Ok then
         return Failed (E);
      elsif M < 0 then
         return Failed (Invalid ("data", "pair count overflows"));
      elsif Short (Scratch, Natural (M)) then
         return Failed (Invalid ("scratch", "is too short"));
      end if;
      declare
         F    : constant Positive := Scratch'First;
         Dist : Vector renames Scratch (F .. F + (Natural (M) - 1));
         Slot : Natural := F;
         K    : constant Natural := Natural (Pair_Count (N / 2 + 1));
      begin
         for I in Data'Range loop
            for J in I + 1 .. Data'Last loop
               Dist (Slot) := abs (Data (I) - Data (J));
               Slot := Slot + 1;
            end loop;
         end loop;
         Sort (Dist);
         return Scaled (Dist (F + (K - 1)), Long_Float_Types.Qn_Normal_C64);
      end;
   end Qn;
end Ricemath_Descriptive_Stats.Scale;
