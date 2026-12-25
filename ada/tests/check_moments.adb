--  Given skewness and kurtosis fixtures, replay every row and the Rust examples.
with Ada.Text_IO;
with Ada.Strings.Fixed;
with Ada.Strings.Unbounded; use Ada.Strings.Unbounded;
with Fixture_Reader; use Fixture_Reader;
with Ricemath_Descriptive_Stats; use Ricemath_Descriptive_Stats;
with Ricemath_Descriptive_Stats.Moments;
procedure Check_Moments with SPARK_Mode => Off is --  Test arithmetic and file input.
   generic
      type Real is digits <>;
   procedure Check (Suffix : String);
   procedure Check (Suffix : String) is
      package M is new Ricemath_Descriptive_Stats.Moments (Real);
      subtype Vector is M.Vector;
      subtype Result is M.Result;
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
         Counts, Errors : array (1 .. 2) of Natural := [others => 0];
      begin
         for Row of Rows.Data.Rows loop
            declare
               function F (I : Positive) return String is (To_String (Row (I)));
               function V (I : Positive) return Long_Float is (Parse (F (I)).Value);
               Which : constant Natural :=
                 (if F (1) = "skewness" then 1 elsif F (1) = "kurtosis" then 2 else 0);
            begin
               if Which /= 0 then
                  declare
                     Name : constant String := F (2);
                     Slash : constant Positive := Ada.Strings.Fixed.Index (Name, "/");
                     X : constant Vector := Sample (Name (Name'First .. Slash - 1));
                     Mode : constant Bias := (if V (3) = 0.0 then Biased else Corrected);
                     R : constant Result :=
                       (if Which = 1 then M.Skewness (X, Mode) else M.Kurtosis (X, Mode));
                  begin
                     Counts (Which) := Counts (Which) + 1;
                     if F (8) /= "-" then
                        Errors (Which) := Errors (Which) + 1;
                        pragma Assert (F (8) = (if R.Fault.Kind = No_Value then "NoValue"
                          else "InvalidInput:" & Image (R.Fault.Name)), F (1) & " " & Name);
                     else
                        pragma Assert (R.Fault.Kind = Ok, F (1) & " " & Name);
                        pragma Assert (Replay_Value (Long_Float (R.Value), V (9), V (11), V (12),
                          Long_Float (Real'Model_Epsilon), Parse (F (13))), F (1) & " " & Name);
                     end if;
                  end;
               end if;
            end;
         end loop;
         pragma Assert (Counts (1) > 0 and Counts (2) > 0);
         Ada.Text_IO.Put_Line ("moments rows" & Suffix & ":" & Counts'Image & Errors'Image);
      end Replay;
      procedure Examples is
         R : Result;
      begin
         R := M.Skewness ([1.0, 2.0, 3.0], Biased);
         pragma Assert (R.Fault.Kind = Ok and R.Value = 0.0);
         R := M.Kurtosis ([1.0, 3.0], Biased);
         pragma Assert (R.Fault.Kind = Ok and R.Value = -2.0);
         R := M.Skewness ([1.0, 2.0], Corrected);
         pragma Assert (R.Fault.Kind = Invalid_Input and then Image (R.Fault.Name) = "data");
         R := M.Kurtosis ([1.0, 2.0, 3.0], Corrected);
         pragma Assert (R.Fault.Kind = Invalid_Input and then Image (R.Fault.Name) = "data");
         R := M.Skewness ([5.0, 5.0], Biased);
         pragma Assert (R.Fault.Kind = No_Value);
      end Examples;
   begin
      Replay; Examples;
   end Check;
   procedure Check64 is new Check (Long_Float);
   procedure Check32 is new Check (Float);
begin
   Check64 (""); Check32 ("_f32");
   Ada.Text_IO.Put_Line ("Ada moments fixtures and examples passed");
end Check_Moments;
