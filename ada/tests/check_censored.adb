--  Given the censored fixtures, replay every row and check errors and identities.
with Ada.Text_IO;
with Ada.Strings.Unbounded; use Ada.Strings.Unbounded;
with Fixture_Reader; use Fixture_Reader;
with Ricemath_Descriptive_Stats; use Ricemath_Descriptive_Stats;
with Ricemath_Descriptive_Stats.Censored;
with Ricemath_Descriptive_Stats.Float_Ops;

procedure Check_Censored with SPARK_Mode => Off is  --  Test arithmetic and input.
   package C is new Ricemath_Descriptive_Stats.Censored (Long_Float);
   package CF is new Ricemath_Descriptive_Stats.Censored (Float);
   use C;
   package Ops is new Ricemath_Descriptive_Stats.Float_Ops (Long_Float);
   Rows : constant Read_Result := Read ("tests/fixtures/censored.tsv");
   Tolerance : constant Long_Float := 1.0E-13;

   function S (Row : Field_Vectors.Vector; I : Positive) return String
   is (To_String (Row (I)));

   procedure Close (A, B, Tol : Long_Float; Label : String) is
   begin
      pragma Assert (abs (A - B) <= Tol * (1.0 + abs B), Label & Long_Float'Image (A) & Long_Float'Image (B));
   end Close;

   type Parsed (N : Natural) is record
      V : Vector (1 .. N);
      D : Flags (1 .. N);
   end record;

   --  "v:f,v:f" with f = 1 for a detected value; empty text is no data.
   function Parse_Data (Text : String) return Parsed is
      Count : Natural := (if Text = "" then 0 else 1);
   begin
      for Ch of Text loop
         if Ch = ',' then Count := Count + 1; end if;
      end loop;
      declare
         R : Parsed (Count);
         K : Natural := 0;
         Start : Positive := Text'First;
      begin
         for I in Text'First .. Text'Last + 1 loop
            if I > Text'Last or else Text (I) = ',' then
               declare
                  Item : constant String := Text (Start .. I - 1);
                  Colon : Natural := 0;
               begin
                  for J in Item'Range loop
                     if Item (J) = ':' then Colon := J; end if;
                  end loop;
                  K := K + 1;
                  R.V (K) := Parse (Item (Item'First .. Colon - 1)).Value;
                  R.D (K) := Item (Colon + 1 .. Item'Last) = "1";
               end;
               Start := I + 1;
            end if;
         end loop;
         return R;
      end;
   end Parse_Data;

   function Kind_Of (Text : String) return Censoring
   is (if Text'Length >= 4 and then Text (Text'First .. Text'First + 3) = "left"
       then Left else Right);

   function Bar (Text : String) return Positive is
   begin
      for I in Text'Range loop
         if Text (I) = '|' then return I; end if;
      end loop;
      return Text'Last;
   end Bar;

   --  The value of a named field of the same case and options.
   function Field (Kind, Case_Name, Options, Name : String) return Long_Float is
   begin
      for Row of Rows.Data.Rows loop
         if S (Row, 1) = Kind and then S (Row, 2) = Case_Name
           and then S (Row, 3) = Options and then S (Row, 6) = Name
         then
            return Parse (S (Row, 7)).Value;
         end if;
      end loop;
      raise Program_Error with "missing field " & Name;
   end Field;

   Km_Cases, Iv_Rows, Lr_Cases, Gk_Cases : Natural := 0;

   procedure Km_Case (Row : Field_Vectors.Vector) is
      Case_Name : constant String := S (Row, 2);
      Options   : constant String := S (Row, 3);
      P : constant Parsed := Parse_Data (S (Row, 4));
      Kind : constant Censoring := Kind_Of (Options);
      Order : Order_Array (1 .. P.N);
      OV, OC, OA : Vector (1 .. P.N);
      R : constant Step_Result := Kaplan_Meier (P.V, P.D, Kind, Order, OV, OC, OA);
      M : Mean_Result;
      function F (Name : String) return Long_Float is (Field ("km", Case_Name, Options, Name));
   begin
      Km_Cases := Km_Cases + 1;
      pragma Assert (R.Fault.Kind = Ok);
      for J in 0 .. R.Steps - 1 loop
         declare
            Image : constant String := Natural'Image (J);
            Tag : constant String := "[" & Image (2 .. Image'Last) & "]";
         begin
            Close (OV (J + 1), F ("value" & Tag), 0.0, Case_Name & "value");
            Close (OC (J + 1), F ("cdf" & Tag), Tolerance, Case_Name & "cdf");
            Close (OA (J + 1), F ("var" & Tag), Tolerance, Case_Name & "var");
         end;
      end loop;
      Close (R.Below_First, F ("below"), Tolerance, "below");
      Close (R.Below_First_Variance, F ("below_var"), Tolerance, "below_var");
      M := Kaplan_Meier_Mean (P.V, P.D, Kind, Order);
      pragma Assert (M.Fault.Kind = Ok);
      Close (M.Mean, F ("mean"), Tolerance, "mean");
      Close (M.Variance, F ("mean_var"), Tolerance, "mean_var");
      pragma Assert (M.Restricted = (F ("restricted") > 0.5));
      --  The step function reads back its own steps.
      for J in 1 .. R.Steps loop
         declare
            At_Step : constant Value_Result :=
              Kaplan_Meier_At (OV (J), OV (1 .. R.Steps), OC (1 .. R.Steps), R.Below_First);
         begin
            pragma Assert (At_Step.Fault.Kind = Ok and then At_Step.Value = OC (J));
         end;
      end loop;
   end Km_Case;

   procedure Iv_Row (Row : Field_Vectors.Vector) is
      Options : constant String := S (Row, 3);
      B : constant Positive := Bar (Options);
      Cdf : constant Long_Float := Parse (S (Row, 4)).Value;
      Var : constant Long_Float := Parse (S (Row, 5)).Value;
      R : constant Interval_Result :=
        Kaplan_Meier_Interval (Cdf, Var, Kind_Of (Options (Options'First .. B - 1)),
                               Parse (Options (B + 1 .. Options'Last)).Value);
      Want : constant Long_Float := Parse (S (Row, 7)).Value;
   begin
      Iv_Rows := Iv_Rows + 1;
      pragma Assert (R.Fault.Kind = Ok);
      Close ((if S (Row, 6) = "low" then R.Low else R.High), Want, 1.0E-12, "interval");
      pragma Assert (0.0 < R.Low and then R.Low < Cdf and then Cdf < R.High and then R.High < 1.0);
   end Iv_Row;

   procedure Lr_Case (Row : Field_Vectors.Vector) is
      Case_Name : constant String := S (Row, 2);
      Options : constant String := S (Row, 3);
      B : constant Positive := Bar (Options);
      X : constant Parsed := Parse_Data (S (Row, 4));
      Y : constant Parsed := Parse_Data (S (Row, 5));
      Kind : constant Censoring := Kind_Of (Options (Options'First .. B - 1));
      How : constant Weight :=
        (if Options (B + 1 .. Options'Last) = "gehan" then Gehan else Logrank);
      Order : Order_Array (1 .. X.N + Y.N);
      function F (Name : String) return Long_Float is (Field ("lr", Case_Name, Options, Name));
      function Run (Alt : Alternative) return Logrank_Result is
        (Logrank_Test (X.V, Y.V, X.D, Y.D, Kind, How, Alt, Order));
      T : constant Logrank_Result := Run (Two_Sided);
      Swap : constant Logrank_Result := Logrank_Test (Y.V, X.V, Y.D, X.D, Kind, How, Two_Sided, Order);
   begin
      Lr_Cases := Lr_Cases + 1;
      pragma Assert (T.Fault.Kind = Ok);
      Close (T.Score, F ("score"), Tolerance, "score");
      Close (T.Variance, F ("variance"), Tolerance, "variance");
      Close (T.Statistic, F ("statistic"), Tolerance, "statistic");
      Close (T.P_Value, F ("p_two"), 1.0E-12, "p_two");
      Close (Run (Less).P_Value, F ("p_less"), 1.0E-12, "p_less");
      Close (Run (Greater).P_Value, F ("p_greater"), 1.0E-12, "p_greater");
      Close (Swap.Score, -T.Score, Tolerance, "swap score");
      Close (Swap.Variance, T.Variance, Tolerance, "swap variance");
   end Lr_Case;

   procedure Gk_Case (Row : Field_Vectors.Vector) is
      Case_Name : constant String := S (Row, 2);
      Options : constant String := S (Row, 3);
      B : constant Positive := Bar (Options);
      X : constant Parsed := Parse_Data (S (Row, 4));
      Y : constant Parsed := Parse_Data (S (Row, 5));
      XK : constant Censoring := Kind_Of (Options (Options'First .. B - 1));
      YK : constant Censoring := Kind_Of (Options (B + 1 .. Options'Last));
      function F (Name : String) return Long_Float is (Field ("gk", Case_Name, Options, Name));
      function Run (Alt : Alternative) return Kendall_Result is
        (Generalized_Kendall (X.V, Y.V, X.D, Y.D, XK, YK, Alt));
      T : constant Kendall_Result := Run (Two_Sided);
      Swap : constant Kendall_Result :=
        Generalized_Kendall (Y.V, X.V, Y.D, X.D, YK, XK, Two_Sided);
   begin
      Gk_Cases := Gk_Cases + 1;
      pragma Assert (T.Fault.Kind = Ok);
      Close (T.Score, F ("score"), Tolerance, "score");
      Close (T.Variance, F ("variance"), Tolerance, "variance");
      Close (T.Tau, F ("tau"), Tolerance, "tau");
      Close (T.Statistic, F ("statistic"), Tolerance, "statistic");
      Close (T.P_Value, F ("p_two"), 1.0E-12, "p_two");
      Close (Run (Less).P_Value, F ("p_less"), 1.0E-12, "p_less");
      Close (Run (Greater).P_Value, F ("p_greater"), 1.0E-12, "p_greater");
      Close (Swap.Score, T.Score, 0.0, "swap score");
   end Gk_Case;

   --  Given invalid input, each function names the argument as the Rust code does.
   procedure Errors is
      V : constant Vector := [1.0, 2.0, 3.0];
      D : constant Flags := [True, True, False];
      Order : Order_Array (1 .. 6);
      O2 : Order_Array (1 .. 2);
      Out_V, Out_C, Out_A : Vector (1 .. 3);
      Short : Vector (1 .. 1);
      K : Step_Result;
      Q : Value_Result;
      M : Mean_Result;
      I : Interval_Result;
      L : Logrank_Result;
      G : Kendall_Result;
      function Named (E : Error; Name : String) return Boolean
      is (E.Kind = Invalid_Input and then Image (E.Name) = Name);
   begin
      K := Kaplan_Meier (V (1 .. 0), D (1 .. 0), Right, Order, Out_V, Out_C, Out_A);
      pragma Assert (Named (K.Fault, "values"));
      K := Kaplan_Meier (V, D (1 .. 2), Right, Order, Out_V, Out_C, Out_A);
      pragma Assert (Named (K.Fault, "detected"));
      K := Kaplan_Meier (V, D, Right, O2, Out_V, Out_C, Out_A);
      pragma Assert (Named (K.Fault, "order"));
      K := Kaplan_Meier (V, [False, False, False], Right, Order, Out_V, Out_C, Out_A);
      pragma Assert (K.Fault.Kind = No_Value);
      K := Kaplan_Meier (V, D, Right, Order, Short, Out_C, Out_A);
      pragma Assert (Named (K.Fault, "out_values"));
      K := Kaplan_Meier (V, D, Right, Order, Out_V, Short, Out_A);
      pragma Assert (Named (K.Fault, "out_cdf"));
      K := Kaplan_Meier (V, D, Right, Order, Out_V, Out_C, Short);
      pragma Assert (Named (K.Fault, "out_variance"));
      Q := Kaplan_Meier_At (Ops.Infinity, V, V, 0.0);
      pragma Assert (Named (Q.Fault, "t"));
      Q := Kaplan_Meier_At (1.0, V, V (1 .. 2), 0.0);
      pragma Assert (Named (Q.Fault, "steps_cdf"));
      Q := Kaplan_Meier_At (1.0, V, V, Ops.Infinity);
      pragma Assert (Named (Q.Fault, "below_first"));
      Q := Kaplan_Meier_At (0.5, V, [0.2, 0.5, 0.9], 0.1);
      pragma Assert (Q.Fault.Kind = Ok and then Q.Value = 0.1);
      Q := Kaplan_Meier_Quantile (0.0, V, V, 0.0);
      pragma Assert (Named (Q.Fault, "p"));
      Q := Kaplan_Meier_Quantile (0.4, V, [0.2, 0.5, 0.9], 0.1);
      pragma Assert (Q.Fault.Kind = Ok and then Q.Value = 2.0);
      Q := Kaplan_Meier_Quantile (0.05, V, [0.2, 0.5, 0.9], 0.1);
      pragma Assert (Q.Fault.Kind = No_Value);
      Q := Kaplan_Meier_Quantile (0.95, V, [0.2, 0.5, 0.9], 0.1);
      pragma Assert (Q.Fault.Kind = No_Value);
      M := Kaplan_Meier_Mean (V, D (1 .. 2), Left, Order);
      pragma Assert (Named (M.Fault, "detected"));
      I := Kaplan_Meier_Interval (2.0, 0.1, Right, 0.9);
      pragma Assert (Named (I.Fault, "cdf"));
      I := Kaplan_Meier_Interval (0.5, -1.0, Right, 0.9);
      pragma Assert (Named (I.Fault, "variance"));
      I := Kaplan_Meier_Interval (0.5, 0.1, Right, 1.0);
      pragma Assert (Named (I.Fault, "level"));
      I := Kaplan_Meier_Interval (0.0, 0.1, Left, 0.9);
      pragma Assert (I.Fault.Kind = No_Value);
      L := Logrank_Test (V (1 .. 0), V, D (1 .. 0), D, Right, Logrank, Two_Sided, Order);
      pragma Assert (Named (L.Fault, "x"));
      L := Logrank_Test (V, V, D, D (1 .. 1), Right, Logrank, Two_Sided, Order);
      pragma Assert (Named (L.Fault, "y_detected"));
      L := Logrank_Test (V, V, D, D, Right, Logrank, Two_Sided, O2);
      pragma Assert (Named (L.Fault, "order"));
      G := Generalized_Kendall (V (1 .. 2), V (1 .. 2), D (1 .. 2), D (1 .. 2), Right, Right, Less);
      pragma Assert (Named (G.Fault, "x"));
      G := Generalized_Kendall (V, V (1 .. 3), D, D (1 .. 2), Right, Right, Less);
      pragma Assert (Named (G.Fault, "y_detected"));
   end Errors;

   --  Given single precision, the estimate stays in that type and matches double within its epsilon.
   procedure Single_Precision is
      V : constant CF.Vector := [1.0, 2.0, 2.0, 3.0, 4.0];
      D : constant CF.Flags := [True, True, False, True, False];
      Order : CF.Order_Array (1 .. 5);
      OV, OC, OA : CF.Vector (1 .. 5);
      R : constant CF.Step_Result := CF.Kaplan_Meier (V, D, CF.Right, Order, OV, OC, OA);
   begin
      pragma Assert (R.Fault.Kind = Ok and then R.Steps = 3);
      pragma Assert (abs (OC (1) - 0.2) < 1.0E-6 and then abs (OC (3) - 0.7) < 1.0E-6);
   end Single_Precision;
begin
   pragma Assert (Rows.Status = Read_Ok);
   for Row of Rows.Data.Rows loop
      if S (Row, 1) = "km" and then S (Row, 6) = "below" then Km_Case (Row);
      elsif S (Row, 1) = "iv" then Iv_Row (Row);
      elsif S (Row, 1) = "lr" and then S (Row, 6) = "score" then Lr_Case (Row);
      elsif S (Row, 1) = "gk" and then S (Row, 6) = "score" then Gk_Case (Row);
      end if;
   end loop;
   pragma Assert (Km_Cases > 0 and then Iv_Rows = 48 and then Lr_Cases > 0 and then Gk_Cases > 0);
   Errors;
   Single_Precision;
   Ada.Text_IO.Put_Line ("Ada censored checks passed");
end Check_Censored;
