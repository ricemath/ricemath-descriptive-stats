--  Focused reader, replay, and float checks without a test dependency.
with Ada.Containers;
with Ada.Text_IO;
with Ada.Strings.Unbounded;
with Fixture_Reader;
with Check_Autocorr;
with Check_Correlation;
with Check_Ecdf;
with Check_Regression;
with Check_Whole_Task;
with Check_Histogram;
with Check_Fisher;
with Check_Hypothesis;
with Check_Categorical;
with Check_Order;
with Check_Location;
with Check_Quantile;
with Check_Ratio;
with Check_Scale;
with Check_Censored;
with Check_Streaming;
with Check_Wilcoxon;
with Ricemath_Descriptive_Stats.Float_Ops;

procedure Check_Helpers is
   use type Ada.Containers.Count_Type;
   use type Fixture_Reader.Read_Status;
   package Ops is new Ricemath_Descriptive_Stats.Float_Ops (Long_Float);
   package Ops32 is new Ricemath_Descriptive_Stats.Float_Ops (Float);

   procedure Check_Rows (Name : String; Count : Natural) is
      R : constant Fixture_Reader.Read_Result :=
        Fixture_Reader.Read ("tests/fixtures/" & Name);
   begin
      pragma Assert (R.Status = Fixture_Reader.Read_Ok);
      pragma Assert (R.Data.Rows.Length = Ada.Containers.Count_Type (Count));
   end Check_Rows;

   procedure Check_Replay is
      use Fixture_Reader;
      Eps : constant Long_Float := 2.0**(-52);
   begin
      pragma Assert (Within (1.0 + Eps, 1.0, 1.0, 1.0, Eps));
      pragma Assert (not Within (1.0 + 2.0 * Eps, 1.0, 1.0, 1.0, Eps));
      pragma Assert (Within (1.0, 1.0, 0.0, 1.0, Eps));
      pragma Assert (not Within (Ops.NaN, 1.0, 1.0, 1.0, Eps));
      pragma Assert (not Within (Ops.Infinity, Ops.Infinity, 1.0, 1.0, Eps));
      pragma Assert (Split (ASCII.HT & "a" & ASCII.HT).Length = 3);
      pragma Assert (not Parse ("").Valid);
      pragma Assert (not Parse ("-").Present);
      pragma Assert (Ops.Is_NaN (Parse ("nan").Value));
      pragma Assert (Parse ("inf").Value = Ops.Infinity);
      pragma Assert (Parse ("-inf").Value = -Ops.Infinity);
   end Check_Replay;

   procedure Check_Values (Name : String; Eps : Long_Float) is
      use Fixture_Reader;
      use Ada.Strings.Unbounded;
      R      : constant Read_Result := Read ("tests/fixtures/" & Name);
      Checks : Natural := 0;
   begin
      pragma Assert (R.Status = Read_Ok);
      for Row of R.Data.Rows loop
         if To_String (Row (Column (R.Data, "error"))) = "-" then
            declare
               Want  : constant Long_Float :=
                 Parse (To_String (Row (Column (R.Data, "o")))).Value;
               Scale : constant Long_Float :=
                 Parse (To_String (Row (Column (R.Data, "scale")))).Value;
               K     : constant Long_Float :=
                 Parse (To_String (Row (Column (R.Data, "k")))).Value;
               X     : constant Number_Result :=
                 Parse (To_String (Row (Column (R.Data, "x"))));
            begin
               pragma Assert (Replay_Value (Want, Want, Scale, K, Eps, X));
               pragma
                 Assert (not Replay_Value (Ops.NaN, Want, Scale, K, Eps, X));
               Checks := Checks + 1;
            end;
         end if;
      end loop;
      pragma Assert (Checks > 0);
   end Check_Values;

   procedure Check_Bad_Row is
      File : Ada.Text_IO.File_Type;
      Path : constant String := "target/ada/bad_row_focused.tsv";
      use Fixture_Reader;
   begin
      Ada.Text_IO.Create (File, Ada.Text_IO.Out_File, Path);
      Ada.Text_IO.Put_Line (File, "# comment");
      Ada.Text_IO.Put_Line (File, "a" & ASCII.HT & "b");
      Ada.Text_IO.Put_Line (File, "1" & ASCII.HT & "2");
      Ada.Text_IO.Put_Line (File, "3");
      Ada.Text_IO.Close (File);
      declare
         R : constant Read_Result := Read (Path);
      begin
         pragma Assert (R.Status = Read_Failed and then R.Line = 4);
      end;
   end Check_Bad_Row;

   procedure Check_Floats is
      use Ops;
   begin
      pragma Assert (Abs_Of (-2.5) = 2.5);
      pragma Assert (Floor (-0.5) = -1.0);
      pragma Assert (Exp (0.0) = 1.0 and Ln (1.0) = 0.0);
      pragma Assert (Sqrt (9.0) = 3.0);
      pragma Assert (Min (NaN, 3.0) = 3.0 and Max (NaN, 3.0) = 3.0);
      pragma Assert (Is_NaN (Min (1.0, NaN)));
      pragma Assert (Total_Cmp (-0.0, 0.0) = -1);
      pragma Assert (Mul_Add (2.0, 3.0, 1.0) = 7.0);
      pragma Assert (Ops32.Sqrt (4.0) = 2.0);
      pragma Assert (Is_Finite (Exp (709.5)));
      pragma Assert (Ops32.Is_Finite (Ops32.Exp (88.5)));
      pragma Assert (Exp (-Infinity) = 0.0);
      pragma Assert (not Is_Finite (Exp (Infinity)));
   end Check_Floats;
begin
   Check_Rows ("buffers.tsv", 36);
   Check_Rows ("samples.tsv", 1_320);
   Check_Rows ("values.tsv", 3_077);
   Check_Rows ("values_f32.tsv", 3_066);
   Check_Replay;
   Check_Values ("values.tsv", 2.0**(-52));
   Check_Values ("values_f32.tsv", 2.0**(-23));
   Check_Bad_Row;
   Check_Floats;
   Check_Autocorr;
   Check_Correlation;
   Check_Fisher;
   Check_Categorical;
   Check_Order;
   Check_Location;
   Check_Quantile;
   Check_Ratio;
   Check_Scale;
   Check_Censored;
   Check_Streaming;
   Check_Wilcoxon;
   Check_Hypothesis;
   Check_Ecdf;
   Check_Regression;
   Check_Whole_Task;
   Check_Histogram;
   Ada.Text_IO.Put_Line ("Ada reader, replay, and float checks passed");
end Check_Helpers;
