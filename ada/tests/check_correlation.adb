--  Given correlation fixtures, replay every row in both IEEE precisions.
with Ada.Text_IO;
with Ada.Strings.Fixed;
with Ada.Strings.Maps;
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
         Buffer : Vector (1 .. Natural (Samples.Data.Rows.Length));
         N : Natural := 0;
      begin
         for Row of Samples.Data.Rows loop
            if To_String (Row (1)) = Name then
               N := N + 1; Buffer (N) := Real (Parse (To_String (Row (3))).Value);
            end if;
         end loop;
         return Buffer (1 .. N);
      end Sample;
      function Numbers (Text : String) return Vector is
         Fields : constant Field_Vectors.Vector := Split
           (Ada.Strings.Fixed.Translate (Text, Ada.Strings.Maps.To_Mapping (",", "" & ASCII.HT)));
      begin
         if Text = "-" or Text = "" then return [1 .. 0 => 0.0]; end if;
         return Result : Vector (1 .. Natural (Fields.Length)) do
            for I in Result'Range loop Result (I) := Real (Parse (To_String (Fields (I))).Value); end loop;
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
      --  All fixture formats use the same stream, dispatch, and error checks.
      procedure Replay (Format : Positive; Expected : Natural) is
         File : Ada.Text_IO.File_Type;
         Count : Natural := 0;
         Path : constant String := (case Format is
           when 1 => "tests/fixtures/values" & Suffix & ".tsv",
           when 2 => "tests/data/correlation_tests" & Suffix & ".tsv",
           when 3 => "tests/data/kendall_merge" & Suffix & ".tsv",
           when others => "tests/fixtures/buffers.tsv");
         procedure Check_Row (Row : Field_Vectors.Vector) is
            function S (I : Positive) return String is (To_String (Row (I)));
            function V (I : Positive) return Long_Float is (Parse (S (I)).Value);
            F : constant String := S (1);
            Variant : constant String := S (2);
            Plus : constant Natural := Ada.Strings.Fixed.Index (Variant, "+");
            Slash : constant Natural := Ada.Strings.Fixed.Index (Variant, "/");
            X : constant Vector := (case Format is
              when 1 => Sample (Variant (Variant'First .. Plus - 1)),
              when 4 => Sample (S (2)), when others => Numbers (S (if Format = 2 then 3 else 2)));
            Y : constant Vector := (case Format is
              when 1 => Sample (Variant (Plus + 1 .. Slash - 1)),
              when 4 => Sample (S (3)), when others => Numbers (S (if Format = 2 then 4 else 3)));
            Room : constant Natural := (if Format = 1 then 3 * X'Length
              else Natural'Value (S (if Format = 3 then 4 else 5)));
            Alt : constant Alternative := (if Format /= 2 then Two_Sided
              elsif S (2) = "less" then Less elsif S (2) = "greater" then Greater else Two_Sided);
            R : constant Result := Call (F, X, Y, Room, Alt);
            E : constant Positive := (if Format = 1 then 8 elsif Format = 3 then 5 else 6);
            Scale : constant Positive := (if Format = 1 then 11 else 7);
         begin
            Count := Count + 1; Error_Is (R, S (E));
            if R.Fault.Kind = Ok then
               if Format = 1 or Format = 3 then
                  pragma Assert (Replay_Value (Long_Float (R.Statistic),
                    V (E + 1), V (Scale), V (Scale + 1), Eps, Parse (S (Scale + 2))));
               elsif Format = 2 then
                  pragma Assert (Within (Long_Float (R.P_Value), Long_Float (Real (V (8))), V (9), V (10), Eps));
                  pragma Assert (abs (Long_Float (R.P_Value) - V (11))
                    <= 1.0E-6 * (1.0 + V (9)) + V (10) * Eps * V (9));
                  pragma Assert (Within (Long_Float (R.Statistic), V (7), 1.0, 64.0, Eps));
               end if;
            end if;
         end Check_Row;
      begin
         Ada.Text_IO.Open (File, Ada.Text_IO.In_File, Path);
         while not Ada.Text_IO.End_Of_File (File) loop
            declare
               Line : constant String := Ada.Text_IO.Get_Line (File);
               Row : constant Field_Vectors.Vector := Split (Line);
               F : constant String := To_String (Row (1));
            begin
               if Line'Length > 0 and then Line (Line'First) /= '#'
                 and then (F = "pearson" or F = "spearman" or F = "kendall_tau_b"
                   or F = "kendall_tau_b_merge" or F = "pearson_test" or F = "spearman_test")
               then Check_Row (Row); end if;
            end;
         end loop;
         Ada.Text_IO.Close (File); pragma Assert (Count = Expected);
      end Replay;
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
               Symmetry_Bound : constant Real :=
                 (if Name = "pearson" then 2.0 * Real'Model_Epsilon else 0.0);
               Perfect_Bound : constant Real :=
                 (if Name = "pearson" then 4.0 * Real'Model_Epsilon else 0.0);
            begin
               Error_Is (R, "-");
               pragma Assert (abs (R.Statistic) <= 1.0);
               pragma Assert (abs (R.Statistic - Call (Name, Y, X, 18).Statistic) <= Symmetry_Bound);
               pragma Assert (abs (R.Statistic - Call (Name, X, Shifted, 18).Statistic) <= 4.0 * Real'Model_Epsilon);
               pragma Assert (abs (R.Statistic + Call (Name, X, Negative, 18).Statistic) <= 4.0 * Real'Model_Epsilon);
               pragma Assert (abs (R.Statistic - Call (Name, PX, PY, 18).Statistic) <= Symmetry_Bound);
               pragma Assert (abs (Call (Name, X, Perfect, 18).Statistic - 1.0) <= Perfect_Bound);
               Error_Is (Call (Name, X, [1 .. 6 => 1.0], 18), "NoValue");
               Error_Is (Call (Name, [1 .. 6 => 1.0], X, 18), "NoValue");
               pragma Assert (Display
                 (Call (Name, X, [1 .. 6 => 1.0], 18).Fault) =
                 "no value: " & (if Name = "pearson" or Name = "spearman"
                   then "zero variance" else "all pairs tied in an input"));
               pragma Assert (Display
                 (Call (Name, [1 .. 6 => 1.0], X, 18).Fault) =
                 "no value: " & (if Name = "pearson" or Name = "spearman"
                   then "zero variance" else "all pairs tied in an input"));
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
      --  Given all alternatives, tails obey symmetry and complement rules.
      procedure Tail_Properties is
         X : constant Vector := [1.0, 4.0, 2.5, 8.0, 5.0, 3.0];
         type Cases is array (1 .. 4) of Vector (1 .. 6);
         Samples : constant Cases :=
           [[2.0, 3.5, 1.0, 9.0, 4.0, 4.0], X,
            [-X (1), -X (2), -X (3), -X (4), -X (5), -X (6)],
            [1.0, -1.0, 0.0, 0.0, -1.0, 1.0]];
         Bound : constant Real := 64.0 * Real'Model_Epsilon;
         Names : constant array (1 .. 2) of Unbounded_String :=
           [To_Unbounded_String ("pearson_test"),
            To_Unbounded_String ("spearman_test")];
      begin
         for Name of Names loop
            for Y of Samples loop
               declare
                  F : constant String := To_String (Name);
                  L : constant Result := Call (F, X, Y, 18, Less);
                  G : constant Result := Call (F, X, Y, 18, Greater);
                  T : constant Result := Call (F, X, Y, 18);
                  Negative : Vector (Y'Range);
               begin
                  Error_Is (L, "-"); Error_Is (G, "-"); Error_Is (T, "-");
                  pragma Assert (abs (L.P_Value + G.P_Value - 1.0) <= Bound);
                  pragma Assert (abs (T.P_Value -
                    2.0 * Real'Min (L.P_Value, G.P_Value)) <= Bound);
                  for A in Alternative loop
                     declare
                        R : constant Result := Call (F, X, Y, 18, A);
                        S : constant Result := Call (F, Y, X, 18, A);
                        Coefficient : constant Result :=
                          Call (F (F'First .. F'Last - 5), X, Y, 18);
                     begin
                        Error_Is (R, "-"); Error_Is (S, "-");
                        pragma Assert (abs (R.P_Value - S.P_Value) <= Bound);
                        pragma Assert (abs (R.Statistic - S.Statistic) <= Bound);
                        pragma Assert (R.Statistic = Coefficient.Statistic);
                        pragma Assert (R.P_Value >= 0.0 and R.P_Value <= 1.0);
                     end;
                  end loop;
                  for I in Y'Range loop Negative (I) := -Y (I); end loop;
                  pragma Assert (abs (G.P_Value -
                    Call (F, X, Negative, 18, Less).P_Value) <= Bound);
               end;
            end loop;
         end loop;
      end Tail_Properties;
      --  Given invalid arguments, checks return the Rust error text in order.
      procedure Validation is
         X : constant Vector := [1.0, 2.0, 3.0];
         Bad : constant Vector := Numbers ("nan,inf,-inf");
         Names : constant array (1 .. 6) of Unbounded_String :=
           [To_Unbounded_String ("pearson"), To_Unbounded_String ("spearman"),
            To_Unbounded_String ("kendall_tau_b"),
            To_Unbounded_String ("kendall_tau_b_merge"),
            To_Unbounded_String ("pearson_test"),
            To_Unbounded_String ("spearman_test")];
      begin
         for Name of Names loop
            declare
               F : constant String := To_String (Name);
            begin
               pragma Assert (Display (Call (F, Bad, X (1 .. 2), 0).Fault) =
                 "invalid input x: every value must be finite (no NaN, no infinity)");
               pragma Assert (Display (Call (F, X, Bad (1 .. 2), 0).Fault) =
                 "invalid input y: must have the same length as x");
               pragma Assert (Display (Call (F, X, Bad, 0).Fault) =
                 "invalid input y: every value must be finite (no NaN, no infinity)");
               Error_Is (Call (F, X (1 .. 1), X (1 .. 1), 0), "x");
               if F = "spearman" or F = "spearman_test" or
                 F = "kendall_tau_b_merge" then
                  pragma Assert (Display (Call (F, X, X, 8).Fault) =
                    "invalid input scratch: is too short");
               end if;
            end;
         end loop;
      end Validation;
      --  Given valid slices at the last index, workspace bounds must not overflow.
      procedure Boundary_Slices is
         X : constant Vector (Positive'Last - 2 .. Positive'Last) :=
           [1.0, 2.0, 3.0];
         Y : constant Vector (11 .. 13) := [3.0, 2.0, 1.0];
         Scratch : Vector (Positive'Last - 9 .. Positive'Last) :=
           [others => 42.0];
         R : Result;
      begin
         R := Pearson (X, Y);
         Error_Is (R, "-");
         pragma Assert (R.Statistic = -1.0);
         R := Spearman (X, Y, Scratch (Scratch'First + 1 .. Scratch'Last));
         Error_Is (R, "-");
         pragma Assert (R.Statistic = -1.0);
         R := Kendall_Tau_B_Merge
           (X, Y, Scratch (Scratch'First + 1 .. Scratch'Last));
         Error_Is (R, "-");
         pragma Assert (R.Statistic = -1.0);
         pragma Assert (Scratch (Scratch'First) = 42.0);
      end Boundary_Slices;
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
      Replay (1, 30); Replay (2, 55); Replay (3, 24); Replay (4, 6);
      Properties; Tail_Properties; Validation; Merge_Properties; Boundary_Slices;
   end Check;
   procedure Check64 is new Check (Long_Float);
   procedure Check32 is new Check (Float);
begin
   Check64 (""); Check32 ("_f32");
   Ada.Text_IO.Put_Line ("Ada correlation checks passed");
end Check_Correlation;
