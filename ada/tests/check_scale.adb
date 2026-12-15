--  Given scale fixtures, replay every row and the Rust doc examples in both types.
with Ada.Text_IO;
with Ada.Strings.Fixed;
with Ada.Strings.Unbounded; use Ada.Strings.Unbounded;
with Fixture_Reader; use Fixture_Reader;
with Ricemath_Descriptive_Stats; use Ricemath_Descriptive_Stats;
with Ricemath_Descriptive_Stats.Scale;
procedure Check_Scale with SPARK_Mode => Off is --  Test arithmetic and file input.
   generic
      type Real is digits <>;
   procedure Check (Suffix : String);
   procedure Check (Suffix : String) is
      package S is new Ricemath_Descriptive_Stats.Scale (Real);
      subtype Vector is S.Vector;
      subtype Result is S.Result;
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
      procedure Replay is
         Rows : constant Read_Result := Read ("tests/fixtures/values" & Suffix & ".tsv");
         Counts, Errors : array (1 .. 4) of Natural := [others => 0];
      begin
         for Row of Rows.Data.Rows loop
            declare
               function F (I : Positive) return String is (To_String (Row (I)));
               function V (I : Positive) return Long_Float is (Parse (F (I)).Value);
               Which : constant Natural :=
                 (if F (1) = "mad" then 1 elsif F (1) = "mad_normal" then 2
                  elsif F (1) = "sn" then 3 elsif F (1) = "qn" then 4 else 0);
            begin
               if Which /= 0 then
                  declare
                     Name : constant String := F (2);
                     Slash : constant Positive := Ada.Strings.Fixed.Index (Name, "/");
                     X : Vector := Sample (Name (Name'First .. Slash - 1));
                     Pairs : constant Natural := X'Length * X'Length / 2;
                     Work : Vector (11 .. 10 + Natural'Max (Pairs, 2 * X'Length));
                     R : Result;
                  begin
                     Counts (Which) := Counts (Which) + 1;
                     case Which is
                        when 1 => R := S.Mad (X, Work);
                        when 2 => R := S.Mad_Normal (X, Work);
                        when 3 => R := S.Sn (X, Work);
                        when others => R := S.Qn (X, Work);
                     end case;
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
         pragma Assert (Counts (1) > 0 and Counts (2) > 0 and Counts (3) > 0 and Counts (4) > 0);
         Ada.Text_IO.Put_Line ("scale rows" & Suffix & ":" & Counts'Image
           & Errors'Image);
      end Replay;
      procedure Examples is
         D : Vector := [1.0, 5.0, 3.0];
         Work : Vector (1 .. 6) := [others => 0.0];
         Short : Vector (1 .. 2);
         R : Result;
      begin
         R := S.Mad (D, Work); pragma Assert (R.Fault.Kind = Ok and R.Value = 2.0);
         pragma Assert (D = [1.0, 3.0, 5.0]);
         D := [1.0, 5.0, 3.0];
         R := S.Mad_Normal (D, Work);
         pragma Assert (abs (R.Value - 2.0 * Real (Long_Float'(1.482_602_218_505_601_8)))
                        <= 4.0 * Real'Model_Epsilon);
         R := S.Sn ([3.0, 3.0], Work); pragma Assert (R.Fault.Kind = Ok and R.Value = 0.0);
         R := S.Qn ([3.0, 3.0], Work); pragma Assert (R.Fault.Kind = Ok and R.Value = 0.0);
         R := S.Sn (D, Work); pragma Assert (R.Fault.Kind = Ok and R.Value > 0.0);
         R := S.Mad (D, Short);
         pragma Assert (R.Fault.Kind = Invalid_Input and then Image (R.Fault.Name) = "scratch");
         R := S.Sn (D, Work (1 .. 5));
         pragma Assert (R.Fault.Kind = Invalid_Input and then Image (R.Fault.Name) = "scratch");
         R := S.Qn (D, Short);
         pragma Assert (R.Fault.Kind = Invalid_Input and then Image (R.Fault.Name) = "scratch");
         R := S.Sn ([1.0], Work);
         pragma Assert (R.Fault.Kind = Invalid_Input and then Image (R.Fault.Name) = "data");
         D := [Real'Last, -Real'Last, 0.0];
         R := S.Mad (D, Work);
         pragma Assert (R.Fault.Kind = Ok);
      end Examples;
   begin
      Replay; Examples;
   end Check;
   procedure Check64 is new Check (Long_Float);
   procedure Check32 is new Check (Float);
begin
   Check64 (""); Check32 ("_f32");
   Ada.Text_IO.Put_Line ("Ada scale fixtures and examples passed");
end Check_Scale;
