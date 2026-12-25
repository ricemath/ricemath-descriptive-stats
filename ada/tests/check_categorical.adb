--  Given the categorical and p-adjust reference files, replay them in
--  place and check one invalid input of each function.
with Ada.Strings.Unbounded; use Ada.Strings.Unbounded;
with Ada.Text_IO;
with Interfaces;
with Fixture_Reader; use Fixture_Reader;
with Ricemath_Descriptive_Stats; use Ricemath_Descriptive_Stats;
with Ricemath_Descriptive_Stats.Categorical;
with Ricemath_Descriptive_Stats.P_Adjust;

procedure Check_Categorical with SPARK_Mode => Off is  --  Test input.
   use type Interfaces.Unsigned_64;
   package C is new Ricemath_Descriptive_Stats.Categorical (Long_Float);
   package A is new Ricemath_Descriptive_Stats.P_Adjust (Long_Float);
   subtype U64 is Interfaces.Unsigned_64;
   type U64_List is array (Positive range <>) of U64;

   function Num (S : String) return Long_Float is (Parse (S).Value);

   --  The fields of Text between the separator characters.
   function Fields (Text : String; Sep : Character) return U64_List is
      Result : U64_List (1 .. Text'Length + 1);
      Count  : Natural := 0;
      Start  : Positive := Text'First;
   begin
      for I in Text'First .. Text'Last + 1 loop
         if I > Text'Last or else Text (I) = Sep then
            Count := Count + 1;
            Result (Count) := U64'Value (Text (Start .. I - 1));
            Start := I + 1;
         end if;
      end loop;
      return Result (1 .. Count);
   end Fields;

   function Close (Got, Want, Tol : Long_Float) return Boolean
   is (abs (Got - Want) <= Tol * abs (Want) + 1.0E-300);

   procedure Check_Counts is
      Rows : constant Read_Result := Read ("tests/fixtures/categorical.tsv");
      Seen : Natural := 0;
      procedure One (Row : Field_Vectors.Vector) is
         Kind : constant String := To_String (Row (1));
         Args : constant String := To_String (Row (2));
         Stat : constant Long_Float := Num (To_String (Row (3)));
         Df   : constant Long_Float := Num (To_String (Row (4)));
         P    : constant Long_Float := Num (To_String (Row (5)));
         Min  : constant Long_Float := Num (To_String (Row (6)));
      begin
         Seen := Seen + 1;
         if Kind = "indep" or else Kind = "gindep" or else Kind = "cramer"
         then
            declare
               V  : constant U64_List := Fields (Args, ',');
               Nr : constant Natural := Natural (V (1));
               Nc : constant Natural := Natural (V (2));
               Last : constant Positive :=
                 (if Kind = "indep" then V'Last - 1 else V'Last);
               T  : constant C.Counts (1 .. Last - 2) :=
                 C.Counts (V (3 .. Last));
            begin
               if Kind = "cramer" then
                  declare
                     R : constant C.Value_Result := C.Cramers_V (T, Nr, Nc);
                  begin
                     pragma Assert (R.Fault.Kind = Ok);
                     pragma Assert (Close (R.Value, Stat, 1.0E-12));
                  end;
               else
                  declare
                     R : constant C.Test :=
                       (if Kind = "indep"
                        then C.Chi_Square_Independence
                               (T, Nr, Nc, V (V'Last) = 1)
                        else C.G_Test_Independence (T, Nr, Nc));
                  begin
                     pragma Assert (R.Fault.Kind = Ok);
                     pragma Assert (Close (R.Statistic, Stat, 1.0E-12));
                     pragma Assert (Close (R.P_Value, P, 1.0E-10));
                     pragma Assert (Kind = "gindep" or else R.DF = Df);
                     pragma Assert
                       (Kind = "gindep" or else Close (R.Min_Expected, Min, 1.0E-12));
                  end;
               end if;
            end;
         elsif Kind = "phi" then
            declare
               V : constant U64_List := Fields (Args, ',');
               R : constant C.Value_Result :=
                 C.Phi_Coefficient (V (1), V (2), V (3), V (4));
            begin
               pragma Assert (R.Fault.Kind = Ok);
               pragma Assert (Close (R.Value, Stat, 1.0E-12));
            end;
         elsif Kind = "gof" or else Kind = "ggof" then
            declare
               Semi : constant Natural := Ada.Strings.Unbounded.Index
                 (To_Unbounded_String (Args), ";");
               Rest : constant String := Args (Semi + 1 .. Args'Last);
               Semi2 : constant Natural := Ada.Strings.Unbounded.Index
                 (To_Unbounded_String (Rest), ";");
               Obs  : constant U64_List :=
                 Fields (Rest (Rest'First .. Rest'First + Semi2 - 2), ',');
               Exp_Text : constant String :=
                 Rest (Rest'First + Semi2 .. Rest'Last);
               E    : C.Reals (Obs'Range);
               Pos  : Positive := Exp_Text'First;
               Par  : constant Natural := Natural'Value (Args (Args'First .. Semi - 1));
            begin
               for I in E'Range loop
                  declare
                     Stop : Positive := Pos;
                  begin
                     while Stop <= Exp_Text'Last and then Exp_Text (Stop) /= ','
                     loop
                        Stop := Stop + 1;
                     end loop;
                     E (I) := Num (Exp_Text (Pos .. Stop - 1));
                     Pos := Stop + 1;
                  end;
               end loop;
               declare
                  Ob : constant C.Counts (1 .. Obs'Length) := C.Counts (Obs);
                  R  : constant C.Test :=
                    (if Kind = "gof" then C.Chi_Square_Gof (Ob, E, Par)
                     else C.G_Test_Gof (Ob, E, Par));
               begin
                  pragma Assert (R.Fault.Kind = Ok);
                  pragma Assert (Close (R.Statistic, Stat, 1.0E-12));
                  pragma Assert (Close (R.P_Value, P, 1.0E-10));
               end;
            end;
         elsif Kind = "mcnemar" then
            declare
               V : constant U64_List := Fields (Args, ',');
               R : constant C.Pair_Result :=
                 C.McNemar (V (1), V (2), V (3) = 1);
            begin
               pragma Assert (R.Fault.Kind = Ok);
               pragma Assert (Close (R.Statistic, Stat, 1.0E-12));
               pragma Assert
                 (Close (R.P_Value, P, (if V (1) + V (2) > 1000 then 1.0E-10 else 1.0E-12)));
            end;
         end if;
      end One;
   begin
      pragma Assert (Rows.Status = Read_Ok);
      for Row of Rows.Data.Rows loop
         One (Row);
      end loop;
      pragma Assert (Seen = 181);
   end Check_Counts;

   function Method_Of (S : String) return A.Adjust_Method
   is (if S = "bonferroni" then A.Bonferroni
       elsif S = "sidak" then A.Sidak
       elsif S = "holm" then A.Holm
       elsif S = "holm_sidak" then A.Holm_Sidak
       elsif S = "hochberg" then A.Hochberg
       elsif S = "bh" then A.Benjamini_Hochberg
       else A.Benjamini_Yekutieli);

   type Vector_Access is access A.Vector;
   type List_Array is array (0 .. 255) of Vector_Access;

   function Parse_List (S : String) return A.Vector is
      Result : A.Vector (1 .. S'Length);
      Count  : Natural := 0;
      Start  : Positive := S'First;
   begin
      for I in S'First .. S'Last + 1 loop
         if I > S'Last or else S (I) = ' ' then
            if I > Start then
               Count := Count + 1;
               Result (Count) := Num (S (Start .. I - 1));
            end if;
            Start := I + 1;
         end if;
      end loop;
      return Result (1 .. Count);
   end Parse_List;

   procedure Check_Adjust is
      File  : Ada.Text_IO.File_Type;
      Lists : List_Array := [others => null];
      Done  : Natural := 0;
      procedure One (Row : Field_Vectors.Vector) is
         Kind : constant String := To_String (Row (1));
      begin
         if Kind = "P" then
            Lists (Natural'Value (To_String (Row (2)))) :=
              new A.Vector'(Parse_List (To_String (Row (3))));
         elsif Kind = "R" then
            declare
               P     : A.Vector renames
                 Lists (Natural'Value (To_String (Row (2)))).all;
               M     : constant Natural := P'Length;
               How   : constant A.Adjust_Method :=
                 Method_Of (To_String (Row (3)));
               Alpha : constant Long_Float := Num (To_String (Row (4)));
               Want  : constant String := To_String (Row (5));
               Adj   : A.Vector (1 .. M);
               Flag  : A.Flags (1 .. M);
               Work  : A.Index_Vector (1 .. M);
               Count, Expected : Natural := 0;
            begin
               pragma Assert (A.Adjust (P, How, Adj, Work).Kind = Ok);
               pragma Assert (A.Reject (P, Alpha, How, Flag, Work, Count).Kind = Ok);
               for I in 1 .. M loop
                  pragma Assert ((Adj (I) <= Alpha) = (Want (Want'First + I - 1) = '1'));
                  pragma Assert (Flag (I) = (Want (Want'First + I - 1) = '1'));
                  if Flag (I) then
                     Expected := Expected + 1;
                  end if;
               end loop;
               pragma Assert (Count = Expected);
               Done := Done + 1;
            end;
         elsif Kind = "H" then
            declare
               P    : constant A.Vector := [0.01, 0.04, 0.03, 0.005];
               Want : constant A.Vector := Parse_List (To_String (Row (3)));
               Got  : A.Vector (1 .. 4);
               Work : A.Index_Vector (1 .. 4);
            begin
               pragma Assert
                 (A.Adjust (P, Method_Of (To_String (Row (2))), Got, Work).Kind = Ok);
               for I in 1 .. 4 loop
                  pragma Assert (abs (Got (I) - Want (I)) <= 1.0E-12);
               end loop;
            end;
         end if;
      end One;
   begin
      Ada.Text_IO.Open
        (File, Ada.Text_IO.In_File, "tests/fixtures/p_adjust_cases.tsv");
      while not Ada.Text_IO.End_Of_File (File) loop
         declare
            Line : constant String := Ada.Text_IO.Get_Line (File);
         begin
            if Line'Length > 0 and then Line (Line'First) /= '#'
              and then Line (Line'First .. Line'First + 3) /= "kind"
            then
               One (Split (Line));
            end if;
         end;
      end loop;
      Ada.Text_IO.Close (File);
      pragma Assert (Done > 6000);
   end Check_Adjust;

   procedure Check_Invalid is
      Work  : A.Index_Vector (1 .. 2);
      Out_V : A.Vector (1 .. 2);
      Flag  : A.Flags (1 .. 2);
      Count : Natural;
      Empty : constant A.Vector (1 .. 0) := [];
   begin
      pragma Assert
        (C.Chi_Square_Independence ([1, 2, 3], 2, 2, False).Fault.Kind
         = Invalid_Input);
      pragma Assert
        (C.Chi_Square_Gof ([5, 5], [0.0, 10.0], 0).Fault.Kind = Invalid_Input);
      pragma Assert (C.McNemar (0, 0, True).Fault.Kind = Invalid_Input);
      pragma Assert (C.Phi_Coefficient (0, 0, 3, 4).Fault.Kind = No_Value);
      pragma Assert (A.Adjust (Empty, A.Holm, Out_V, Work).Kind = Invalid_Input);
      pragma Assert
        (A.Reject ([0.1, 0.2], 0.0, A.Holm, Flag, Work, Count).Kind
         = Invalid_Input);
   end Check_Invalid;
begin
   Check_Counts;
   Check_Adjust;
   Check_Invalid;
   Ada.Text_IO.Put_Line ("Ada categorical and p-adjust checks passed");
end Check_Categorical;
