--  Given quantile fixtures, replay all rows and the Rust doc examples in both types.
with Ada.Text_IO;
with Ada.Strings.Fixed;
with Ada.Strings.Unbounded; use Ada.Strings.Unbounded;
with Fixture_Reader; use Fixture_Reader;
with Ricemath_Descriptive_Stats; use Ricemath_Descriptive_Stats;
with Ricemath_Descriptive_Stats.Quantile;
with Ricemath_Descriptive_Stats.Location;
procedure Check_Quantile with SPARK_Mode => Off is --  Test arithmetic and file input.
   generic
      type Real is digits <>;
   procedure Check (Suffix : String);
   procedure Check (Suffix : String) is
      package Q is new Ricemath_Descriptive_Stats.Quantile (Real);
      package L is new Ricemath_Descriptive_Stats.Location (Real);
      subtype Vector is Q.Vector;
      subtype Result is Q.Result;
      use type Vector;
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
      function Kind_Of (V : Long_Float) return Quantile_Type is
        (Quantile_Type'Val (Integer (V) - 1));
      procedure Replay is
         Rows : constant Read_Result := Read ("tests/fixtures/values" & Suffix & ".tsv");
         Counts, Errors : array (1 .. 3) of Natural := [others => 0];
      begin
         for Row of Rows.Data.Rows loop
            declare
               function S (I : Positive) return String is (To_String (Row (I)));
               function V (I : Positive) return Long_Float is (Parse (S (I)).Value);
               F : constant String := S (1);
               Which : constant Natural := (if F = "quantile" then 1 elsif F = "quantile_sorted" then 2
                                            elsif F = "iqr" then 3 else 0);
            begin
               if Which /= 0 then
                  declare
                     Name : constant String := S (2);
                     Slash : constant Positive := Ada.Strings.Fixed.Index (Name, "/");
                     X : Vector := Sample (Name (Name'First .. Slash - 1));
                     R : Result;
                  begin
                     Counts (Which) := Counts (Which) + 1;
                     if Which = 1 then R := Q.Quantile (X, Real (V (3)), Kind_Of (V (4)));
                     elsif Which = 2 then R := Q.Quantile_Sorted (X, Real (V (3)), Kind_Of (V (4)));
                     else R := Q.Iqr (X, Kind_Of (V (3)));
                     end if;
                     if S (8) /= "-" then
                        Errors (Which) := Errors (Which) + 1;
                        pragma Assert (S (8) = (if R.Fault.Kind = No_Value then "NoValue"
                                      else "InvalidInput:" & Image (R.Fault.Name)), F & " " & S (2));
                     else
                        pragma Assert (R.Fault.Kind = Ok, F & " " & S (2));
                        pragma Assert (Replay_Value (Long_Float (R.Value), V (9), V (11), V (12),
                          Long_Float (Real'Model_Epsilon), Parse (S (13))), F & " " & S (2));
                     end if;
                  end;
               end if;
            end;
         end loop;
         pragma Assert (Suffix /= "" or else Counts = [1060, 593, 84]);
         pragma Assert (Counts (1) > 0 and Counts (2) > 0 and Counts (3) > 0);
      end Replay;
      procedure Examples is
         D : Vector := [4.0, 1.0, 3.0, 2.0];
         Bad : Vector := [4.0, 1.0];
         Five : Vector := [5.0, 1.0, 4.0, 2.0, 3.0];
         R : Result;
         Work : L.Vector (1 .. 3);
         LR : L.Result;
         Four : constant L.Vector := [4.0, 5.0, 6.0];
      begin
         R := Q.Quantile (D, 0.5, Type_7);
         pragma Assert (R.Fault.Kind = Ok and R.Value = 2.5 and D = [1.0, 2.0, 3.0, 4.0]);
         R := Q.Quantile_Sorted ([10.0, 20.0, 30.0], 0.5, Type_1);
         pragma Assert (R.Value = 20.0);
         R := Q.Quantile (Bad, 1.5, Type_7);
         pragma Assert (R.Fault.Kind = Invalid_Input and then Image (R.Fault.Name) = "p");
         pragma Assert (Bad = [4.0, 1.0]);
         R := Q.Quantile_Sorted (Bad, 0.5, Type_7);
         pragma Assert (R.Fault.Kind = Invalid_Input and then Image (R.Fault.Name) = "data");
         R := Q.Iqr (Five, Type_7); pragma Assert (R.Value = 2.0);
         LR := L.Hodges_Lehmann_Shift (Four, [1.0], Work);
         pragma Assert (LR.Fault.Kind = Ok and LR.Value = 4.0);
         LR := L.Hodges_Lehmann_Shift (Four, [1.0, 2.0], Work);
         pragma Assert (LR.Fault.Kind = Invalid_Input and then Image (LR.Fault.Name) = "scratch");
         LR := L.Hodges_Lehmann_Shift ([Real'Last], [-Real'Last], Work);
         pragma Assert (LR.Fault.Kind = No_Value);
      end Examples;
   begin
      Replay; Examples;
   end Check;
   procedure Check64 is new Check (Long_Float);
   procedure Check32 is new Check (Float);
begin
   Check64 (""); Check32 ("_f32");
   Ada.Text_IO.Put_Line ("Ada quantile fixtures and examples passed");
end Check_Quantile;
