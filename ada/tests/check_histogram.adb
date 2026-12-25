--  Given bin-width and bandwidth rows in tests/data/histogram.tsv, replay both precisions.
with Ada.Text_IO;
with Ada.Strings.Unbounded; use Ada.Strings.Unbounded;
with Fixture_Reader; use Fixture_Reader;
with Ricemath_Descriptive_Stats; use Ricemath_Descriptive_Stats;
with Ricemath_Descriptive_Stats.Float_Ops;
with Ricemath_Descriptive_Stats.Histogram;
procedure Check_Histogram with SPARK_Mode => Off is --  Test arithmetic and input.
   generic
      type Real is digits <>;
   procedure Check (Suffix : String; Rel : Long_Float);
   procedure Check (Suffix : String; Rel : Long_Float) is
      package Ops is new Ricemath_Descriptive_Stats.Float_Ops (Real);
      package H is new Ricemath_Descriptive_Stats.Histogram (Real);
      subtype Vector is H.Vector;
      subtype Result is H.Result;
      function List (Field : String) return Vector is
         Buffer : Vector (1 .. Field'Length + 1);
         N      : Natural := 0;
         From   : Positive := Field'First;
      begin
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
         Rows  : constant Read_Result := Read ("tests/data/histogram.tsv");
         Count : Natural := 0;
      begin
         pragma Assert (Rows.Status = Read_Ok);
         for Row of Rows.Data.Rows loop
            declare
               function F (I : Positive) return String is (To_String (Row (I)));
               Name : constant String := F (1);
               D    : Vector := List (F (2));
               R    : Result;
               Known : Boolean := True;
            begin
               if Name = "bin_width_sturges" then
                  R := H.Bin_Width_Sturges (D);
               elsif Name = "bin_width_scott" then
                  R := H.Bin_Width_Scott (D);
               elsif Name = "bin_width_freedman_diaconis" then
                  R := H.Bin_Width_Freedman_Diaconis (D);
               elsif Name = "bandwidth_scott" then
                  R := H.Bandwidth_Scott (D);
               elsif Name = "bandwidth_silverman" then
                  R := H.Bandwidth_Silverman (D);
               else
                  Known := False;
               end if;
               if Known then
                  Count := Count + 1;
                  pragma Assert (R.Fault.Kind = Ok, Name);
                  declare
                     Want : constant Long_Float := Parse (F (4)).Value;
                  begin
                     pragma Assert
                       (abs (Long_Float (R.Value) - Want)
                        <= Rel * Long_Float'Max (abs Want, 1.0), Name & F (4));
                  end;
               end if;
            end;
         end loop;
         pragma Assert (Count > 0);
         Ada.Text_IO.Put_Line ("histogram rows" & Suffix & ":" & Count'Image);
      end Replay;
      procedure Invalid_Inputs is
         One : Vector := [1.0];
         Same : constant Vector := [2.0, 2.0, 2.0];
         Bad : constant Vector := [1.0, Ops.Infinity];
         R : Result;
      begin
         R := H.Bandwidth_Scott (One);
         pragma Assert (R.Fault.Kind = Invalid_Input and then Image (R.Fault.Name) = "data");
         R := H.Bandwidth_Silverman (Same);
         pragma Assert (R.Fault.Kind = No_Value);
         R := H.Bin_Width_Sturges (Same);
         pragma Assert (R.Fault.Kind = No_Value);
         R := H.Bin_Width_Scott (Bad);
         pragma Assert (R.Fault.Kind = Invalid_Input);
         R := H.Bin_Width_Freedman_Diaconis (One);
         pragma Assert (R.Fault.Kind = Invalid_Input);
         R := H.Bin_Width_Sturges ([0.0, 1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0]);
         pragma Assert (R.Fault.Kind = Ok and R.Value = 1.75);
      end Invalid_Inputs;
   begin
      Replay; Invalid_Inputs;
   end Check;
   procedure Check64 is new Check (Long_Float);
   procedure Check32 is new Check (Float);
begin
   Check64 ("", 1.0E-12); Check32 ("_f32", 2.0E-6);
   Ada.Text_IO.Put_Line ("Ada histogram rules passed");
end Check_Histogram;
