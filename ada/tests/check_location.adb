--  Given location fixtures, replay their bounds and Rust properties in both types.
with Ada.Text_IO;
with Ada.Strings.Fixed;
with Ada.Strings.Unbounded; use Ada.Strings.Unbounded;
with Fixture_Reader; use Fixture_Reader;
with Ricemath_Descriptive_Stats; use Ricemath_Descriptive_Stats;
with Ricemath_Descriptive_Stats.Location;
with Ricemath_Descriptive_Stats.Float_Ops;
procedure Check_Location with SPARK_Mode => Off is --  Test arithmetic and file input.
   generic
      type Real is digits <>;
   procedure Check (Suffix : String);
   procedure Check (Suffix : String) is
      package L is new Ricemath_Descriptive_Stats.Location (Real);
      package Ops is new Ricemath_Descriptive_Stats.Float_Ops (Real);
      use L;
      use type L.Vector;
      Samples : constant Read_Result := Read ("tests/fixtures/samples.tsv");
      function Sample (Name : String) return Vector is
         Buffer : Vector (1 .. Natural (Samples.Data.Rows.Length));
         N : Natural := 0;
      begin
         for Row of Samples.Data.Rows loop
            if To_String (Row (1)) = Name then
               N := N + 1; Buffer (N) := Real (Parse (To_String (Row (3))).Value);
            end if;
         end loop;
         return Buffer (1 .. N);
      end Sample;
      procedure Replay is
         Rows : constant Read_Result := Read ("tests/fixtures/values" & Suffix & ".tsv");
         Counts, Errors : array (1 .. 3) of Natural := [others => 0];
      begin
         for Row of Rows.Data.Rows loop
            declare
               function S (I : Positive) return String is (To_String (Row (I)));
               function V (I : Positive) return Long_Float is (Parse (S (I)).Value);
               F : constant String := S (1);
               Which : constant Natural := (if F = "trimmed_mean" then 1 elsif F = "winsorized_mean" then 2
                                            elsif F = "hodges_lehmann" then 3 else 0);
            begin
               if Which /= 0 then
                  declare
                     Name : constant String := S (2);
                     Slash : constant Positive := Ada.Strings.Fixed.Index (Name, "/");
                     X : Vector := Sample (Name (Name'First .. Slash - 1));
                     Work : Vector (11 .. 10 + X'Length * (X'Length + 1) / 2);
                     R : Result;
                  begin
                     Counts (Which) := Counts (Which) + 1;
                     if Which = 1 then R := Trimmed_Mean (X, Real (V (3)));
                     elsif Which = 2 then R := Winsorized_Mean (X, Real (V (3)));
                     else R := Hodges_Lehmann (X, Work);
                     end if;
                     if S (8) /= "-" then
                        Errors (Which) := Errors (Which) + 1;
                        pragma Assert (R.Fault.Kind = Invalid_Input and then
                          S (8) = "InvalidInput:" & Image (R.Fault.Name), F & " " & S (2));
                     else
                        pragma Assert (R.Fault.Kind = Ok);
                        pragma Assert (Replay_Value (Long_Float (R.Value), V (9), V (11), V (12),
                          Long_Float (Real'Model_Epsilon), Parse (S (13))), F & " " & S (2));
                     end if;
                  end;
               end if;
            end;
         end loop;
         pragma Assert (Counts = [68, 68, 16]);
         pragma Assert (Errors = (if Suffix = "" then [5, 5, 3] else [12, 12, 5]));
      end Replay;
      procedure Properties is
         X : constant Vector := [2.0, 9.0, 4.0, 1.0, 7.0];
         D : Vector := X;
         Work : Vector (21 .. 37) := [others => 99.0];
         R : Result;
         E : Error;
         J, Hi, Lo : Real;
      begin
         Support.Floor_Product (10.0, 0.3, J, Hi, Lo);
         pragma Assert (J = (if Real'Machine_Mantissa = 53 then 2.0 else 3.0));
         Support.Floor_Product (4.0, 0.25, J, Hi, Lo);
         pragma Assert (J = 1.0 and Hi = 0.0 and Lo = 0.0);
         R := Trimmed_Mean (D, 0.0); pragma Assert (abs (R.Value - 4.6) <= 16.0 * Real'Model_Epsilon);
         D := X; R := Winsorized_Mean (D, 0.0);
         pragma Assert (abs (R.Value - 4.6) <= 16.0 * Real'Model_Epsilon);
         D := X; R := Trimmed_Mean (D, 0.5);
         pragma Assert (R.Fault.Kind = Invalid_Input and then Image (R.Fault.Name) = "proportion");
         pragma Assert (D = X);
         R := Hodges_Lehmann (X, Work (21 .. 34));
         pragma Assert (R.Fault.Kind = Invalid_Input and then Image (R.Fault.Name) = "scratch");
         R := Hodges_Lehmann (X, Work);
         pragma Assert (R.Fault.Kind = Ok and Work (36) = 99.0 and Work (37) = 99.0);
         for Which in 1 .. 3 loop
            declare
               function Estimate (Data : Vector) return Real is
                  A : Vector := Data;
               begin
                  if Which = 1 then return Trimmed_Mean (A, 0.2).Value;
                  elsif Which = 2 then return Winsorized_Mean (A, 0.2).Value;
                  else return Hodges_Lehmann (A, Work).Value; end if;
               end Estimate;
               Base : constant Real := Estimate (X);
               Moved : constant Vector := [for V of X => 50.0 + 3.0 * V];
               Reverse_Data : constant Vector := [for I in X'Range => X (X'Last - I + 1)];
            begin
               pragma Assert (abs (Estimate (Moved) - (50.0 + 3.0 * Base)) <= 256.0 * Real'Model_Epsilon);
               pragma Assert (abs (Estimate (Reverse_Data) - Base) <= 32.0 * Real'Model_Epsilon);
            end;
         end loop;
         --  Given dyadic inputs, exact integer arithmetic independently proves each fraction.
         for N in 0 .. 63 loop
            for Numerator in 0 .. 128 loop
               Support.Floor_Product (Real (N), Real (Numerator) / 128.0, J, Hi, Lo);
               pragma Assert (J = Real ((N * Numerator) / 128));
               pragma Assert (Hi = Real ((N * Numerator) mod 128) / 128.0 and Lo = 0.0);
            end loop;
         end loop;
         --  Given an extreme count, the split still keeps an exact half fraction.
         Support.Floor_Product (2.0**Real'Machine_Mantissa - 1.0, 0.5, J, Hi, Lo);
         pragma Assert (J = 2.0**(Real'Machine_Mantissa - 1) - 1.0 and Hi = 0.5 and Lo = 0.0);
         Support.Floor_Product (2.0**Real'Machine_Mantissa - 1.0,
                                0.5 + Real'Model_Epsilon, J, Hi, Lo);
         pragma Assert (J = 2.0**(Real'Machine_Mantissa - 1) + 1.0);
         pragma Assert (Hi = 0.0 and Lo = 0.5 - Real'Model_Epsilon);
         D := [others => 0.0];
         R := Trimmed_Mean (D, 0.2); pragma Assert (R.Value = 0.0);
         Support.Floor_Product (7.0, 0.5, J, Hi, Lo);
         pragma Assert (J = 3.0 and Hi = 0.5 and Lo = 0.0);
         Order_Ops.Sort_Values (D, E); pragma Assert (E.Kind = Ok);
      end Properties;
      procedure Edges is
         Symmetric : Vector := [1.0, 2.0, 3.0, 4.0, 5.0];
         Original : Vector := [1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0];
         Moved : Vector := Original;
         Cut_Data : Vector := [0.0, 1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 20.0, 100.0];
         Work : Vector (1 .. 55);
         R : Result;
         Edge_Work : Vector (Positive'Last - 5 .. Positive'Last);
         Empty : Vector (1 .. 0);
         Bad : Vector := [1 => Ops.NaN];
      begin
         R := Trimmed_Mean (Symmetric, 0.2); pragma Assert (R.Value = 3.0);
         R := Winsorized_Mean (Symmetric, 0.2); pragma Assert (R.Value = 3.0);
         R := Hodges_Lehmann (Symmetric, Work); pragma Assert (R.Value = 3.0);
         Moved (10) := 1.0e6;
         pragma Assert (Trimmed_Mean (Original, 0.2).Value = Trimmed_Mean (Moved, 0.2).Value);
         pragma Assert (abs (Hodges_Lehmann (Moved, Work).Value -
                            Hodges_Lehmann (Original, Work).Value) <= 0.5);
         if Real'Machine_Mantissa = 53 then
            R := Trimmed_Mean (Cut_Data, 0.3); pragma Assert (R.Value = 4.5);
            R := Winsorized_Mean (Cut_Data, 0.3); pragma Assert (R.Value = 4.5);
         end if;
         R := Trimmed_Mean (Bad, 0.5);
         pragma Assert (R.Fault.Kind = Invalid_Input and then Image (R.Fault.Name) = "data");
         R := Winsorized_Mean (Empty, 0.5);
         pragma Assert (R.Fault.Kind = Invalid_Input and then Image (R.Fault.Name) = "data");
         R := Hodges_Lehmann (Vector'[3.0, 1.0, 2.0], Edge_Work);
         pragma Assert (R.Fault.Kind = Ok and R.Value = 2.0);
         R := Hodges_Lehmann (Bad, Empty);
         pragma Assert (R.Fault.Kind = Invalid_Input and then Image (R.Fault.Name) = "data");
      end Edges;
   begin
      Replay; Properties; Edges;
   end Check;
   procedure Check64 is new Check (Long_Float);
   procedure Check32 is new Check (Float);
begin
   Check64 (""); Check32 ("_f32");
   Ada.Text_IO.Put_Line ("Ada location fixtures and properties passed");
end Check_Location;
