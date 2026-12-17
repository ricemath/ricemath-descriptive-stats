with Ricemath_Descriptive_Stats.Float_Ops;
with Ricemath_Descriptive_Stats.Sums;

package body Ricemath_Descriptive_Stats.Location
  with
    SPARK_Mode => Off  --  Floating arithmetic is not modeled by proof tools.
is
   use Support;
   package Ops is new Ricemath_Descriptive_Stats.Float_Ops (Real);
   package Sums is new Ricemath_Descriptive_Stats.Sums (Real);
   use Sums;
   function Estimate
     (Data : in out Vector; P : Real; Winsor : Boolean) return Result;
   function Estimate
     (Data : in out Vector; P : Real; Winsor : Boolean) return Result
   is
      E                      : Error := Check_Data (Data, 1);
      J, Hi, Lo, Scale, Mean : Real := 0.0;
      Cut, First, Last       : Natural;
      Total, Correction      : Sum;
   begin
      if E.Kind /= Ok then
         return (Fault => E, others => <>);
      elsif not Ops.Is_Finite (P) or else P < 0.0 or else P >= 0.5 then
         return
           (Fault  =>
              Invalid
                ("proportion", "must be finite, at least 0 and below 1/2"),
            others => <>);
      end if;
      Order_Ops.Sort_Values (Data, E);
      Floor_Product (Real (Data'Length), P, J, Hi, Lo);
      Cut := Natural (J);
      First := Data'First + Cut;
      Last := Data'Last - Cut;
      declare
         N    : constant Real :=
           (if Winsor
            then Real (Data'Length)
            else Real (Data'Length) - 2.0 * J);
         function Item (I : Positive) return Real
         is (Data (Positive'Max (First, Positive'Min (Last, I))));
         Low  : constant Positive := (if Winsor then Data'First else First);
         High : constant Positive := (if Winsor then Data'Last else Last);
      begin
         for I in Low .. High loop
            Scale := Real'Max (Scale, abs Item (I));
         end loop;
         if Scale <= 0.0 then
            return Finite_Value (0.0);
         end if;
         for I in Low .. High loop
            Add (Total, Item (I) / Scale);
         end loop;
         Mean := Value (Total) / N;
         for I in Low .. High loop
            Add (Correction, Item (I) / Scale - Mean);
         end loop;
         return Finite_Value ((Mean + Value (Correction) / N) * Scale);
      end;
   end Estimate;
   function Trimmed_Mean
     (Data : in out Vector; Proportion : Real) return Result is
   begin
      return Estimate (Data, Proportion, False);
   end Trimmed_Mean;
   function Winsorized_Mean
     (Data : in out Vector; Proportion : Real) return Result is
   begin
      return Estimate (Data, Proportion, True);
   end Winsorized_Mean;
   function Hodges_Lehmann
     (Data : Vector; Scratch : in out Vector) return Result
   is
      E                : constant Error := Check_Data (Data, 1);
      N                : constant Natural := Data'Length;
      A, B, Need, Slot : Natural;
   begin
      if E.Kind /= Ok then
         return (Fault => E, others => <>);
      end if;
      if N = Natural'Last then
         return
           (Fault => Invalid ("data", "Walsh count overflows"), others => <>);
      end if;
      A := (if N mod 2 = 0 then N / 2 else N);
      B := (if N mod 2 = 0 then N + 1 else (N + 1) / 2);
      if A > Natural'Last / B then
         return
           (Fault => Invalid ("data", "Walsh count overflows"), others => <>);
      end if;
      Need := A * B;
      if Scratch'Length < Need then
         return (Fault => Invalid ("scratch", "is too short"), others => <>);
      end if;
      Slot := 0;
      for I in Data'Range loop
         for K in I .. Data'Last loop
            Scratch (Scratch'First + Slot) := Midpoint (Data (I), Data (K));
            Slot := Slot + 1;
         end loop;
      end loop;
      return
        Order_Ops.Median
          (Scratch (Scratch'First .. Scratch'First + (Need - 1)));
   end Hodges_Lehmann;
   function Hodges_Lehmann_Shift
     (X, Y : Vector; Scratch : in out Vector) return Result
   is
      EX   : constant Error := Check_Data (X, 1);
      EY   : constant Error := Check_Data (Y, 1);
      Need : Natural;
      Slot : Natural := 0;
      Diff : Real;
   begin
      if EX.Kind /= Ok then
         return (Fault => (EX), others => <>);
      elsif EY.Kind /= Ok then
         return (Fault => (EY), others => <>);
      elsif X'Length > Natural'Last / Y'Length then
         return
           (Fault  => Invalid ("x", "difference count overflows"),
            others => <>);
      end if;
      Need := X'Length * Y'Length;
      if Long_Long_Integer (Need) >= 2**Real'Machine_Mantissa then
         return
           (Fault  =>
              Invalid ("x", "difference count is not exact in this type"),
            others => <>);
      elsif Scratch'Length < Need then
         return (Fault => Invalid ("scratch", "is too short"), others => <>);
      end if;
      for A of X loop
         for B of Y loop
            Diff := A - B;
            if not Ops.Is_Finite (Diff) then
               return
                 (Fault  => No_Value_Error ("difference above the type range"),
                  others => <>);
            end if;
            Scratch (Scratch'First + Slot) := Diff;
            Slot := Slot + 1;
         end loop;
      end loop;
      return
        Order_Ops.Median
          (Scratch (Scratch'First .. Scratch'First + (Need - 1)));
   end Hodges_Lehmann_Shift;
end Ricemath_Descriptive_Stats.Location;
