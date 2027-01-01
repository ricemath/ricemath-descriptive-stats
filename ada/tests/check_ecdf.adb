--  Given ECDF fixtures and direct series sums, check the limit laws, the exact
--  Kolmogorov tail, the one-sample tests and rejected input.
with Ada.Numerics.Long_Elementary_Functions;
with Ada.Strings.Fixed;
with Ada.Strings.Unbounded;      use Ada.Strings.Unbounded;
with Ada.Text_IO;
with Fixture_Reader;             use Fixture_Reader;
with Ricemath_Descriptive_Stats; use Ricemath_Descriptive_Stats;
with Ricemath_Descriptive_Stats.Ecdf;

procedure Check_Ecdf with SPARK_Mode => Off is
   --  Test arithmetic, file input.
   package E64 is new Ricemath_Descriptive_Stats.Ecdf (Long_Float);
   use type E64.Vector;
   package E32 is new Ricemath_Descriptive_Stats.Ecdf (Float);
   package Elem renames Ada.Numerics.Long_Elementary_Functions;
   Pi : constant Long_Float := Ada.Numerics.Pi;

   function Frac (S : String) return Long_Float is
      Slash : constant Natural := Ada.Strings.Fixed.Index (S, "/");
   begin
      return
        Parse (S (S'First .. Slash - 1)).Value
        / Parse (S (Slash + 1 .. S'Last)).Value;
   end Frac;

   procedure Replay is
      Rows  : constant Read_Result := Read ("tests/fixtures/ecdf_tests.tsv");
      Count : Natural := 0;
   begin
      for Row of Rows.Data.Rows loop
         if To_String (Row (1)) = "ks_volume" then
            declare
               N    : constant Natural :=
                 Natural (Parse (To_String (Row (2))).Value);
               D    : constant Long_Float := Frac (To_String (Row (3)));
               Want : constant Long_Float := Parse (To_String (Row (4))).Value;
               Work : E64.Vector (1 .. E64.Ks_One_Sample_Work_Len (N));
               R    : constant E64.Support.Result :=
                 E64.Kolmogorov_Exact_Sf (N, D, Work);
            begin
               pragma Assert (R.Fault.Kind = Ok);
               pragma Assert (abs (1.0 - R.Value - Want) < 1.0e-12);
               Count := Count + 1;
            end;
         elsif To_String (Row (1)) = "ad_sf" then
            declare
               Copies : constant Natural :=
                 Natural (Parse (To_String (Row (2))).Value);
               X      : constant Long_Float :=
                 Parse (To_String (Row (3))).Value;
               Want   : constant Long_Float :=
                 Parse (To_String (Row (4))).Value;
               R      : constant E64.Support.Result :=
                 E64.Anderson_Darling_Sf (X, Copies);
               At_C   : constant E64.Support.Result :=
                 E64.Anderson_Darling_Sf_At (X, Copies, 0.25);
            begin
               pragma Assert (R.Fault.Kind = Ok and then At_C.Fault.Kind = Ok);
               pragma Assert (abs (R.Value - Want) <= 1.0E-8);
               pragma Assert (abs (At_C.Value - Want) <= 1.0E-8);
               Count := Count + 1;
            end;
         end if;
      end loop;
      pragma Assert (Count >= 20);
      Ada.Text_IO.Put_Line ("ecdf ks_volume rows:" & Count'Image);
   end Replay;

   procedure Forms is
      X, X2, Alt, Small, Ka, Ks : Long_Float;
   begin
      for I in 0 .. 16 loop
         X := 0.7 + 0.05 * Long_Float (I);
         X2 := X * X;
         Alt := 0.0;
         Small := 0.0;
         Ka := 0.0;
         Ks := 0.0;
         for J in 1 .. 59 loop
            declare
               Jf : constant Long_Float := Long_Float (J);
               O  : constant Long_Float := 2.0 * Jf - 1.0;
            begin
               Alt :=
                 Alt
                 + (if J mod 2 = 1 then 2.0 else -2.0)
                   * Elem.Exp (-2.0 * Jf * Jf * X2);
               Small := Small + Elem.Exp (-O * O * Pi * Pi / (8.0 * X2));
               Ka :=
                 Ka
                 + 2.0
                   * (4.0 * Jf * Jf * X2 - 1.0)
                   * Elem.Exp (-2.0 * Jf * Jf * X2);
               Ks := Ks + Jf * Jf * Elem.Exp (-Pi * Pi * Jf * Jf / (2.0 * X2));
            end;
         end loop;
         Small := 1.0 - Elem.Sqrt (2.0 * Pi) / X * Small;
         Ks := 1.0 - Elem.Sqrt (2.0 * Pi) * Pi * Pi / (X2 * X) * Ks;
         pragma Assert (abs (E64.Kolmogorov_Sf (X).Value - Alt) < 1.0e-12);
         pragma Assert (abs (E64.Kolmogorov_Sf (X).Value - Small) < 1.0e-12);
         pragma Assert (abs (E64.Kuiper_Sf (X).Value - Ka) < 1.0e-12);
         pragma Assert (abs (E64.Kuiper_Sf (X).Value - Ks) < 1.0e-12);
      end loop;
      pragma Assert (E64.Kolmogorov_Sf (0.0).Value = 1.0);
      pragma Assert (E64.Kolmogorov_Sf (1.0e-3).Value = 1.0);
      pragma Assert (E64.Kuiper_Sf (0.0).Value = 1.0);
      pragma Assert (E64.Kuiper_Sf (1.0e-3).Value = 1.0);
      pragma Assert (abs (E32.Kolmogorov_Sf (1.0).Value - 0.2700) < 1.0e-3);
   end Forms;

   procedure Tests is
      Work : E64.Vector (1 .. 3);
      U1   : E64.Vector := [0.75];
      R    : E64.Outcome;
      V    : E64.Vector := [0.5, 0.1, 0.9, 0.3];
      Big  : E64.Vector (1 .. 75);
      Zero : E64.Vector (1 .. 0);
      P    : E64.Support.Result;
   begin
      P := E64.Kolmogorov_Exact_Sf (1, 0.75, Work);
      pragma Assert (P.Fault.Kind = Ok and abs (P.Value - 0.5) < 1.0e-15);
      R := E64.Ks_One_Sample (U1, Exact, Work);
      pragma
        Assert (R.Fault.Kind = Ok and abs (R.Value.P_Value - 0.5) < 1.0e-15);
      pragma Assert (R.Value.Statistic = 0.75);
      R := E64.Ks_One_Sample (V, Asymptotic, Work);
      pragma Assert (R.Fault.Kind = Ok and V (1) = 0.1 and V (4) = 0.9);
      pragma Assert (R.Value.P_Value > 0.0 and R.Value.P_Value <= 1.0);
      V := [0.5, 0.1, 0.9, 0.3];
      R := E64.Kuiper_One_Sample (V);
      pragma Assert (R.Fault.Kind = Ok and R.Value.P_Value > 0.0);
      --  Rejected input, each with the name of the argument.
      pragma Assert (E64.Kolmogorov_Sf (-1.0).Fault.Kind = Invalid_Input);
      pragma Assert (Image (E64.Kuiper_Sf (-1.0).Fault.Name) = "x");
      P := E64.Kolmogorov_Exact_Sf (0, 0.5, Work);
      pragma Assert (Image (P.Fault.Name) = "n");
      P := E64.Kolmogorov_Exact_Sf (1, -0.5, Work);
      pragma Assert (Image (P.Fault.Name) = "d");
      P := E64.Kolmogorov_Exact_Sf (75, 0.2, Work);
      pragma Assert (Image (P.Fault.Name) = "scratch");
      pragma Assert (E64.Kolmogorov_Exact_Sf (3, 1.0, Work).Value = 0.0);
      R := E64.Ks_One_Sample (Zero, Asymptotic, Work);
      pragma Assert (Image (R.Fault.Name) = "cdf_values");
      V := [0.5, 1.5, 0.9, 0.3];
      R := E64.Kuiper_One_Sample (V);
      pragma Assert (Image (R.Fault.Name) = "cdf_values");
      for I in Big'Range loop
         Big (I) := Long_Float (I) / 76.0;
      end loop;
      declare
         Scratch : E64.Vector (1 .. E64.Ks_One_Sample_Work_Len (75));
      begin
         R := E64.Ks_One_Sample (Big, Exact, Scratch);
         pragma Assert (R.Fault.Kind = Ok and R.Value.P_Value > 0.5);
      end;
   end Tests;
   procedure Two_Sample is
      A    : constant E64.Vector := [1.0, 2.0, 3.0];
      B    : constant E64.Vector := [4.0, 5.0, 6.0];
      Work : E64.Vector (1 .. 10);
      R    : E64.Outcome;
      Zero : E64.Vector (1 .. 0);
   begin
      R := E64.Ks_Two_Sample (A, B, Exact, Work);
      pragma Assert (R.Fault.Kind = Ok and R.Value.Statistic = 1.0);
      pragma Assert (abs (R.Value.P_Value - 0.1) < 1.0e-15);
      R := E64.Ks_Two_Sample (A, B, Asymptotic, Work);
      pragma
        Assert
          (R.Fault.Kind = Ok
             and R.Value.P_Value > 0.0
             and R.Value.P_Value < 0.5);
      R := E64.Kuiper_Two_Sample (A, B, Work);
      pragma Assert (R.Fault.Kind = Ok and R.Value.Statistic = 1.0);
      R := E64.Ks_Two_Sample (A, [3.0, 5.0], Exact, Work);
      pragma
        Assert
          (R.Fault.Kind = Invalid_Input and Image (R.Fault.Name) = "method");
      R := E64.Ks_Two_Sample (A, B, Exact, Work (1 .. 8));
      pragma Assert (Image (R.Fault.Name) = "scratch");
      R := E64.Ks_Two_Sample (Zero, B, Asymptotic, Work);
      pragma Assert (Image (R.Fault.Name) = "x");
      R := E64.Kuiper_Two_Sample (A, Zero, Work);
      pragma Assert (Image (R.Fault.Name) = "y");
   end Two_Sample;
   procedure Anderson_Properties is
      U                       : E64.Vector := [0.8, 0.1, 0.4];
      R                       : E64.Outcome;
      K                       : E64.Ad_K_Result;
      Work                    : E64.Vector (1 .. 8);
      Data                    : E64.Vector (1 .. 4);
      Sum, Sq, Mean, Variance : Long_Float := 0.0;
      Seen                    : Natural := 0;
   begin
      R := E64.Anderson_Darling_One_Sample (U);
      pragma Assert (R.Fault.Kind = Ok and then U = [0.1, 0.4, 0.8]);
      pragma
        Assert
          (abs (R.Value.Statistic
                - (-3.0
                   - (Elem.Log (U (1))
                      + Elem.Log (1.0 - U (3))
                      + 3.0 * (Elem.Log (U (2)) + Elem.Log (1.0 - U (2)))
                      + 5.0 * (Elem.Log (U (3)) + Elem.Log (1.0 - U (1))))
                     / 3.0))
             < 1.0E-12);
      pragma
        Assert
          (R.Value.P_Value
             = E64.Anderson_Darling_Sf (R.Value.Statistic, 1).Value);
      for A in 1 .. 3 loop
         for B in A + 1 .. 4 loop
            Data (1) := Long_Float (A);
            Data (2) := Long_Float (B);
            Seen := 2;
            for I in 1 .. 4 loop
               if I /= A and I /= B then
                  Seen := Seen + 1;
                  Data (Seen) := Long_Float (I);
               end if;
            end loop;
            K := E64.Anderson_Darling_K_Sample (Data, [2, 2], Work);
            pragma Assert (K.Fault.Kind = Ok and then K.P_Value in 0.0 .. 1.0);
            Sum := Sum + K.Statistic;
            Sq := Sq + K.Statistic * K.Statistic;
            Mean := K.Mean;
            Variance := K.Variance;
         end loop;
      end loop;
      pragma Assert (abs (Sum / 6.0 - Mean) < 1.0E-12);
      pragma Assert (abs (Sq / 6.0 - (Sum / 6.0)**2 - Variance) < 1.0E-12);
      U := [0.0, 0.4, 0.8];
      R := E64.Anderson_Darling_One_Sample (U);
      pragma Assert (R.Fault.Kind = Invalid_Input and then U (1) = 0.0);
      pragma Assert (E64.Anderson_Darling_Sf (0.0, 1).Value = 1.0);
      pragma Assert (E64.Anderson_Darling_Sf (701.0, 1).Value = 0.0);
      pragma
        Assert (E64.Anderson_Darling_Sf (1.0, 0).Fault.Kind = Invalid_Input);
      pragma
        Assert
          (E64.Anderson_Darling_Sf_At (1.0, 1, 0.0).Fault.Kind
             = Invalid_Input);
      K := E64.Anderson_Darling_K_Sample ([1.0, 1.0, 1.0, 1.0], [2, 2], Work);
      pragma Assert (K.Fault.Kind = No_Value);
      K := E64.Anderson_Darling_K_Sample (Data, [2, 2], Work (1 .. 7));
      pragma Assert (K.Fault.Kind = Invalid_Input);
   end Anderson_Properties;

begin
   Replay;
   Anderson_Properties;
   Forms;
   Tests;
   Two_Sample;
   Ada.Text_IO.Put_Line ("ecdf checks passed");
end Check_Ecdf;
