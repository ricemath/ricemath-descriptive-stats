--  Given autocorr.tsv (read in place from tests/data), replay every row in both types, then one invalid input.
with Ada.Text_IO;
with Ada.Strings.Fixed;
with Ada.Strings.Unbounded; use Ada.Strings.Unbounded;
with Fixture_Reader; use Fixture_Reader;
with Ricemath_Descriptive_Stats; use Ricemath_Descriptive_Stats;
with Ricemath_Descriptive_Stats.Autocorr;
procedure Check_Autocorr with SPARK_Mode => Off is --  Test arithmetic and file input.
   generic
      type Real is digits <>;
   procedure Check (Rel : Long_Float);
   procedure Check (Rel : Long_Float) is
      package A is new Ricemath_Descriptive_Stats.Autocorr (Real);
      subtype Vector is A.Vector;
      --  Numbers of a comma list.
      function List (Text : String) return Vector is
         Buffer : Vector (1 .. 64);
         N : Natural := 0;
         From : Positive := Text'First;
      begin
         for I in Text'First .. Text'Last + 1 loop
            if I > Text'Last or else Text (I) = ',' then
               N := N + 1;
               Buffer (N) := Real (Parse (Text (From .. I - 1)).Value);
               From := I + 1;
            end if;
         end loop;
         return Buffer (1 .. N);
      end List;
      File : Ada.Text_IO.File_Type;
      Rows : Natural := 0;
      Fault : Error;
   begin
      Ada.Text_IO.Open (File, Ada.Text_IO.In_File, "tests/data/autocorr.tsv");
      while not Ada.Text_IO.End_Of_File (File) loop
         declare
            Line : constant String := Ada.Text_IO.Get_Line (File);
         begin
            if Line'Length > 0 and then Line (Line'First) /= '#' then
               declare
                  F : constant Field_Vectors.Vector := Split (Line);
                  Name : constant String := To_String (F (1));
                  Aux : constant String := To_String (F (3));
                  Lag : constant Natural := Natural'Value
                    (Aux (Ada.Strings.Fixed.Index (Aux, "=") + 1 .. Aux'Last));
                  X : constant Vector := List (To_String (F (2)));
                  Want : constant Vector := List (To_String (F (4)));
                  Got : Vector (1 .. Lag + 1) := [others => 0.0];
                  Q : A.Result;
                  Scale : Long_Float := 1.0;
               begin
                  Rows := Rows + 1;
                  for W of Want loop
                     Scale := Long_Float'Max (Scale, abs Long_Float (W));
                  end loop;
                  if Name = "ljung_box" then
                     Q := A.Ljung_Box (X, Lag);
                     pragma Assert (Q.Fault.Kind = Ok, Name);
                     Got (1) := Q.Value;
                  else
                     if Name = "autocovariance_biased" then
                        A.Autocovariance_Biased (X, Lag, Got, Fault);
                     elsif Name = "autocovariance_unbiased" then
                        A.Autocovariance_Unbiased (X, Lag, Got, Fault);
                     elsif Name = "autocorrelation_biased" then
                        A.Autocorrelation_Biased (X, Lag, Got, Fault);
                     else
                        A.Autocorrelation_Unbiased (X, Lag, Got, Fault);
                     end if;
                     pragma Assert (Fault.Kind = Ok, Name);
                  end if;
                  for I in Want'Range loop
                     pragma Assert
                       (abs (Long_Float (Got (I)) - Long_Float (Want (I)))
                        <= Rel * Scale, Name & Lag'Image & I'Image);
                  end loop;
               end;
            end if;
         end;
      end loop;
      Ada.Text_IO.Close (File);
      pragma Assert (Rows = 40);
      declare
         D : constant Vector := [1.0, 2.0, 3.0, 4.0];
         Out_Data : Vector (1 .. 5) := [others => 0.0];
         Q : A.Result;
      begin
         A.Autocovariance_Biased (D, 4, Out_Data, Fault);
         pragma Assert (Fault.Kind = Invalid_Input
                        and then Image (Fault.Name) = "max_lag");
         A.Autocovariance_Biased (D, 3, Out_Data (1 .. 3), Fault);
         pragma Assert (Fault.Kind = Invalid_Input
                        and then Image (Fault.Name) = "out");
         Q := A.Ljung_Box ([2.0, 2.0, 2.0], 1);
         pragma Assert (Q.Fault.Kind = No_Value);
      end;
   end Check;
   procedure Check64 is new Check (Long_Float);
   procedure Check32 is new Check (Float);
begin
   Check64 (1.0e-12); Check32 (2.0e-6);
   Ada.Text_IO.Put_Line ("Ada autocorrelation fixtures and examples passed");
end Check_Autocorr;
