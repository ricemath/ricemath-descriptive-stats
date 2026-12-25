--  Given ratio.tsv (read in place from tests/data), replay every row in both types, then the absent limits and the errors.
with Ada.Text_IO;
with Ada.Strings.Unbounded; use Ada.Strings.Unbounded;
with Fixture_Reader; use Fixture_Reader;
with Ricemath_Descriptive_Stats; use Ricemath_Descriptive_Stats;
with Ricemath_Descriptive_Stats.Ratio;
procedure Check_Ratio with SPARK_Mode => Off is --  Test arithmetic and file input.
   generic
      type Real is digits <>;
   procedure Check (Rel : Long_Float; Skip_Big : Boolean);
   procedure Check (Rel : Long_Float; Skip_Big : Boolean) is
      package R is new Ricemath_Descriptive_Stats.Ratio (Real);
      use R;
      Kinds : array (Ratio_Kind) of Natural := [others => 0];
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
      function Num (Text : String) return Real
      is (Real (Parse (Text).Value));
      function Big (Text : String) return Boolean
      is (for some I in Text'Range => Text (I) = '+');
      File : Ada.Text_IO.File_Type;
      Rows : Natural := 0;
   begin
      Ada.Text_IO.Open (File, Ada.Text_IO.In_File, "tests/data/ratio.tsv");
      while not Ada.Text_IO.End_Of_File (File) loop
         declare
            Line : constant String := Ada.Text_IO.Get_Line (File);
         begin
            if Line'Length > 0 and then Line (Line'First) /= '#' then
               declare
                  F : constant Field_Vectors.Vector := Split (Line);
                  Name : constant String := To_String (F (1));
                  A : constant String := To_String (F (2));
                  B : constant String := To_String (F (3));
                  V : constant Variances :=
                    (if To_String (F (4)) = "welch" then Welch else Pooled);
                  Conf : constant Real := Num (To_String (F (5)));
                  Want : constant String := To_String (F (6));
                  Q : Result;
                  Lo, Hi : Long_Float := 0.0;
                  Scale : Long_Float;
                  Want_Kind : Ratio_Kind;
               begin
                  if not (Skip_Big and then (Big (A) or else Big (B))) then
                     Rows := Rows + 1;
                     if Name = "ratio_of_means_from_summary" then
                        declare
                           S1 : constant Vector := List (A (A'First .. A'Last));
                           S2 : constant Vector := List (B);
                        begin
                           Q := Ratio_Of_Means_From_Summary
                             (S1 (1), S1 (2), Natural (S1 (3)),
                              S2 (1), S2 (2), Natural (S2 (3)), V, Conf);
                        end;
                     elsif Name = "ratio_of_means_paired" then
                        Q := Ratio_Of_Means_Paired (List (A), List (B), Conf);
                     else
                        Q := Ratio_Of_Means (List (A), List (B), V, Conf);
                     end if;
                     Want_Kind :=
                       (if Want = "bounded" then Bounded
                        elsif Want = "outside" then Outside else Unlimited);
                     pragma Assert (Q.Fault.Kind = Ok, Name & Line);
                     pragma Assert (Q.Kind = Want_Kind, Name & Line);
                     Kinds (Q.Kind) := Kinds (Q.Kind) + 1;
                     if Q.Kind /= Unlimited then
                        Lo := Long_Float (Q.Lower);
                        Hi := Long_Float (Q.Upper);
                        Scale :=
                          Long_Float'Max
                            (Long_Float'Max
                               (abs Parse (To_String (F (10))).Value,
                                abs Parse (To_String (F (11))).Value),
                             abs Long_Float (Q.Ratio));
                        pragma Assert
                          (abs (Lo - Parse (To_String (F (10))).Value)
                           <= Rel * Scale, "lower " & Line);
                        pragma Assert
                          (abs (Hi - Parse (To_String (F (11))).Value)
                           <= Rel * Scale, "upper " & Line);
                     end if;
                  end if;
               end;
            end if;
         end;
      end loop;
      Ada.Text_IO.Close (File);
      pragma Assert (Rows > 100);
      pragma Assert (Kinds (Bounded) > 10 and then Kinds (Outside) > 10
                     and then Kinds (Unlimited) > 10);
      declare
         X : constant Vector := [10.0, 11.0, 9.0, 10.5, 9.5];
         Y : constant Vector := [0.5, -0.6, 0.4, -0.5, 0.1];
         Z : constant Vector := [12.0, 13.5, 11.8, 12.9, 13.1];
         W : constant Vector := [6.1, 5.8, 6.4, 6.0, 5.7];
         Q : constant Result := Ratio_Of_Means (X, Y, Pooled, 0.95);
         P : constant Result := Ratio_Of_Means_Paired (Z, W, 0.95);
         T : constant Real := 1.0;
      begin
         --  A limit that does not exist has no number: the kind is not bounded
         --  and the unlimited case has no limit component at all.
         pragma Assert (Q.Fault.Kind = Ok and then Q.Kind /= Bounded);
         pragma Assert (Q.Kind in Outside | Unlimited | At_Most | At_Least);
         pragma Assert (P.Kind = Bounded and then P.Lower <= P.Ratio
                        and then P.Ratio <= P.Upper);
         pragma Assert
           (Ratio_Of_Means_From_Summary (T, 1.0, 5, 0.0, 1.0, 5, Welch, 0.95)
              .Fault.Kind = No_Value);
         pragma Assert
           (Ratio_Of_Means ([1.0], W, Pooled, 0.95).Fault.Kind = Invalid_Input);
         pragma Assert
           (Ratio_Of_Means_Paired ([1.0, 2.0, 3.0], [1.0, 2.0], 0.95)
              .Fault.Kind = Invalid_Input);
         pragma Assert
           (Ratio_Of_Means (Z, W, Pooled, 1.0).Fault.Kind = Invalid_Input);
         pragma Assert
           (Ratio_Of_Means (Z, W, Pooled, 0.95).Kind = Bounded);
      end;
   end Check;
   procedure Check64 is new Check (Long_Float);
   procedure Check32 is new Check (Float);
begin
   Check64 (1.0e-9, False); Check32 (2.0e-3, True);
   Ada.Text_IO.Put_Line ("Ada ratio of means fixtures and examples passed");
end Check_Ratio;
