--  Given tests/data/weighted_quantile rows, replay both precisions.
with Ada.Text_IO;
with Ada.Strings.Unbounded; use Ada.Strings.Unbounded;
with Fixture_Reader; use Fixture_Reader;
with Ricemath_Descriptive_Stats; use Ricemath_Descriptive_Stats;
with Ricemath_Descriptive_Stats.Quantile;
procedure Check_Weighted_Quantile with SPARK_Mode => Off is --  Test arithmetic and input.
   generic
      type Real is digits <>;
   procedure Check (Suffix : String);
   procedure Check (Suffix : String) is
      package Q is new Ricemath_Descriptive_Stats.Quantile (Real);
      subtype Vector is Q.Vector;
      subtype Result is Q.Result;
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
           Read ("tests/data/weighted_quantile" & Suffix & ".tsv");
         Values, Errors : Natural := 0;
      begin
         pragma Assert (Rows.Status = Read_Ok);
         for Row of Rows.Data.Rows loop
            declare
               function F (I : Positive) return String is (To_String (Row (I)));
               D : Vector := List (F (2));
               X : Vector := List (F (3));
               P : constant Real := Real (Parse (F (4)).Value);
               R : Result;
            begin
               if F (1) = "weighted_quantile" then
                  R := Q.Weighted_Quantile (D, X, P);
               elsif F (1) = "weighted_quantile_sorted" then
                  R := Q.Weighted_Quantile_Sorted (D, X, P);
               else
                  R := Q.Weighted_Median (D, X);
               end if;
               if F (5) /= "-" then
                  Errors := Errors + 1;
                  pragma Assert (F (5) = (if R.Fault.Kind = No_Value then "NoValue"
                    else "InvalidInput:" & Image (R.Fault.Name)), F (1) & F (2));
               else
                  Values := Values + 1;
                  pragma Assert (R.Fault.Kind = Ok, F (1) & F (2));
                  pragma Assert (Replay_Value (Long_Float (R.Value),
                    Parse (F (6)).Value, Parse (F (7)).Value, Parse (F (8)).Value,
                    Long_Float (Real'Model_Epsilon), Parse (F (9))), F (1) & F (2));
               end if;
            end;
         end loop;
         pragma Assert (Values > 0 and Errors > 0);
         Ada.Text_IO.Put_Line ("weighted quantile rows" & Suffix & ":" & Values'Image & Errors'Image);
      end Replay;
      procedure Examples is
         D : Vector := [3.0, 1.0, 2.0];
         W : Vector := [1.0, 1.0, 2.0];
         R : Result;
      begin
         R := Q.Weighted_Quantile (D, W, 0.5);
         pragma Assert (R.Fault.Kind = Ok and R.Value = 2.0);
         pragma Assert (D (1) = 1.0 and D (2) = 2.0 and D (3) = 3.0);
         pragma Assert (W (1) = 1.0 and W (2) = 2.0 and W (3) = 1.0);
         R := Q.Weighted_Quantile_Sorted ([1.0, 2.0, 3.0], [1.0, 0.0, 1.0], 0.5);
         pragma Assert (R.Fault.Kind = Ok and R.Value = 1.0);
         R := Q.Weighted_Quantile_Sorted ([1.0, 2.0, 3.0], [1.0, 1.0, 0.0], 1.0);
         pragma Assert (R.Fault.Kind = Ok and R.Value = 2.0);
         D := [3.0, 1.0, 2.0];
         W := [1.0, 1.0, 2.0];
         R := Q.Weighted_Median (D, W);
         pragma Assert (R.Fault.Kind = Ok and R.Value = 2.0);
         R := Q.Weighted_Quantile (D, W, 1.5);
         pragma Assert (R.Fault.Kind = Invalid_Input and then Image (R.Fault.Name) = "p");
         R := Q.Weighted_Quantile_Sorted ([2.0, 1.0], [1.0, 1.0], 0.5);
         pragma Assert (R.Fault.Kind = Invalid_Input and then Image (R.Fault.Name) = "data");
      end Examples;
   begin
      Replay; Examples;
   end Check;
   procedure Check64 is new Check (Long_Float);
   procedure Check32 is new Check (Float);
begin
   Check64 (""); Check32 ("_f32");
   Ada.Text_IO.Put_Line ("Ada weighted quantile fixtures and examples passed");
end Check_Weighted_Quantile;
