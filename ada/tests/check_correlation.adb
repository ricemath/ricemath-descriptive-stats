--  Given correlation fixtures, replay every row in both IEEE precisions.
with Ada.Text_IO;
with Ada.Strings.Fixed;
with Ada.Strings.Unbounded; use Ada.Strings.Unbounded;
with Fixture_Reader; use Fixture_Reader;
with Ricemath_Descriptive_Stats; use Ricemath_Descriptive_Stats;
with Ricemath_Descriptive_Stats.Correlation;

procedure Check_Correlation with SPARK_Mode => Off is  --  Test arithmetic and file input.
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
         pragma Assert (Count = 30);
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
      procedure Replay_Buffers is
         T : constant Read_Result := Read ("tests/fixtures/buffers.tsv");
         Count : Natural := 0;
      begin
         for Row of T.Data.Rows loop
            if To_String (Row (1)) = "spearman" or To_String (Row (1)) = "kendall_tau_b_merge" then
               Error_Is (Call (To_String (Row (1)), Sample (To_String (Row (2))),
                 Sample (To_String (Row (3))), Natural'Value (To_String (Row (5)))), To_String (Row (6)));
               Count := Count + 1;
            end if;
         end loop;
         pragma Assert (Count = 6);
      end Replay_Buffers;
      --  Given paired samples, coefficients preserve the Rust invariants.
      procedure Properties is
         X : constant Vector := [1.0, 4.0, 2.5, 8.0, 5.0, 3.0];
         Y : constant Vector := [2.0, 3.5, 1.0, 9.0, 4.0, 4.0];
         Shifted, Negative, Perfect, PX, PY : Vector (1 .. 6);
         Perm : constant array (1 .. 6) of Positive := [4, 1, 6, 2, 5, 3];
         Functions : constant array (1 .. 4) of Unbounded_String :=
           [To_Unbounded_String ("pearson"), To_Unbounded_String ("spearman"),
            To_Unbounded_String ("kendall_tau_b"), To_Unbounded_String ("kendall_tau_b_merge")];
      begin
         for I in X'Range loop
            Shifted (I) := 3.0 * Y (I) + 7.0; Negative (I) := -2.0 * Y (I);
            Perfect (I) := 2.0 * X (I) + 1.0;
            PX (I) := X (Perm (I)); PY (I) := Y (Perm (I));
         end loop;
         for F of Functions loop
            declare
               Name : constant String := To_String (F);
               R : constant Result := Call (Name, X, Y, 18);
            begin
               Error_Is (R, "-");
               pragma Assert (abs (R.Statistic) <= 1.0);
               pragma Assert (abs (R.Statistic - Call (Name, Y, X, 18).Statistic) <= 2.0 * Real'Model_Epsilon);
               pragma Assert (abs (R.Statistic - Call (Name, X, Shifted, 18).Statistic) <= 4.0 * Real'Model_Epsilon);
               pragma Assert (abs (R.Statistic + Call (Name, X, Negative, 18).Statistic) <= 4.0 * Real'Model_Epsilon);
               pragma Assert (abs (R.Statistic - Call (Name, PX, PY, 18).Statistic) <= 2.0 * Real'Model_Epsilon);
               pragma Assert (abs (Call (Name, X, Perfect, 18).Statistic - 1.0) <= 4.0 * Real'Model_Epsilon);
               Error_Is (Call (Name, X, [1 .. 6 => 1.0], 18), "NoValue");
               Error_Is (Call (Name, [1 .. 6 => 1.0], X, 18), "NoValue");
            end;
         end loop;
         for F of Functions (1 .. 2) loop
            declare
               Name : constant String := To_String (F) & "_test";
               L : constant Result := Call (Name, X, Y, 18, Less);
               G : constant Result := Call (Name, X, Y, 18, Greater);
               T : constant Result := Call (Name, X, Y, 18);
            begin
               Error_Is (T, "-");
               pragma Assert (abs (L.P_Value + G.P_Value - 1.0) <= 64.0 * Real'Model_Epsilon);
               pragma Assert (abs (T.P_Value - 2.0 * Real'Min (L.P_Value, G.P_Value)) <= 64.0 * Real'Model_Epsilon);
               pragma Assert (abs (T.P_Value - Call (Name, Y, X, 18).P_Value) <= 64.0 * Real'Model_Epsilon);
            end;
         end loop;
         for N in 2 .. 12 loop
            declare
               A, B : Vector (1 .. N);
            begin
               for I in A'Range loop A (I) := Real (I - 1); B (I) := 2.0 * A (I) + 1.0; end loop;
               for F of Functions (2 .. 4) loop
                  pragma Assert (Call (To_String (F), A, B, 3 * N).Statistic = 1.0);
                  for V of B loop V := -V; end loop;
                  pragma Assert (Call (To_String (F), A, B, 3 * N).Statistic = -1.0);
                  for V of B loop V := -V; end loop;
               end loop;
            end;
         end loop;
      end Properties;
      --  Given ties and permutations, merge counting equals pair counting exactly.
      procedure Merge_Properties is
         type Word is mod 2 ** 32;
         Seed : Word := 17;
         Sizes : constant array (1 .. 11) of Positive := [2, 3, 7, 16, 31, 64, 127, 256, 511, 1000, 2000];
      begin
         for N of Sizes loop
            declare
               X, Y : Vector (1 .. N);
               Scratch : Vector (3 .. 3 * N + 3) := [others => Real'Last];
               R, Expected : Result;
            begin
               for V of X loop Seed := Seed * 1_664_525 + 1_013_904_223; V := Real (Seed mod 37); end loop;
               for V of Y loop Seed := Seed * 1_664_525 + 1_013_904_223; V := Real (Seed mod 37); end loop;
               Expected := Kendall_Tau_B (X, Y); R := Kendall_Tau_B_Merge (X, Y, Scratch);
               Error_Is (R, "-"); pragma Assert (R.Statistic = Expected.Statistic);
               pragma Assert (Kendall_Tau_B_Merge (X => Y, Y => X, Scratch => Scratch).Statistic = R.Statistic);
               for V of Y loop V := -V; end loop;
               pragma Assert (Kendall_Tau_B_Merge (X, Y, Scratch).Statistic = -R.Statistic);
               pragma Assert (Scratch (Scratch'Last) = Real'Last);
            end;
         end loop;
         if Real'Machine_Mantissa = 24 then
            declare
               X : constant Vector (1 .. 5794) := [others => 1.0];
            begin
               Error_Is (Call ("kendall_tau_b", X, X, 0), "x");
               Error_Is (Call ("kendall_tau_b_merge", X, X, 0), "x");
            end;
         end if;
      end Merge_Properties;
   begin
      Replay_Coefficients; Replay_Extra (False); Replay_Extra (True);
      Replay_Buffers; Properties; Merge_Properties;
   end Check;
   procedure Check64 is new Check (Long_Float);
   procedure Check32 is new Check (Float);
begin
   Check64 (""); Check32 ("_f32");
   Ada.Text_IO.Put_Line ("Ada correlation checks passed");
end Check_Correlation;
