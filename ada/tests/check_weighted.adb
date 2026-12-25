--  Given weighted fixtures in tests/data, replay both precisions and examples.
with Ada.Text_IO;
with Ada.Strings.Unbounded; use Ada.Strings.Unbounded;
with Fixture_Reader; use Fixture_Reader;
with Ricemath_Descriptive_Stats; use Ricemath_Descriptive_Stats;
with Ricemath_Descriptive_Stats.Weighted;
procedure Check_Weighted with SPARK_Mode => Off is --  Test arithmetic and input.
   generic
      type Real is digits <>;
   procedure Check (Suffix : String);
   procedure Check (Suffix : String) is
      package W is new Ricemath_Descriptive_Stats.Weighted (Real);
      subtype Vector is W.Vector;
      subtype Result is W.Result;
      --  Comma list of numbers; a dash is the empty list.
      function List (Field : String) return Vector is
         Buffer : Vector (1 .. Field'Length + 1);
         N      : Natural := 0;
         From   : Positive := Field'First;
      begin
         if Field = "-" then
            return Buffer (1 .. 0);
         end if;
         for I in Field'First .. Field'Last + 1 loop
            if I > Field'Last or else Field (I) = ',' then
               N := N + 1;
               Buffer (N) := Real (Parse (Field (From .. I - 1)).Value);
               From := I + 1;
            end if;
         end loop;
         return Buffer (1 .. N);
      end List;
      procedure Replay is
         Rows : constant Read_Result :=
           Read ("tests/data/weighted_variance" & Suffix & ".tsv");
         Values, Errors : Natural := 0;
      begin
         pragma Assert (Rows.Status = Read_Ok);
         for Row of Rows.Data.Rows loop
            declare
               function F (I : Positive) return String is (To_String (Row (I)));
               D : constant Vector := List (F (2));
               X : constant Vector := List (F (3));
               R : constant Result :=
                 (if F (1) = "weighted_variance_frequency"
                  then W.Weighted_Variance_Frequency (D, X)
                  else W.Weighted_Variance_Reliability (D, X));
            begin
               if F (4) /= "-" then
                  Errors := Errors + 1;
                  pragma Assert (F (4) = (if R.Fault.Kind = No_Value then "NoValue"
                    else "InvalidInput:" & Image (R.Fault.Name)), F (1) & F (2));
               else
                  Values := Values + 1;
                  pragma Assert (R.Fault.Kind = Ok, F (1) & F (2));
                  pragma Assert (Replay_Value (Long_Float (R.Value),
                    Parse (F (5)).Value, Parse (F (6)).Value, Parse (F (7)).Value,
                    Long_Float (Real'Model_Epsilon), Parse (F (8))), F (1) & F (2));
               end if;
            end;
         end loop;
         pragma Assert (Values > 0 and Errors > 0);
         Ada.Text_IO.Put_Line ("weighted rows" & Suffix & ":" & Values'Image & Errors'Image);
      end Replay;
      procedure Examples is
         R : Result;
      begin
         R := W.Weighted_Mean ([1.0, 3.0], [1.0, 3.0]);
         pragma Assert (R.Fault.Kind = Ok and R.Value = 2.5);
         R := W.Weighted_Variance ([1.0, 3.0], [1.0, 1.0]);
         pragma Assert (R.Fault.Kind = Ok and R.Value = 1.0);
         R := W.Weighted_Variance_Frequency ([1.0, 3.0], [1.0, 1.0]);
         pragma Assert (R.Fault.Kind = Ok and R.Value = 2.0);
         R := W.Weighted_Variance_Reliability ([1.0, 3.0], [1.0, 3.0]);
         pragma Assert (R.Fault.Kind = Ok and R.Value = 2.0);
         R := W.Weighted_Mean ([1.0, 3.0], [1.0]);
         pragma Assert (R.Fault.Kind = Invalid_Input and then Image (R.Fault.Name) = "weights");
         R := W.Weighted_Variance ([1.0, 3.0], [0.0, 0.0]);
         pragma Assert (R.Fault.Kind = Invalid_Input and then Image (R.Fault.Name) = "weights");
         R := W.Weighted_Mean ([Real'Last, Real'Last], [Real'Last, Real'Last]);
         pragma Assert (R.Fault.Kind = Invalid_Input or else R.Fault.Kind = No_Value);
      end Examples;
   begin
      Replay; Examples;
   end Check;
   procedure Check64 is new Check (Long_Float);
   procedure Check32 is new Check (Float);
begin
   Check64 (""); Check32 ("_f32");
   Ada.Text_IO.Put_Line ("Ada weighted fixtures and examples passed");
end Check_Weighted;
