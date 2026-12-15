with AUnit.Assertions;
with AUnit.Reporter.Text;
with AUnit.Run;
with AUnit.Simple_Test_Cases;
with AUnit.Test_Suites;
with Ada.Command_Line;
with Ada.Containers;
with Ada.Text_IO;
with Ada.Strings.Fixed;
with Fixture_Reader;
with Ricemath_Descriptive_Stats; use Ricemath_Descriptive_Stats;

procedure Run_Tests is
   use AUnit.Assertions;

   --  Reads the version line of Cargo.toml (the gate runs in the repository root).
   function Cargo_Version return String is
      File : Ada.Text_IO.File_Type;
   begin
      Ada.Text_IO.Open (File, Ada.Text_IO.In_File, "Cargo.toml");
      loop
         declare
            Line : constant String := Ada.Text_IO.Get_Line (File);
         begin
            if Line'Length > 10 and then Line (1 .. 10) = "version = " then
               Ada.Text_IO.Close (File);
               return
                 Ada.Strings.Fixed.Trim
                   (Line (11 .. Line'Last), Ada.Strings.Both)
                      (2 .. Line'Last - 11 - 0);
            end if;
         end;
      end loop;
   end Cargo_Version;

   type Version_Case is new AUnit.Simple_Test_Cases.Test_Case with null record;
   overriding
   function Name (T : Version_Case) return AUnit.Message_String
   is (AUnit.Format ("Version equals Cargo.toml"));
   overriding
   procedure Run_Test (T : in out Version_Case);
   overriding
   procedure Run_Test (T : in out Version_Case) is
      pragma Unreferenced (T);
   begin
      Assert (Version = Cargo_Version, "Version differs from Cargo.toml");
   end Run_Test;

   type Error_Case is new AUnit.Simple_Test_Cases.Test_Case with null record;
   overriding
   function Name (T : Error_Case) return AUnit.Message_String
   is (AUnit.Format ("Error texts equal the Rust Display texts"));
   overriding
   procedure Run_Test (T : in out Error_Case);
   overriding
   procedure Run_Test (T : in out Error_Case) is
      pragma Unreferenced (T);
   begin
      Assert
        (Display (Invalid ("data", "must not be empty"))
         = "invalid input data: must not be empty",
         "InvalidInput text");
      Assert
        (Display (No_Value_Error ("variance is zero"))
         = "no value: variance is zero",
         "NoValue text");
      Assert
        (Display (Batch_Error'(Kind => Zero_Row_Length))
         = "row_len must be at least 1",
         "ZeroRowLength text");
      Assert
        (Display (Batch_Error'(Kind => Length_Mismatch, Name => To_Text ("x")))
         = "x must hold row_len values for each output lane",
         "LengthMismatch text");
   end Run_Test;

   type Result_Case is new AUnit.Simple_Test_Cases.Test_Case with null record;
   overriding
   function Name (T : Result_Case) return AUnit.Message_String
   is (AUnit.Format ("Test_Result holds its values for Float and Long_Float"));
   overriding
   procedure Run_Test (T : in out Result_Case);
   overriding
   procedure Run_Test (T : in out Result_Case) is
      pragma Unreferenced (T);
      F : constant Float_Types.Test_Result :=
        (Statistic => 2.0, P_Value => 0.5);
      L : constant Long_Float_Types.Test_Result :=
        (Statistic => 2.0, P_Value => 0.5);
   begin
      Assert (F.Statistic = 2.0 and F.P_Value = 0.5, "Float result");
      Assert (L.Statistic = 2.0 and L.P_Value = 0.5, "Long_Float result");
      Assert (Number (Type_9) = 9, "quantile type number");
   end Run_Test;

   type Constant_Case is new AUnit.Simple_Test_Cases.Test_Case
   with null record;
   overriding
   function Name (T : Constant_Case) return AUnit.Message_String
   is (AUnit.Format ("Constants equal Rust for Float and Long_Float"));
   overriding
   procedure Run_Test (T : in out Constant_Case);
   overriding
   procedure Run_Test (T : in out Constant_Case) is
      pragma Unreferenced (T);
      File  : Ada.Text_IO.File_Type;
      Count : Natural := 0;
   begin
      Ada.Text_IO.Open (File, Ada.Text_IO.In_File, "src/generated/consts.rs");
      while not Ada.Text_IO.End_Of_File (File) loop
         declare
            Line      : constant String := Ada.Text_IO.Get_Line (File);
            Equal_Pos : constant Natural :=
              Ada.Strings.Fixed.Index (Line, " = ");
         begin
            if Equal_Pos > 0
              and then Line'Length >= 10
              and then Line (1 .. 10) = "pub const "
            then
               declare
                  Value : constant Long_Float :=
                    Long_Float'Value (Line (Equal_Pos + 3 .. Line'Last - 1));
                  F     : constant array (1 .. 3) of Float :=
                    [Float_Types.Mad_Normal,
                     Float_Types.Sn_Normal,
                     Float_Types.Qn_Normal];
                  L     : constant array (1 .. 3) of Long_Float :=
                    [Long_Float_Types.Mad_Normal,
                     Long_Float_Types.Sn_Normal,
                     Long_Float_Types.Qn_Normal];
               begin
                  Count := Count + 1;
                  Assert (F (Count) = Float (Value), "Float constant");
                  Assert (L (Count) = Value, "Long_Float constant");
               end;
            end if;
         end;
      end loop;
      Ada.Text_IO.Close (File);
      Assert (Count = 3, "all generated constants checked");
   end Run_Test;

   type Reader_Case is new AUnit.Simple_Test_Cases.Test_Case with null record;
   overriding
   function Name (T : Reader_Case) return AUnit.Message_String
   is (AUnit.Format ("Reader gives the row counts of the Go reader"));
   overriding
   procedure Run_Test (T : in out Reader_Case);
   overriding
   procedure Run_Test (T : in out Reader_Case) is
      pragma Unreferenced (T);
      use type Ada.Containers.Count_Type;

      procedure Check (Name : String; Rows : Ada.Containers.Count_Type) is
         R : constant Fixture_Reader.Read_Result :=
           Fixture_Reader.Read ("tests/fixtures/" & Name);
         use type Fixture_Reader.Read_Status;
      begin
         Assert (R.Status = Fixture_Reader.Read_Ok, Name & ": read failed");
         Assert (R.Data.Rows.Length = Rows, Name & ": row count");
      end Check;
   begin
      Check ("buffers.tsv", 36);
      Check ("samples.tsv", 1_320);
      Check ("values.tsv", 3_077);
      Check ("values_f32.tsv", 3_066);
   end Run_Test;

   type Bad_Row_Case is new AUnit.Simple_Test_Cases.Test_Case
   with null record;
   overriding
   function Name (T : Bad_Row_Case) return AUnit.Message_String
   is (AUnit.Format ("A bad row gives an error that names the line"));
   overriding
   procedure Run_Test (T : in out Bad_Row_Case);
   overriding
   procedure Run_Test (T : in out Bad_Row_Case) is
      pragma Unreferenced (T);
      use type Fixture_Reader.Read_Status;
      Path : constant String := "target/ada/bad_row.tsv";
      File : Ada.Text_IO.File_Type;
   begin
      Ada.Text_IO.Create (File, Ada.Text_IO.Out_File, Path);
      Ada.Text_IO.Put_Line (File, "# comment");
      Ada.Text_IO.Put_Line (File, "a" & ASCII.HT & "b");
      Ada.Text_IO.Put_Line (File, "1" & ASCII.HT & "2");
      Ada.Text_IO.Put_Line (File, "3");
      Ada.Text_IO.Close (File);
      declare
         R : constant Fixture_Reader.Read_Result := Fixture_Reader.Read (Path);
      begin
         Assert (R.Status = Fixture_Reader.Read_Failed, "bad row accepted");
         Assert (R.Line = 4, "error names line 4");
      end;
      Assert (Fixture_Reader.Parse ("-").Present = False, "dash is absent");
      Assert (Fixture_Reader.Parse ("-inf").Value < 0.0, "-inf");
      Assert
        (Fixture_Reader.Parse ("nan").Value /= Fixture_Reader.Parse ("nan").Value,
         "nan");
      Assert (not Fixture_Reader.Parse ("x").Valid, "bad number");
   end Run_Test;

   type Float_Case is new AUnit.Simple_Test_Cases.Test_Case with null record;
   overriding
   function Name (T : Float_Case) return AUnit.Message_String
   is (AUnit.Format ("Float helpers agree with the Go helpers"));
   overriding
   procedure Run_Test (T : in out Float_Case) is
      package Ops is new Ricemath_Descriptive_Stats.Float_Ops (Long_Float);
      package Ops32 is new Ricemath_Descriptive_Stats.Float_Ops (Float);
      use Ops;
   begin
      Assert (Abs_Of (-2.5) = 2.5, "abs");
      Assert (Min (Ops.NaN, 3.0) = 3.0, "min with NaN");
      Assert (Max (1.0, 2.0) = 2.0, "max");
      Assert (Floor (-1.5) = -2.0, "floor");
      Assert (Mul_Add (2.0, 3.0, 1.0) = 7.0, "mul_add");
      Assert (Sqrt (9.0) = 3.0 and then Is_NaN (Sqrt (-1.0)), "sqrt");
      Assert (abs (Exp (1.0) - 2.718_281_828_459_045) < 1.0e-15, "exp");
      Assert (abs (Ln (10.0) - 2.302_585_092_994_046) < 1.0e-15, "ln");
      Assert (Ln (0.0) < 0.0 and then not Is_Finite (Ln (0.0)), "ln 0");
      Assert (Total_Cmp (-0.0, 0.0) = -1, "total order zeros");
      Assert (Total_Cmp (1.0, Ops.NaN) = -1, "total order NaN");
      Assert (Ops32.Floor (2.5) = 2.0 and then Ops32.Sqrt (4.0) = 2.0, "Float");
   end Run_Test;

   function Suite return AUnit.Test_Suites.Access_Test_Suite is
      S : constant AUnit.Test_Suites.Access_Test_Suite :=
        new AUnit.Test_Suites.Test_Suite;
   begin
      S.Add_Test (AUnit.Simple_Test_Cases.Test_Case_Access'(new Version_Case));
      S.Add_Test (AUnit.Simple_Test_Cases.Test_Case_Access'(new Error_Case));
      S.Add_Test (AUnit.Simple_Test_Cases.Test_Case_Access'(new Result_Case));
      S.Add_Test
        (AUnit.Simple_Test_Cases.Test_Case_Access'(new Constant_Case));
      S.Add_Test
        (AUnit.Simple_Test_Cases.Test_Case_Access'(new Reader_Case));
      S.Add_Test
        (AUnit.Simple_Test_Cases.Test_Case_Access'(new Bad_Row_Case));
      S.Add_Test
        (AUnit.Simple_Test_Cases.Test_Case_Access'(new Float_Case));
      return S;
   end Suite;

   function Runner is new AUnit.Run.Test_Runner_With_Status (Suite);
   Reporter : AUnit.Reporter.Text.Text_Reporter;
   use type AUnit.Status;
begin
   if Runner (Reporter) = AUnit.Success then
      Ada.Command_Line.Set_Exit_Status (Ada.Command_Line.Success);
   else
      Ada.Command_Line.Set_Exit_Status (Ada.Command_Line.Failure);
   end if;
end Run_Tests;
