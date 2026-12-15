--  Focused reader, replay, and float checks without a test dependency.
with Ada.Containers;
with Ada.Text_IO;
with Fixture_Reader;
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
      Eps : constant Long_Float := 2.0 ** (-52);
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
   Check_Floats;
   Ada.Text_IO.Put_Line ("Ada reader, replay, and float checks passed");
end Check_Helpers;
