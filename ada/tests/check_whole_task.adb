--  Given plain_api reference records, every whole-task record field agrees.
with Ada.Strings.Fixed;          use Ada.Strings.Fixed;
with Ada.Strings.Unbounded;      use Ada.Strings.Unbounded;
with Ada.Text_IO;
with Fixture_Reader;             use Fixture_Reader;
with Ricemath_Descriptive_Stats; use Ricemath_Descriptive_Stats;
with Ricemath_Descriptive_Stats.Whole_Task;

procedure Check_Whole_Task with SPARK_Mode => Off is
   package W is new Ricemath_Descriptive_Stats.Whole_Task (Long_Float);
   use W;
   Rows : constant Read_Result := Read ("tests/data/plain_api.tsv");
   Seen : Natural := 0;
   function Numbers (Text : String; Which : Positive) return Vector is
      From   : Positive := Text'First;
      Last   : Natural;
      Buffer : Vector (1 .. Text'Length);
      Used   : Natural := 0;
   begin
      for I in 1 .. Which loop
         From := Index (Text, "[", From) + 1;
      end loop;
      Last := Index (Text, "]", From) - 1;
      while From <= Last loop
         declare
            Stop : Natural := Index (Text, ",", From);
         begin
            if Stop = 0 or else Stop > Last then
               Stop := Last + 1;
            end if;
            Used := Used + 1;
            Buffer (Used) := Parse (Text (From .. Stop - 1)).Value;
            From := Stop + 1;
         end;
      end loop;
      return Buffer (1 .. Used);
   end Numbers;
   procedure Near (Got : Long_Float; Record_Text, Name : String) is
      First : Positive :=
        Index (Record_Text, " " & Name & ": ") + Name'Length + 3;
      Last  : Natural := First;
   begin
      if Record_Text (First .. First + 4) = "Some(" then
         First := First + 5;
      end if;
      Last := First;
      while Last <= Record_Text'Last
        and then Record_Text (Last) /= ','
        and then Record_Text (Last) /= ' '
        and then Record_Text (Last) /= ')'
      loop
         Last := Last + 1;
      end loop;
      declare
         Want : constant Long_Float :=
           Parse (Record_Text (First .. Last - 1)).Value;
      begin
         pragma
           Assert
             (abs (Got - Want) <= 1.0E-9 * Long_Float'Max (1.0, abs Want),
              Name & Got'Image & Want'Image);
      end;
   end Near;
begin
   for Row of Rows.Data.Rows loop
      declare
         Call       : constant String := To_String (Row (1));
         Text       : constant String := To_String (Row (2));
         Confidence : Long_Float;
      begin
         if Index (Call, "describe_sample(") = 1 then
            declare
               Data  : constant Vector := Numbers (Call, 1);
               Work  : Vector (1 .. Data'Length);
               Start : constant Positive := Index (Call, "]") + 2;
               Stop  : constant Positive := Index (Call, ",", Start + 1);
               R     : Sample_Summary;
            begin
               Confidence := Parse (Call (Start + 1 .. Stop - 1)).Value;
               R := Describe_Sample (Data, Confidence, Work);
               pragma Assert (R.Fault.Kind = Ok);
               Near (Long_Float (R.Count), Text, "count");
               Near (R.Mean, Text, "mean");
               Near (R.Variance, Text, "variance");
               Near (R.Std_Dev, Text, "std_dev");
               Near (R.Std_Error, Text, "std_error");
               Near (R.Mean_Low, Text, "mean_low");
               Near (R.Mean_High, Text, "mean_high");
               Near (R.Smallest, Text, "smallest");
               Near (R.Q1, Text, "q1");
               Near (R.Median, Text, "median");
               Near (R.Q3, Text, "q3");
               Near (R.Largest, Text, "largest");
               Near (R.Iqr, Text, "iqr");
               pragma Assert (R.Has_Skewness and R.Has_Kurtosis);
               Near (R.Skewness, Text, "skewness");
               Near (R.Kurtosis, Text, "kurtosis");
               Seen := Seen + 1;
            end;
         elsif Index (Call, "compare_two_groups(") = 1
           or else Index (Call, "compare_paired(") = 1
         then
            declare
               X     : constant Vector := Numbers (Call, 1);
               Y     : constant Vector := Numbers (Call, 2);
               Start : constant Positive :=
                 Index (Call, "]", Index (Call, "]") + 1) + 3;
            begin
               Confidence := Parse (Call (Start .. Call'Last - 1)).Value;
               if Index (Call, "compare_two_groups(") = 1 then
                  declare
                     R : constant Group_Comparison :=
                       Compare_Two_Groups (X, Y, Confidence);
                  begin
                     pragma Assert (R.Fault.Kind = Ok);
                     Near (Long_Float (R.Count_X), Text, "count_x");
                     Near (Long_Float (R.Count_Y), Text, "count_y");
                     Near (R.Mean_X, Text, "mean_x");
                     Near (R.Mean_Y, Text, "mean_y");
                     Near (R.Difference, Text, "difference");
                     Near (R.T, Text, "t");
                     Near (R.Df, Text, "df");
                     Near (R.P_Two_Sided, Text, "p_two_sided");
                     Near (R.Difference_Low, Text, "difference_low");
                     Near (R.Difference_High, Text, "difference_high");
                     Near (R.Cohen_D, Text, "cohen_d");
                     Near (R.Hedges_G, Text, "hedges_g");
                     Near (R.G_Low, Text, "g_low");
                     Near (R.G_High, Text, "g_high");
                  end;
               else
                  declare
                     R : constant Paired_Comparison :=
                       Compare_Paired (X, Y, Confidence);
                  begin
                     pragma Assert (R.Fault.Kind = Ok);
                     Near (Long_Float (R.Count), Text, "count");
                     Near (R.Mean_Difference, Text, "mean_difference");
                     Near (R.Sd_Difference, Text, "sd_difference");
                     Near (R.T, Text, "t");
                     Near (R.Df, Text, "df");
                     Near (R.P_Two_Sided, Text, "p_two_sided");
                     Near (R.Difference_Low, Text, "difference_low");
                     Near (R.Difference_High, Text, "difference_high");
                     Near (R.Effect_Dz, Text, "effect_dz");
                     Near (R.Dz_Low, Text, "dz_low");
                     Near (R.Dz_High, Text, "dz_high");
                  end;
               end if;
               Seen := Seen + 1;
            end;
         end if;
      end;
   end loop;
   pragma Assert (Seen = 3);
   declare
      Work : Vector (3 .. 5);
      R    : constant Sample_Summary :=
        Describe_Sample ([2.0, 2.0, 2.0], 0.9, Work);
   begin
      pragma Assert (R.Fault.Kind = Ok and then R.Mean_Low = R.Mean_High);
      pragma Assert (not R.Has_Skewness and not R.Has_Kurtosis);
      pragma
        Assert
          (Compare_Two_Groups ([2.0, 2.0], [3.0, 3.0], 0.9).Fault.Kind
             = No_Value);
      pragma
        Assert
          (Compare_Paired ([1.0, 2.0], [3.0], 0.9).Fault.Kind = Invalid_Input);
   end;
   Ada.Text_IO.Put_Line ("Ada whole-task replay passed");
end Check_Whole_Task;
