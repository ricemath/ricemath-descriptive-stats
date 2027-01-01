--  Given t_tests.tsv, anova.tsv and variance_tests.tsv (read in place), replay the rows, then invalid input.
with Ada.Text_IO;
with Ada.Strings.Unbounded;      use Ada.Strings.Unbounded;
with Fixture_Reader;             use Fixture_Reader;
with Ricemath_Descriptive_Stats; use Ricemath_Descriptive_Stats;
with Ricemath_Descriptive_Stats.Hypothesis;

procedure Check_Hypothesis with SPARK_Mode => Off is
   --  Test arithmetic and file input.
   package H is new Ricemath_Descriptive_Stats.Hypothesis (Long_Float);
   use H;
   Max                    : constant := 4096;
   --  Count of the items of a text with the separator.
   function Items (Text : String; Sep : Character) return Natural is
      N : Natural := 0;
   begin
      if Text'Length = 0 then
         return 0;
      end if;
      for C of Text loop
         if C = Sep then
            N := N + 1;
         end if;
      end loop;
      return N + 1;
   end Items;
   --  Item number I (from 1) of a text with the separator.
   function Item (Text : String; Sep : Character; I : Positive) return String
   is
      From  : Positive := Text'First;
      Count : Positive := 1;
   begin
      for P in Text'Range loop
         if Text (P) = Sep then
            if Count = I then
               return Text (From .. P - 1);
            end if;
            Count := Count + 1;
            From := P + 1;
         end if;
      end loop;
      return Text (From .. Text'Last);
   end Item;
   function List (Text : String) return Vector is
      Buffer : Vector (1 .. Items (Text, ',')) := [others => 0.0];
   begin
      for I in Buffer'Range loop
         Buffer (I) := Parse (Item (Text, ',', I)).Value;
      end loop;
      return Buffer;
   end List;
   --  The groups of a text "a,b;c,d" as flat values and sizes.
   procedure Split
     (Text : String; Values : out Vector; Count : out Natural; G : out Sizes)
   is
      Used : Natural := 0;
   begin
      Count := Items (Text, ';');
      for K in 1 .. Count loop
         declare
            V : constant Vector := List (Item (Text, ';', K));
         begin
            G (K) := V'Length;
            Values (Used + 1 .. Used + V'Length) := V;
            Used := Used + V'Length;
         end;
      end loop;
   end Split;
   procedure Near (Got, Want, Tol, Scale : Long_Float; What : String) is
   begin
      pragma
        Assert
          (abs (Got - Want) <= Tol * Scale + 1.0E-300,
           What & Got'Image & Want'Image);
   end Near;
   T_Rows, A_Rows, V_Rows : Natural := 0;
begin
   declare
      Rows : constant Read_Result := Read ("tests/data/t_tests.tsv");
   begin
      for Row of Rows.Data.Rows loop
         declare
            function F (I : Positive) return String
            is (To_String (Row (I)));
            function V (I : Positive) return Long_Float
            is (Parse (F (I)).Value);
            Kind : constant String := F (1);
            How  : constant Variances :=
              (if F (5) = "welch" then Welch else Pooled);
            R    : T_Result;
         begin
            if Kind = "cohen_d" or else Kind = "hedges_g" then
               declare
                  Got : constant Value_Result :=
                    (if Kind = "cohen_d"
                     then Cohen_D (List (F (2)), List (F (3)))
                     else Hedges_G (List (F (2)), List (F (3))));
               begin
                  pragma Assert (Got.Fault.Kind = Ok, Kind);
                  Near (Got.Value, V (7), 1.0E-12, abs V (7), Kind);
               end;
            else
               if Kind = "t_test_one_sample" then
                  R := T_Test_One_Sample (List (F (2)), V (4), V (6));
               elsif Kind = "t_test_paired" then
                  R := T_Test_Paired (List (F (2)), List (F (3)), V (6));
               elsif Kind = "t_test_two_sample" then
                  R :=
                    T_Test_Two_Sample (List (F (2)), List (F (3)), How, V (6));
               elsif Kind = "t_test_one_sample_from_summary" then
                  declare
                     A : constant Vector := List (F (2));
                  begin
                     R :=
                       T_Test_One_Sample_From_Summary
                         (A (1), A (2), Natural (A (3)), V (4), V (6));
                  end;
               else
                  declare
                     A : constant Vector := List (F (2));
                     B : constant Vector := List (F (3));
                  begin
                     R :=
                       T_Test_Two_Sample_From_Summary
                         (A (1),
                          A (2),
                          Natural (A (3)),
                          B (1),
                          B (2),
                          Natural (B (3)),
                          How,
                          V (6));
                  end;
               end if;
               pragma Assert (R.Fault.Kind = Ok, Kind);
               declare
                  Scale : constant Long_Float :=
                    abs V (12) + (V (15) - V (14)) / 2.0;
               begin
                  Near
                    (R.Statistic,
                     V (7),
                     1.0E-12,
                     Long_Float'Max (abs V (7), 1.0E-3),
                     "statistic");
                  Near (R.DF, V (8), 1.0E-12, abs V (8), "df");
                  Near
                    (R.P_Two_Sided, V (9), 1.0E-10, abs V (9), "p_two_sided");
                  Near (R.P_Less, V (10), 1.0E-10, abs V (10), "p_less");
                  Near (R.P_Greater, V (11), 1.0E-10, abs V (11), "p_greater");
                  Near (R.Estimate, V (12), 1.0E-10, Scale, "estimate");
                  Near
                    (R.Standard_Error,
                     V (13),
                     1.0E-10,
                     abs V (13),
                     "standard_error");
                  Near (R.CI_Low, V (14), 1.0E-10, Scale, "ci_low");
                  Near (R.CI_High, V (15), 1.0E-10, Scale, "ci_high");
               end;
            end if;
            T_Rows := T_Rows + 1;
         end;
      end loop;
   end;
   pragma Assert (T_Rows >= 200, T_Rows'Image);
   declare
      Rows : constant Read_Result := Read ("tests/fixtures/anova.tsv");
   begin
      for Row of Rows.Data.Rows loop
         declare
            function F (I : Positive) return String
            is (To_String (Row (I)));
            function V (I : Positive) return Long_Float
            is (Parse (F (I)).Value);
            Values : Vector (1 .. Max);
            Sz     : Sizes (1 .. 64);
            K      : Natural;
         begin
            if F (1) = "anova_one_way" then
               Split (F (2), Values, K, Sz);
               declare
                  Total : Natural := 0;
               begin
                  for I in 1 .. K loop
                     Total := Total + Sz (I);
                  end loop;
                  declare
                     R : constant Anova_Result :=
                       Anova_One_Way (Values (1 .. Total), Sz (1 .. K));
                  begin
                     pragma Assert (R.Fault.Kind = Ok, F (2));
                     Near (R.SS_Between, V (3), 1.0E-11, abs V (3), "ssb");
                     Near (R.SS_Within, V (4), 1.0E-11, abs V (4), "ssw");
                     Near (R.F, V (5), 1.0E-11, abs V (5), "f");
                     Near (R.P_Value, V (6), 1.0E-9, abs V (6), "p");
                  end;
               end;
               A_Rows := A_Rows + 1;
            end if;
         end;
      end loop;
   end;
   pragma Assert (A_Rows >= 20, A_Rows'Image);
   declare
      Rows : constant Read_Result :=
        Read ("tests/fixtures/variance_tests.tsv");
   begin
      for Row of Rows.Data.Rows loop
         declare
            function F (I : Positive) return String
            is (To_String (Row (I)));
            function V (I : Positive) return Long_Float
            is (Parse (F (I)).Value);
            Values   : Vector (1 .. Max);
            Sz       : Sizes (1 .. 64);
            K, Total : Natural := 0;
         begin
            if F (1) = "bartlett" or else F (1) = "ftest" then
               Split (F (3), Values, K, Sz);
               for I in 1 .. K loop
                  Total := Total + Sz (I);
               end loop;
               if F (1) = "bartlett" then
                  declare
                     R : constant Bartlett_Result :=
                       Bartlett (Values (1 .. Total), Sz (1 .. K));
                  begin
                     pragma Assert (R.Fault.Kind = Ok, F (3));
                     Near (R.Statistic, V (4), 1.0E-11, abs V (4), "T");
                     Near (R.P_Value, V (7), 1.0E-9, abs V (7), "p");
                  end;
               else
                  declare
                     R : constant F_Result :=
                       F_Test_Variances
                         (Values (1 .. Sz (1)), Values (Sz (1) + 1 .. Total));
                  begin
                     pragma Assert (R.Fault.Kind = Ok, F (3));
                     Near (R.Statistic, V (4), 1.0E-11, abs V (4), "F");
                     Near (R.P_Less, V (7), 1.0E-9, abs V (7), "p_less");
                  end;
               end if;
               V_Rows := V_Rows + 1;
            end if;
         end;
      end loop;
   end;
   pragma Assert (V_Rows >= 10, V_Rows'Image);
   --  One invalid input of each family gives an error value, not an exception.
   pragma
     Assert (T_Test_One_Sample ([1.0], 0.0, 0.95).Fault.Kind = Invalid_Input);
   pragma
     Assert
       (T_Test_One_Sample ([1.0, 2.0], 0.0, 1.5).Fault.Kind = Invalid_Input);
   pragma
     Assert (T_Test_One_Sample ([2.0, 2.0], 0.0, 0.95).Fault.Kind = No_Value);
   pragma
     Assert (Anova_One_Way ([1.0, 2.0, 3.0], [3]).Fault.Kind = Invalid_Input);
   pragma
     Assert
       (Bartlett ([1.0, 2.0, 3.0, 2.0, 2.0, 2.0], [3, 3]).Fault.Kind
          = No_Value);
   Ada.Text_IO.Put_Line
     ("hypothesis rows:" & T_Rows'Image & A_Rows'Image & V_Rows'Image);
   declare
      Rows : constant Read_Result := Read ("tests/fixtures/anova.tsv");
      Seen : Natural := 0;
   begin
      for Row of Rows.Data.Rows loop
         if To_String (Row (1)) = "kruskal_wallis" then
            declare
               Values, Work : Vector (1 .. Max);
               Sz           : Sizes (1 .. 64);
               K, Total     : Natural := 0;
               R            : Kruskal_Result;
            begin
               Split (To_String (Row (2)), Values, K, Sz);
               for I in 1 .. K loop
                  Total := Total + Sz (I);
               end loop;
               R := Kruskal_Wallis (Values (1 .. Total), Sz (1 .. K), Work);
               pragma Assert (R.Fault.Kind = Ok);
               Near
                 (R.H,
                  Parse (To_String (Row (3))).Value,
                  1.0E-10,
                  Long_Float'Max (1.0, abs R.H),
                  "kruskal h");
               Near
                 (R.Tie_Correction,
                  Parse (To_String (Row (4))).Value,
                  1.0E-11,
                  1.0,
                  "tie correction");
               Near
                 (R.P_Value,
                  Parse (To_String (Row (5))).Value,
                  1.0E-8,
                  Long_Float'Max (1.0E-100, R.P_Value),
                  "kruskal p");
               Seen := Seen + 1;
            end;
         end if;
      end loop;
      pragma Assert (Seen > 0);
   end;
   declare
      Rows : constant Read_Result :=
        Read ("tests/fixtures/variance_tests.tsv");
      Seen : Natural := 0;
   begin
      for Row of Rows.Data.Rows loop
         if To_String (Row (1)) = "levene" then
            declare
               Values, Work : Vector (1 .. Max);
               Sz           : Sizes (1 .. 64);
               K, Total     : Natural := 0;
               R, B         : Levene_Result;
               Centre_Text  : constant String := To_String (Row (2));
               How          : Centre := Group_Mean;
               Cut          : Long_Float := 0.0;
            begin
               Split (To_String (Row (3)), Values, K, Sz);
               for I in 1 .. K loop
                  Total := Total + Sz (I);
               end loop;
               if Centre_Text = "median" then
                  How := Group_Median;
               elsif Centre_Text /= "mean" then
                  How := Trimmed;
                  declare
                     Fraction : constant String := Item (Centre_Text, ':', 2);
                  begin
                     Cut :=
                       Parse (Item (Fraction, '/', 1)).Value
                       / Parse (Item (Fraction, '/', 2)).Value;
                  end;
               end if;
               R := Levene (Values (1 .. Total), Sz (1 .. K), How, Cut, Work);
               pragma Assert (R.Fault.Kind = Ok, Display (R.Fault));
               Near
                 (R.Statistic,
                  Parse (To_String (Row (4))).Value,
                  1.0E-10,
                  abs R.Statistic,
                  "levene");
               Near
                 (R.P,
                  Parse (To_String (Row (7))).Value,
                  1.0E-8,
                  Long_Float'Max (R.P, 1.0E-200),
                  "levene p");
               if How = Group_Median then
                  B := Brown_Forsythe (Values (1 .. Total), Sz (1 .. K), Work);
                  pragma
                    Assert
                      (B.Fault.Kind = Ok
                         and then B.Statistic = R.Statistic
                         and then B.P = R.P);
               end if;
               Seen := Seen + 1;
            end;
         end if;
      end loop;
      pragma Assert (Seen > 0);
   end;
end Check_Hypothesis;
