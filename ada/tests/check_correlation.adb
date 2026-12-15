--  Given correlation fixtures, replay every row in both IEEE precisions.
with Ada.Text_IO;
with Ada.Strings.Fixed;
with Ada.Strings.Unbounded; use Ada.Strings.Unbounded;
with Fixture_Reader; use Fixture_Reader;
with Ricemath_Descriptive_Stats; use Ricemath_Descriptive_Stats;
with Ricemath_Descriptive_Stats.Correlation;

procedure Check_Correlation is
   generic
      type Real is digits <>;
   procedure Check (Suffix : String);
   procedure Check (Suffix : String) is
      package C is new Ricemath_Descriptive_Stats.Correlation (Real);
      use C;
      Eps : constant Long_Float := Long_Float (Real'Model_Epsilon);
      Samples : constant Read_Result := Read ("tests/fixtures/samples.tsv");
      function Sample (Name : String) return Vector is
         N : Natural := 0;
      begin
         for Row of Samples.Data.Rows loop
            if To_String (Row (1)) = Name then N := N + 1; end if;
         end loop;
         return Result : Vector (1 .. N) do
            N := 0;
            for Row of Samples.Data.Rows loop
               if To_String (Row (1)) = Name then
                  N := N + 1;
                  Result (N) := Real (Parse (To_String (Row (3))).Value);
               end if;
            end loop;
         end return;
      end Sample;
      function Numbers (Text : String) return Vector is
         Fields : Field_Vectors.Vector;
         First : Positive := Text'First;
      begin
         if Text = "-" or Text = "" then return [1 .. 0 => 0.0]; end if;
         for I in Text'Range loop
            if Text (I) = ',' then
               Fields.Append (To_Unbounded_String (Text (First .. I - 1)));
               First := I + 1;
            end if;
         end loop;
         Fields.Append (To_Unbounded_String (Text (First .. Text'Last)));
         return Result : Vector (1 .. Natural (Fields.Length)) do
            for I in Result'Range loop
               Result (I) := Real (Parse (To_String (Fields (I))).Value);
            end loop;
         end return;
      end Numbers;
      function Call (F : String; X, Y : Vector; Room : Natural;
                     Alt : Alternative := Two_Sided) return Result is
         Scratch : Vector (7 .. 6 + Room) := [others => 42.0];
      begin
         if F = "pearson" then return Pearson (X, Y);
         elsif F = "spearman" then return Spearman (X, Y, Scratch);
         elsif F = "kendall_tau_b" then return Kendall_Tau_B (X, Y);
         elsif F = "kendall_tau_b_merge" then
            return Kendall_Tau_B_Merge (X, Y, Scratch);
         elsif F = "pearson_test" then return Pearson_Test (X, Y, Alt);
         else return Spearman_Test (X, Y, Alt, Scratch);
         end if;
      end Call;
      procedure Error_Is (R : Result; Want : String) is
      begin
         if Want = "-" then pragma Assert (R.Fault.Kind = Ok);
         elsif Want = "NoValue" then pragma Assert (R.Fault.Kind = No_Value);
         else
            pragma Assert (R.Fault.Kind = Invalid_Input);
            pragma Assert (Want = Image (R.Fault.Name)
                           or Want = "InvalidInput:" & Image (R.Fault.Name));
         end if;
      end Error_Is;
      procedure Replay_Coefficients is
         T : constant Read_Result := Read ("tests/fixtures/values" & Suffix & ".tsv");
         Count : Natural := 0;
      begin
         for Row of T.Data.Rows loop
            declare
               F : constant String := To_String (Row (1));
            begin
               if F = "pearson" or F = "spearman" or F = "kendall_tau_b" then
                  declare
                     Variant : constant String := To_String (Row (2));
                     Plus : constant Natural := Ada.Strings.Fixed.Index (Variant, "+");
                     Slash : constant Natural := Ada.Strings.Fixed.Index (Variant, "/");
                     X : constant Vector := Sample (Variant (Variant'First .. Plus - 1));
                     Y : constant Vector := Sample (Variant (Plus + 1 .. Slash - 1));
                     R : constant Result := Call (F, X, Y, 3 * X'Length);
                  begin
                     Count := Count + 1;
                     Error_Is (R, To_String (Row (8)));
                     if R.Fault.Kind = Ok then
                        pragma Assert (Replay_Value (Long_Float (R.Statistic),
                          Parse (To_String (Row (9))).Value,
                          Parse (To_String (Row (11))).Value,
                          Parse (To_String (Row (12))).Value, Eps,
                          Parse (To_String (Row (13)))));
                     end if;
                  end;
               end if;
            end;
         end loop;
         pragma Assert (Count = (if Suffix = "" then 42 else 45));
      end Replay_Coefficients;
      procedure Replay_Extra (Merge : Boolean) is
         File : Ada.Text_IO.File_Type;
         Count : Natural := 0;
      begin
         Ada.Text_IO.Open (File, Ada.Text_IO.In_File, "tests/data/" &
           (if Merge then "kendall_merge" else "correlation_tests") & Suffix & ".tsv");
         while not Ada.Text_IO.End_Of_File (File) loop
            declare
               Line : constant String := Ada.Text_IO.Get_Line (File);
            begin
               if Line'Length > 0 and then Line (Line'First) /= '#' then
                  declare
                     Row : constant Field_Vectors.Vector := Split (Line);
                     function S (I : Positive) return String is (To_String (Row (I)));
                     function V (I : Positive) return Long_Float is (Parse (S (I)).Value);
                     X : constant Vector := Numbers (S (if Merge then 2 else 3));
                     Y : constant Vector := Numbers (S (if Merge then 3 else 4));
                     Alt : constant Alternative := (if Merge then Two_Sided
                       elsif S (2) = "less" then Less
                       elsif S (2) = "greater" then Greater else Two_Sided);
                     R : constant Result := Call (S (1), X, Y,
                       Natural'Value (S (if Merge then 4 else 5)), Alt);
                  begin
                     Count := Count + 1;
                     Error_Is (R, S (if Merge then 5 else 6));
                     if R.Fault.Kind = Ok then
                        if Merge then
                           pragma Assert (Replay_Value (Long_Float (R.Statistic),
                             V (6), V (7), V (8), Eps, Parse (S (9))));
                        else
                           pragma Assert (Within (Long_Float (R.P_Value),
                             Long_Float (Real (V (8))), V (9), V (10), Eps));
                           pragma Assert (abs (Long_Float (R.P_Value) - V (11))
                             <= 1.0E-6 * (1.0 + V (9)) + V (10) * Eps * V (9));
                           pragma Assert (Within (Long_Float (R.Statistic), V (7), 1.0, 64.0, Eps));
                        end if;
                     end if;
                  end;
               end if;
            end;
         end loop;
         Ada.Text_IO.Close (File);
         pragma Assert (Count = (if Merge then 24 else 55));
      end Replay_Extra;
   begin
      Replay_Coefficients;
      Replay_Extra (False);
      Replay_Extra (True);
   end Check;
   procedure Check64 is new Check (Long_Float);
   procedure Check32 is new Check (Float);
begin
   Check64 ("");
   Check32 ("_f32");
   Ada.Text_IO.Put_Line ("Ada correlation checks passed");
end Check_Correlation;
