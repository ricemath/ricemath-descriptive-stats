--  Given Fisher fixtures, replay both precisions and check table symmetries.
with Ada.Text_IO;
with Ada.Strings.Fixed;
with Ada.Strings.Unbounded; use Ada.Strings.Unbounded;
with Interfaces;
with Fixture_Reader; use Fixture_Reader;
with Ricemath_Descriptive_Stats; use Ricemath_Descriptive_Stats;
with Ricemath_Descriptive_Stats.Fisher;
with Ricemath_Descriptive_Stats.Float_Ops;
with Ricemath_Descriptive_Stats.Sums;

procedure Check_Fisher with SPARK_Mode => Off is  --  Test arithmetic and input.
   generic
      type Real is digits <>;
   procedure Check (Suffix : String);
   procedure Check (Suffix : String) is
      package F is new Ricemath_Descriptive_Stats.Fisher (Real);
      package Ops is new Ricemath_Descriptive_Stats.Float_Ops (Real);
      package Sums is new Ricemath_Descriptive_Stats.Sums (Real);
      use F;
      use type Interfaces.Unsigned_64;
      procedure Near (X, Y : Real) is
      begin
         pragma Assert (abs (X - Y) <= 64.0 * Real'Model_Epsilon * Real'Max (abs X, abs Y));
      end Near;
      procedure Replay is
         Rows : constant Read_Result := Read ("tests/fixtures/values" & Suffix & ".tsv");
         Values, Errors : Natural := 0;
         procedure Row_Check (Row : Field_Vectors.Vector) is
            function S (I : Positive) return String is (To_String (Row (I)));
            function V (I : Positive) return Long_Float is (Parse (S (I)).Value);
            T : constant F.Table := [Interfaces.Unsigned_64 (V (3)), Interfaces.Unsigned_64 (V (4)),
                                   Interfaces.Unsigned_64 (V (5)), Interfaces.Unsigned_64 (V (6))];
            R : constant Result := Fisher_Exact (T, Alternative'Val (Integer (V (7))));
         begin
            if S (8) /= "-" then
               Errors := Errors + 1;
               pragma Assert (R.Fault.Kind = Invalid_Input and then
                 S (8) = "InvalidInput:" & Image (R.Fault.Name));
            else
               Values := Values + 1;
               pragma Assert (R.Fault.Kind = Ok);
               pragma Assert (Replay_Value (Long_Float
                 ((if Ada.Strings.Fixed.Index (S (2), "/statistic") > 0 then R.Statistic else R.P_Value)),
                 V (9), V (11), V (12), Long_Float (Real'Model_Epsilon), Parse (S (13))));
            end if;
         end Row_Check;
      begin
         pragma Assert (Rows.Status = Read_Ok);
         for Row of Rows.Data.Rows loop
            if To_String (Row (1)) = "fisher_exact" then Row_Check (Row); end if;
         end loop;
         pragma Assert (Values = (if Real'Machine_Mantissa = 24 then 67 else 73));
         pragma Assert (Errors = (if Real'Machine_Mantissa = 24 then 6 else 3));
      end Replay;
      procedure Properties is
         L, G, Previous, T : Result;
      begin
         for Alt in Alternative loop
            declare
               A : constant Result := Fisher_Exact ([8, 2, 1, 5], Alt);
               B : constant Result := Fisher_Exact ([8, 1, 2, 5], Alt);
               Opposite : constant Alternative := (case Alt is
                 when Less => Greater, when Greater => Less, when Two_Sided => Two_Sided);
               C : constant Result := Fisher_Exact ([1, 5, 8, 2], Opposite);
               Empty : constant Result := Fisher_Exact ([0, 0, 0, 0], Alt);
               Equal : constant Result := Fisher_Exact ([3, 3, 3, 3], Two_Sided);
            begin
               pragma Assert (A.Fault.Kind = Ok and B.Fault.Kind = Ok and C.Fault.Kind = Ok);
               Near (A.Statistic, B.Statistic); Near (A.P_Value, B.P_Value);
               Near (A.Statistic, 1.0 / C.Statistic); Near (A.P_Value, C.P_Value);
               pragma Assert (Ops.Is_NaN (Empty.Statistic));
               Near (Empty.P_Value, 1.0); Near (Equal.P_Value, 1.0);
            end;
         end loop;
         L := Fisher_Exact ([8, 2, 1, 5], Less); G := Fisher_Exact ([8, 2, 1, 5], Greater);
         Previous := Fisher_Exact ([7, 3, 2, 4], Less); T := Fisher_Exact ([8, 2, 1, 5], Two_Sided);
         Near (L.P_Value + G.P_Value - (L.P_Value - Previous.P_Value), 1.0);
         pragma Assert (T.P_Value >= Real'Min (L.P_Value, G.P_Value));
         pragma Assert (Fisher_Exact ([3, 0, 0, 3], Two_Sided).Statistic = Ops.Infinity);
      end Properties;
      --  Given cancellation, compensation retains the small term in either order.
      procedure Sum_Properties is
         S, Reverse_Sum : Sums.Sum;
         Large : constant Real := 2.0**Real'Machine_Mantissa;
      begin
         Sums.Add (S, Large); Sums.Add (S, 1.0); Sums.Add (S, -Large);
         Sums.Add (Reverse_Sum, -Large); Sums.Add (Reverse_Sum, 1.0); Sums.Add (Reverse_Sum, Large);
         pragma Assert (Sums.Value (S) = 1.0 and Sums.Value (Reverse_Sum) = 1.0);
      end Sum_Properties;
      procedure Limits is
         type Table_Array is array (Positive range <>) of F.Table;
         Limit : constant Interfaces.Unsigned_64 := 2**Real'Machine_Mantissa;
         R : Result;
      begin
         for T of Table_Array'([Limit / 2, Limit / 2, 0, 1], [Limit, 0, 0, 0],
                               [Interfaces.Unsigned_64'Last, 1, 0, 0]) loop
            R := Fisher_Exact (T, Less);
            pragma Assert (R.Fault.Kind = Invalid_Input and then Image (R.Fault.Name) = "table");
            pragma Assert (Image (R.Fault.Reason) = (if T (1) = Interfaces.Unsigned_64'Last
              then "the total overflows u64" else "the total must be below 2^MANTISSA_DIGITS"));
         end loop;
         R := Fisher_Exact ([Limit - 1, 0, 0, 0], Less);
         pragma Assert (R.Fault.Kind = Ok and then R.P_Value = 1.0);
      end Limits;
   begin
      Replay; Properties; Limits; Sum_Properties;
   end Check;
   procedure Check64 is new Check (Long_Float);
   procedure Check32 is new Check (Float);
begin
   Check64 (""); Check32 ("_f32");
   Ada.Text_IO.Put_Line ("Ada Fisher exact checks passed");
end Check_Fisher;
