--  Given Wilcoxon fixtures, replay every row and small exact cases in both types.
with Ada.Text_IO;
with Ada.Strings.Fixed;
with Ada.Strings.Unbounded; use Ada.Strings.Unbounded;
with Fixture_Reader; use Fixture_Reader;
with Ricemath_Descriptive_Stats; use Ricemath_Descriptive_Stats;
with Ricemath_Descriptive_Stats.Wilcoxon;
procedure Check_Wilcoxon with SPARK_Mode => Off is --  Test arithmetic and file input.
   generic
      type Real is digits <>;
   procedure Check (Suffix : String);
   procedure Check (Suffix : String) is
      package W is new Ricemath_Descriptive_Stats.Wilcoxon (Real);
      subtype Vector is W.Vector;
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
      function Code (V : Long_Float) return Natural is (Natural (V));
      procedure Replay is
         Rows : constant Read_Result := Read ("tests/fixtures/values" & Suffix & ".tsv");
         Count, Errors : Natural := 0;
      begin
         for Row of Rows.Data.Rows loop
            declare
               function F (I : Positive) return String is (To_String (Row (I)));
               function V (I : Positive) return Long_Float is (Parse (F (I)).Value);
            begin
               if F (1) = "wilcoxon" then
                  declare
                     Name : constant String := F (2);
                     Slash : constant Positive := Ada.Strings.Fixed.Index (Name, "/");
                     X : constant Vector := Sample (Name (Name'First .. Slash - 1));
                     Work : Vector (11 .. 10 + Natural'Max (X'Length, X'Length * (X'Length + 1) / 4 + 1));
                     R : constant W.Outcome :=
                       W.Wilcoxon (X, Zero_Method'Val (Code (V (3))),
                                   Alternative'Val (Code (V (4))),
                                   Method'Val (Code (V (5))), Code (V (6)) = 1, Work);
                     Field : constant String := Name (Slash + 1 .. Name'Last);
                  begin
                     Count := Count + 1;
                     if F (8) /= "-" then
                        Errors := Errors + 1;
                        pragma Assert (F (8) = (if R.Fault.Kind = No_Value then "NoValue"
                          else "InvalidInput:" & Image (R.Fault.Name)), Name);
                     else
                        pragma Assert (R.Fault.Kind = Ok, Name);
                        pragma Assert (Replay_Value
                          (Long_Float (if Field = "statistic" then R.Value.Statistic else R.Value.P_Value),
                           V (9), V (11), V (12), Long_Float (Real'Model_Epsilon), Parse (F (13))),
                          Name & " " & F (3) & F (4) & F (5) & F (6));
                     end if;
                  end;
               end if;
            end;
         end loop;
         pragma Assert (Count > 0);
         Ada.Text_IO.Put_Line ("wilcoxon rows" & Suffix & ":" & Count'Image & Errors'Image);
      end Replay;
      --  Given mann_whitney fixtures, every row matches the oracle or gives the error.
      procedure Mw_Replay is
         Rows : constant Read_Result := Read ("tests/fixtures/values" & Suffix & ".tsv");
         Count, Errors : Natural := 0;
      begin
         for Row of Rows.Data.Rows loop
            declare
               function F (I : Positive) return String is (To_String (Row (I)));
               function V (I : Positive) return Long_Float is (Parse (F (I)).Value);
            begin
               if F (1) = "mann_whitney" then
                  declare
                     Name : constant String := F (2);
                     Plus : constant Positive := Ada.Strings.Fixed.Index (Name, "+");
                     Slash : constant Positive := Ada.Strings.Fixed.Index (Name, "/");
                     X : constant Vector := Sample (Name (Name'First .. Plus - 1));
                     Y : constant Vector := Sample (Name (Plus + 1 .. Slash - 1));
                     Work : Vector (11 .. 10 + X'Length + Y'Length + X'Length * Y'Length / 2 + 1);
                     R : constant W.Outcome :=
                       W.Mann_Whitney (X, Y, Alternative'Val (Code (V (3))),
                                       Method'Val (Code (V (4))), Code (V (5)) = 1, Work);
                     Field : constant String := Name (Slash + 1 .. Name'Last);
                  begin
                     Count := Count + 1;
                     if F (8) /= "-" then
                        Errors := Errors + 1;
                        pragma Assert (F (8) = (if R.Fault.Kind = No_Value then "NoValue"
                          else "InvalidInput:" & Image (R.Fault.Name)), Name);
                     else
                        pragma Assert (R.Fault.Kind = Ok, Name);
                        pragma Assert (Replay_Value
                          (Long_Float (if Field = "statistic" then R.Value.Statistic else R.Value.P_Value),
                           V (9), V (11), V (12), Long_Float (Real'Model_Epsilon), Parse (F (13))),
                          Name & " " & F (3) & F (4) & F (5));
                     end if;
                  end;
               end if;
            end;
         end loop;
         pragma Assert (Count = (if Real'Machine_Mantissa = 24 then 116 else 122));
         pragma Assert (Errors = (if Real'Machine_Mantissa = 24 then 32 else 26));
         Ada.Text_IO.Put_Line ("mann_whitney rows" & Suffix & ":" & Count'Image & Errors'Image);
      end Mw_Replay;
      procedure Mw_Errors is
         A : constant Vector := [1.0, 2.0, 3.0];
         B : constant Vector := [4.0, 5.0];
         Work : Vector (1 .. 20);
         R : W.Outcome;
      begin
         R := W.Mann_Whitney (A, B, Two_Sided, Exact, False, Work);
         pragma Assert (R.Fault.Kind = Ok and then R.Value.Statistic = 0.0 and then R.Value.P_Value = 0.2);
         R := W.Mann_Whitney (A (1 .. 0), B, Less, Exact, False, Work);
         pragma Assert (R.Fault.Kind = Invalid_Input and then Image (R.Fault.Name) = "x");
         R := W.Mann_Whitney (A, B, Less, Exact, False, Work (1 .. 4));
         pragma Assert (R.Fault.Kind = Invalid_Input and then Image (R.Fault.Name) = "scratch");
         R := W.Mann_Whitney ([1.0, 2.0], [2.0, 3.0], Less, Exact, False, Work);
         pragma Assert (R.Fault.Kind = Invalid_Input and then Image (R.Fault.Name) = "method");
      end Mw_Errors;
      procedure Examples is
         D : constant Vector := [1.0, 2.0, 3.0, 4.0, 5.0];
         Work : Vector (1 .. 12);
         R : W.Outcome;
      begin
         R := W.Wilcoxon (D, Wilcox, Greater, Exact, False, Work);
         pragma Assert (R.Fault.Kind = Ok and R.Value.Statistic = 15.0 and R.Value.P_Value = 1.0 / 32.0);
         R := W.Wilcoxon (D, Wilcox, Less, Exact, False, Work);
         pragma Assert (R.Value.P_Value = 1.0);
         R := W.Wilcoxon (D, Wilcox, Two_Sided, Exact, True, Work);
         pragma Assert (R.Value.P_Value = 1.0 / 16.0);
         R := W.Wilcoxon (D, Wilcox, Two_Sided, Asymptotic, False, Work);
         pragma Assert (R.Fault.Kind = Ok and R.Value.P_Value > 0.03 and R.Value.P_Value < 0.06);
         R := W.Wilcoxon (D, Wilcox, Two_Sided, Exact, False, Work (1 .. 5));
         pragma Assert (R.Fault.Kind = Invalid_Input and then Image (R.Fault.Name) = "scratch");
         R := W.Wilcoxon ([0.0, 0.0], Wilcox, Less, Asymptotic, False, Work);
         pragma Assert (R.Fault.Kind = No_Value);
         R := W.Wilcoxon ([0.0, 1.0], Zsplit, Less, Exact, False, Work);
         pragma Assert (R.Fault.Kind = Invalid_Input and then Image (R.Fault.Name) = "method");
         R := W.Wilcoxon ([1.0, -1.0], Wilcox, Less, Exact, False, Work);
         pragma Assert (R.Fault.Kind = Invalid_Input and then Image (R.Fault.Name) = "method");
         pragma Assert (W.Normal_Sf (0.0) = 0.5);
         pragma Assert (abs (W.Normal_Sf (1.0) + W.Normal_Sf (-1.0) - 1.0) <= 4.0 * Real'Model_Epsilon);
         pragma Assert (W.Normal_Sf (3.0) < W.Normal_Sf (2.0));
      end Examples;
   begin
      Replay; Mw_Replay; Mw_Errors; Examples;
   end Check;
   procedure Check64 is new Check (Long_Float);
   procedure Check32 is new Check (Float);
begin
   Check64 (""); Check32 ("_f32");
   Ada.Text_IO.Put_Line ("Ada wilcoxon fixtures and examples passed");
end Check_Wilcoxon;
