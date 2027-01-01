--  Given generated regression rows, when native Ada fits run, every field replays.
with Ada.Strings.Unbounded;      use Ada.Strings.Unbounded;
with Ada.Text_IO;
with Fixture_Reader;             use Fixture_Reader;
with Ricemath_Descriptive_Stats; use Ricemath_Descriptive_Stats;
with Ricemath_Descriptive_Stats.Regression;

procedure Check_Regression with SPARK_Mode => Off is
   package R is new Ricemath_Descriptive_Stats.Regression (Long_Float);
   use R;
   use type R.Vector;
   function Item
     (Text : String; Sep : Character; Index : Positive) return String
   is
      First : Positive := Text'First;
      N     : Positive := 1;
   begin
      for I in Text'Range loop
         if Text (I) = Sep then
            if N = Index then
               return Text (First .. I - 1);
            end if;
            N := N + 1;
            First := I + 1;
         end if;
      end loop;
      return Text (First .. Text'Last);
   end Item;
   function List (Text : String) return Vector is
      Buffer : Vector (1 .. Text'Length + 1);
      Count  : Natural := 0;
   begin
      if Text = "-" then
         return Buffer (1 .. 0);
      end if;
      for I in Text'Range loop
         if Text (I) = ',' then
            Count := Count + 1;
         end if;
      end loop;
      Count := Count + 1;
      for I in 1 .. Count loop
         Buffer (I) := Parse (Item (Text, ',', I)).Value;
      end loop;
      return Buffer (1 .. Count);
   end List;
   Rows   : constant Read_Result := Read ("tests/data/regression.tsv");
   Counts : array (1 .. 9) of Natural := [others => 0];
begin
   for Row of Rows.Data.Rows loop
      declare
         function F (I : Positive) return String
         is (To_String (Row (I)));
         Kind      : constant String := F (1);
         X         : constant Vector := List (F (2));
         Y         : constant Vector := List (F (3));
         Fit       : Linear_Result;
         Robust    : Theil_Sen_Result;
         Band      : Band_Result;
         Summary   : Fit_Summary;
         Coeff, Se : Vector (1 .. 32) := [others => 0.0];
         Work      : Vector (1 .. 10000) := [others => 0.0];
         E         : Error;
         Active    : Boolean := True;
         Which     : Positive := 1;
         function Value (Name : String) return Long_Float is
         begin
            if Which = 8 then
               if Name = "slope" then
                  return Robust.Slope;
               elsif Name = "intercept" then
                  return Robust.Intercept;
               elsif Name = "slope_lower" then
                  return Robust.Slope_Lower;
               else
                  return Robust.Slope_Upper;
               end if;
            elsif Name = "slope" then
               return Fit.Slope;
            elsif Name = "intercept" then
               return Fit.Intercept;
            elsif Name = "slope_se" then
               return Fit.Slope_Se;
            elsif Name = "intercept_se" then
               return Fit.Intercept_Se;
            elsif Name = "covariance" then
               return Fit.Covariance;
            elsif Name = "t_slope" then
               return Fit.T_Slope;
            elsif Name = "p_slope" then
               return Fit.P_Slope;
            elsif Name = "estimate" then
               return Band.Estimate;
            elsif Name = "conf_lower" then
               return Band.Conf_Lower;
            elsif Name = "conf_upper" then
               return Band.Conf_Upper;
            elsif Name = "pred_lower" then
               return Band.Pred_Lower;
            elsif Name = "pred_upper" then
               return Band.Pred_Upper;
            elsif Name = "r_squared" then
               return
                 (if Which >= 5 then Summary.R_Squared else Fit.R_Squared);
            elsif Name = "residual_sd" then
               return
                 (if Which >= 5 then Summary.Residual_Sd else Fit.Residual_Sd);
            elsif Name = "df" then
               return (if Which >= 5 then Summary.Df else Fit.Df);
            elsif Name (Name'First) = 'c' then
               return
                 Coeff
                   (Natural'Value (Name (Name'First + 1 .. Name'Last)) + 1);
            elsif Name (Name'First .. Name'First + 1) = "se" then
               return
                 Se (Natural'Value (Name (Name'First + 2 .. Name'Last)) + 1);
            else
               raise Program_Error with "unknown output " & Name;
            end if;
         end Value;
      begin
         if Kind = "theil_sen" then
            Which := 8;
            Robust := Theil_Sen (X, Y, Parse (F (4)).Value, Work);
            E := Robust.Fault;
         elsif Kind = "theil_sen_work_len" then
            Which := 9;
            pragma
              Assert
                (Long_Float (Theil_Sen_Work_Len (Natural'Value (F (4))))
                   = Parse (Item (F (6), ':', 2)).Value);
         elsif Kind = "linear_fit" then
            Fit := Linear_Fit (X, Y);
            E := Fit.Fault;
         elsif Kind = "linear_fit_weighted" then
            Which := 2;
            Fit := Linear_Fit_Weighted (X, Y, List (F (4)));
            E := Fit.Fault;
         elsif Kind = "linear_fit_origin" then
            Which := 3;
            Fit := Linear_Fit_Origin (X, Y);
            E := Fit.Fault;
         elsif Kind = "linear_band" then
            Which := 4;
            declare
               A : constant Vector := List (F (4));
            begin
               Band := Linear_Band (X, Y, A (1), A (2));
               E := Band.Fault;
            end;
         elsif Kind = "poly_fit" then
            Which := 5;
            declare
               A : constant Vector := List (F (4));
            begin
               Poly_Fit
                 (X, Y, Natural (A (1)), A (2), Coeff, Se, Work, Summary);
               E := Summary.Fault;
            end;
         elsif Kind = "multi_fit" then
            Which := 6;
            Multi_Fit
              (List (Item (F (4), '|', 2)),
               Y,
               Natural'Value (Item (F (4), '|', 1)),
               Coeff,
               Se,
               Work,
               Summary);
            E := Summary.Fault;
         elsif Kind = "fit_work_len" then
            Which := 7;
            declare
               A    : constant Vector := List (F (4));
               Want : constant Long_Float :=
                 Parse (Item (F (6), ':', 2)).Value;
            begin
               pragma
                 Assert
                   (Long_Float
                      (Fit_Work_Len (Natural (A (1)), Natural (A (2))))
                      = Want);
            end;
         else
            Active := False;
         end if;
         if Active then
            Counts (Which) := Counts (Which) + 1;
            if F (5) /= "-" then
               pragma Assert (E.Kind /= Ok, Kind & " accepted " & F (5));
               if E.Kind = Invalid_Input then
                  pragma
                    Assert
                      (Image (E.Name) = Item (F (5), ':', 2),
                       Kind
                         & " argument "
                         & Image (E.Name)
                         & " expected "
                         & F (5));
               end if;
            elsif Which /= 7 and Which /= 9 then
               pragma Assert (E.Kind = Ok, Kind & " " & Display (E));
               declare
                  Outputs : constant String := F (6);
                  Count   : Positive := 1;
               begin
                  for C of Outputs loop
                     if C = ';' then
                        Count := Count + 1;
                     end if;
                  end loop;
                  for I in 1 .. Count loop
                     declare
                        Entry_Text : constant String := Item (Outputs, ';', I);
                        Name       : constant String :=
                          Item (Entry_Text, ':', 1);
                        Want       : constant Long_Float :=
                          Parse (Item (Entry_Text, ':', 2)).Value;
                        Scale      : constant Long_Float :=
                          Parse (Item (Entry_Text, ':', 3)).Value;
                        K          : constant Long_Float :=
                          Parse (Item (Entry_Text, ':', 4)).Value;
                     begin
                        pragma
                          Assert
                            (Same_Or_Within
                               (Value (Name),
                                Want,
                                Scale,
                                K,
                                Long_Float'Model_Epsilon),
                             Kind
                               & " "
                               & Name
                               & Value (Name)'Image
                               & Want'Image);
                     end;
                  end loop;
               end;
            end if;
         end if;
      end;
   end loop;
   for N of Counts loop
      pragma Assert (N > 0);
   end loop;
   pragma Assert (Fit_Work_Len (Natural'Last, Natural'Last) = Natural'Last);
   pragma Assert (Theil_Sen_Work_Len (Natural'Last) = Natural'Last);
   declare
      Work   : Vector (7 .. 7) := [others => 0.0];
      Robust : constant Theil_Sen_Result :=
        Theil_Sen ([1.0, 2.0], [3.0, 4.0], 0.9, Work);
   begin
      pragma Assert (Robust.Fault.Kind = Invalid_Input);
      pragma Assert (Image (Robust.Fault.Name) = "work");
   end;
   declare
      Coeff, Se : Vector (5 .. 6) := [others => 7.0];
      Work      : Vector (1 .. 1) := [others => 9.0];
      Summary   : Fit_Summary;
   begin
      Multi_Fit
        ([1.0, 1.0, 1.0], [1.0, 2.0, 3.0], 1, Coeff, Se, Work, Summary);
      pragma Assert (Summary.Fault.Kind = Invalid_Input);
      pragma Assert (Coeff = [7.0, 7.0] and Se = [7.0, 7.0]);
      Multi_Fit ([1.0], [1.0, 2.0], Natural'Last, Coeff, Se, Work, Summary);
      pragma Assert (Summary.Fault.Kind = Invalid_Input);
      Poly_Fit
        ([1.0, 2.0], [1.0, 2.0], Natural'Last, 0.0, Coeff, Se, Work, Summary);
      pragma Assert (Summary.Fault.Kind = Invalid_Input);
   end;
   Ada.Text_IO.Put_Line ("Ada regression replay passed");
end Check_Regression;
