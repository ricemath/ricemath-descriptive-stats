--  Given the streaming files in tests/data, replay each row, merge two parts
--  and test the invalid inputs, for Long_Float and Float.
with Ada.Numerics.Long_Elementary_Functions;
use Ada.Numerics.Long_Elementary_Functions;
with Ada.Text_IO;
with Ada.Strings.Unbounded;                  use Ada.Strings.Unbounded;
with Fixture_Reader;
with Ricemath_Descriptive_Stats;             use Ricemath_Descriptive_Stats;
with Ricemath_Descriptive_Stats.Float_Ops;
with Ricemath_Descriptive_Stats.Streaming;

procedure Check_Streaming with SPARK_Mode => Off is
   --  Test arithmetic and input.
   generic
      type Real is digits <>;
   procedure Check (File_Name : String; Tol : Long_Float);
   procedure Check (File_Name : String; Tol : Long_Float) is
      package S is new Ricemath_Descriptive_Stats.Streaming (Real);
      package Ops is new Ricemath_Descriptive_Stats.Float_Ops (Real);
      subtype Vector is S.Vector;
      Wide   : constant Boolean := Real'Digits > 10;
      function Num (Field : String) return Long_Float
      is (Fixture_Reader.Parse (Field).Value);
      --  Comma list of numbers.
      function List (Field : String) return Vector is
         Buffer : Vector (1 .. Field'Length + 1);
         N      : Natural := 0;
         From   : Positive := Field'First;
      begin
         for I in Field'First .. Field'Last + 1 loop
            if I > Field'Last or else Field (I) = ',' then
               N := N + 1;
               Buffer (N) := Real (Num (Field (From .. I - 1)));
               From := I + 1;
            end if;
         end loop;
         return Buffer (1 .. N);
      end List;
      --  |a - b| <= tol * max (|b|, floor)
      function Close (A : Real; B, Floor, T : Long_Float) return Boolean
      is (abs (Long_Float (A) - B) <= T * Long_Float'Max (abs B, Floor));
      Counts : array (1 .. 4) of Natural := [others => 0];
      File   : Ada.Text_IO.File_Type;
      E      : Error;

      procedure Moments (F : Fixture_Reader.Field_Vectors.Vector) is
         function G (I : Positive) return String
         is (To_String (F (I)));
         Xs      : constant Vector := List (G (3));
         N       : constant Long_Float := Num (G (4));
         M2      : constant Long_Float := Num (G (6));
         M3      : constant Long_Float := Num (G (7));
         M4      : constant Long_Float := Num (G (8));
         P2      : constant Long_Float := M2 / N;
         P3      : constant Long_Float := M3 / N;
         P4      : constant Long_Float := M4 / N;
         Big     : constant Boolean := abs Xs (Xs'First) > 1.0E8;
         Tr      : constant Long_Float :=
           (if Wide and then Big then 1.0E-9 else Tol);
         W, A, B : S.Running_Moments;
         procedure Verify (M : S.Running_Moments; Tag : String) is
         begin
            pragma Assert (Long_Float (S.Size (M)) = N, Tag);
            pragma
              Assert (Close (S.Mean (M).Value, Num (G (5)), 1.0, Tol), Tag);
            pragma
              Assert
                (Close (S.Variance_Population (M).Value, P2, 0.0, Tol), Tag);
            if N >= 2.0 then
               pragma
                 Assert
                   (Close (S.Variance (M).Value, M2 / (N - 1.0), 0.0, Tol),
                    Tag);
            end if;
            if N >= 2.0 then
               pragma
                 Assert
                   (Close
                      (S.Standard_Deviation (M).Value,
                       Sqrt (M2 / (N - 1.0)),
                       1.0,
                       Tol));
               pragma
                 Assert
                   (Close
                      (S.Standard_Error (M).Value,
                       Sqrt (M2 / (N - 1.0) / N),
                       1.0,
                       Tol));
            end if;
            if M2 > 0.0 then
               pragma
                 Assert
                   (Close
                      (S.Skewness (M, Biased).Value,
                       P3 / (P2 * Sqrt (P2)),
                       1.0,
                       Tr),
                    Tag);
               pragma
                 Assert
                   (Close
                      (S.Kurtosis (M, Biased).Value,
                       P4 / P2 / P2 - 3.0,
                       1.0,
                       Tr),
                    Tag);
            end if;
            pragma Assert (Close (S.Minimum (M).Value, Num (G (9)), 1.0, Tol));
            pragma
              Assert (Close (S.Maximum (M).Value, Num (G (10)), 1.0, Tol));
         end Verify;
      begin
         for I in Xs'Range loop
            S.Push (W, Xs (I), E);
            pragma Assert (E.Kind = Ok);
            if I - Xs'First < Xs'Length / 2 then
               S.Push (A, Xs (I), E);
            else
               S.Push (B, Xs (I), E);
            end if;
         end loop;
         S.Merge (A, B, E);
         pragma Assert (E.Kind = Ok);
         S.Reset (W);
         pragma Assert (S.Size (W) = 0);
         S.Push_Slice (W, Xs, E);
         pragma Assert (E.Kind = Ok);
         Verify (W, "slice " & G (2));
         Verify (A, "merge " & G (2));
         Counts (1) := Counts (1) + 1;
      end Moments;

      procedure Weighted (F : Fixture_Reader.Field_Vectors.Vector) is
         function G (I : Positive) return String
         is (To_String (F (I)));
         Xs      : constant Vector := List (G (3));
         Ws      : constant Vector := List (G (4));
         Sw      : constant Long_Float := Num (G (5));
         M2      : constant Long_Float := Num (G (7));
         W, A, B : S.Running_Weighted;
         Both    : array (1 .. 2) of S.Running_Weighted;
      begin
         for I in Xs'Range loop
            S.Push (W, Xs (I), Ws (I), E);
            pragma Assert (E.Kind = Ok);
            if I - Xs'First < Xs'Length / 2 then
               S.Push (A, Xs (I), Ws (I), E);
            else
               S.Push (B, Xs (I), Ws (I), E);
            end if;
         end loop;
         S.Merge (A, B, E);
         pragma Assert (E.Kind = Ok);
         S.Reset (W);
         pragma Assert (S.Size (W) = 0);
         S.Push_Slice (W, Xs, Ws, E);
         pragma Assert (E.Kind = Ok);
         pragma Assert (S.Size (W) = S.Count (Xs'Length));
         Both := [W, A];
         pragma Assert (Close (S.Sum_Of_Weights (W), Sw, 0.0, Tol));
         for M of Both loop
            pragma Assert (Close (S.Mean (M).Value, Num (G (6)), 0.0, Tol));
            pragma Assert (Close (S.Variance (M).Value, M2 / Sw, 0.0, Tol));
         end loop;
         Counts (2) := Counts (2) + 1;
      end Weighted;

      procedure Covariance (F : Fixture_Reader.Field_Vectors.Vector) is
         function G (I : Positive) return String
         is (To_String (F (I)));
         Xs      : constant Vector := List (G (3));
         Ys      : constant Vector := List (G (4));
         N       : constant Long_Float := Long_Float (Xs'Length);
         Sxx     : constant Long_Float := Num (G (7));
         Syy     : constant Long_Float := Num (G (8));
         Sxy     : constant Long_Float := Num (G (9));
         W, A, B : S.Running_Covariance;
         Both    : array (1 .. 2) of S.Running_Covariance;
      begin
         for I in Xs'Range loop
            S.Push (W, Xs (I), Ys (I), E);
            pragma Assert (E.Kind = Ok);
            if I - Xs'First < Xs'Length / 2 then
               S.Push (A, Xs (I), Ys (I), E);
            else
               S.Push (B, Xs (I), Ys (I), E);
            end if;
         end loop;
         S.Merge (A, B, E);
         pragma Assert (E.Kind = Ok);
         S.Reset (W);
         pragma Assert (S.Size (W) = 0);
         S.Push_Slice (W, Xs, Ys, E);
         pragma Assert (E.Kind = Ok and then Long_Float (S.Size (W)) = N);
         Both := [W, A];
         for M of Both loop
            pragma
              Assert
                (Close (S.Covariance (M).Value, Sxy / (N - 1.0), 0.0, Tol));
            pragma
              Assert
                (Close
                   (S.Correlation (M).Value,
                    Sxy / (Sqrt (Sxx) * Sqrt (Syy)),
                    0.0,
                    Tol));
            pragma Assert (Close (S.Slope (M).Value, Sxy / Sxx, 0.0, Tol));
            pragma
              Assert
                (Close
                   (S.Intercept (M).Value,
                    Num (G (6)) - Sxy / Sxx * Num (G (5)),
                    1.0,
                    1.0E-10));
         end loop;
         Counts (3) := Counts (3) + 1;
      end Covariance;

      procedure Exponential (F : Fixture_Reader.Field_Vectors.Vector) is
         function G (I : Positive) return String
         is (To_String (F (I)));
         Xs : constant Vector := List (G (4));
         M  : S.Exponential_Moments;
         V  : constant Long_Float := Num (G (6));
      begin
         S.Create (M, Real (Num (G (3))), E);
         pragma Assert (E.Kind = Ok);
         for X of Xs loop
            S.Push (M, X, E);
         end loop;
         pragma Assert (Close (S.Mean (M).Value, Num (G (5)), 1.0, Tol));
         pragma
           Assert
             (abs (Long_Float (S.Variance (M).Value) - V)
                <= Tol * Long_Float'Max (V, 1.0E-3));
         pragma Assert (S.Size (M) = S.Count (Xs'Length));
         pragma
           Assert (Close (S.Standard_Deviation (M).Value, Sqrt (V), 1.0, Tol));
         S.Reset (M);
         S.Push_Slice (M, Xs, E);
         pragma Assert (E.Kind = Ok);
         pragma Assert (Close (S.Mean (M).Value, Num (G (5)), 1.0, Tol));
         pragma Assert (Close (S.Variance (M).Value, V, 1.0, Tol));
         Counts (4) := Counts (4) + 1;
      end Exponential;

      procedure Invalid_Inputs is
         M   : S.Running_Moments;
         C   : S.Running_Covariance;
         W   : S.Running_Weighted;
         X   : S.Exponential_Moments;
         NaN : constant Real := Ops.NaN;
         R   : S.Result;
      begin
         S.Push (M, 1.0, E);
         S.Push (M, NaN, E);
         pragma Assert (E.Kind = Invalid_Input and then Image (E.Name) = "x");
         S.Push_Slice (M, [2.0, NaN], E);
         pragma Assert (E.Kind = Invalid_Input and then S.Size (M) = 1);
         R := S.Variance (M);
         pragma Assert (R.Fault.Kind = Invalid_Input);
         S.Push (C, 1.0, 2.0, E);
         S.Push (C, 1.0, 3.0, E);
         R := S.Slope (C);
         pragma Assert (R.Fault.Kind = No_Value);
         S.Push (C, 1.0, NaN, E);
         pragma Assert (Image (E.Name) = "y");
         S.Push (W, 1.0, 0.0, E);
         pragma Assert (E.Kind = Invalid_Input and then Image (E.Name) = "w");
         S.Reset (W);
         S.Push_Slice (W, [1.0, 2.0], [1.0], E);
         pragma Assert (E.Kind = Invalid_Input and then S.Size (W) = 0);
         S.Push_Slice (W, [1.0, 2.0], [1.0, 0.0], E);
         pragma Assert (E.Kind = Invalid_Input and then S.Size (W) = 1);
         S.Create (X, 0.0, E);
         pragma
           Assert (E.Kind = Invalid_Input and then Image (E.Name) = "alpha");
         S.Create (X, 1.5, E);
         pragma Assert (E.Kind = Invalid_Input);
         S.Reset (C);
         S.Push_Slice (C, [1.0, 2.0], [3.0, NaN], E);
         pragma Assert (E.Kind = Invalid_Input and then S.Size (C) = 0);
         S.Push_Slice (C, [1.0], [1.0, 2.0], E);
         pragma Assert (E.Kind = Invalid_Input and then S.Size (C) = 0);
         S.Create (X, 0.5, E);
         pragma Assert (E.Kind = Ok);
         S.Push_Slice (X, [1.0, NaN], E);
         pragma Assert (E.Kind = Invalid_Input and then S.Size (X) = 0);
         R := S.Mean (X);
         pragma Assert (R.Fault.Kind = Invalid_Input);
         M := (others => <>);
         S.Push_Slice (M, [5.0, 5.0, 5.0, 5.0], E);
         R := S.Skewness (M, Biased);
         pragma Assert (R.Fault.Kind = No_Value);
         S.Reset (M);
         pragma Assert (S.Size (M) = 0);
         S.Push_Slice (M, [1.0, 2.0, 4.0], E);
         pragma Assert (Close (S.Mean (M).Value, 7.0 / 3.0, 1.0, Tol));
         pragma Assert (Close (S.Variance (M).Value, 7.0 / 3.0, 1.0, Tol));
      end Invalid_Inputs;
   begin
      Ada.Text_IO.Open (File, Ada.Text_IO.In_File, File_Name);
      while not Ada.Text_IO.End_Of_File (File) loop
         declare
            Line : constant String := Ada.Text_IO.Get_Line (File);
         begin
            if Line'Length > 0 and then Line (Line'First) /= '#' then
               declare
                  F    : constant Fixture_Reader.Field_Vectors.Vector :=
                    Fixture_Reader.Split (Line);
                  Kind : constant String := To_String (F (1));
               begin
                  if Kind = "moments" then
                     Moments (F);
                  elsif Kind = "weighted" and then Wide then
                     Weighted (F);
                  elsif Kind = "cov" and then Wide then
                     Covariance (F);
                  elsif Kind = "ewm" and then Wide then
                     Exponential (F);
                  end if;
               end;
            end if;
         end;
      end loop;
      Ada.Text_IO.Close (File);
      Invalid_Inputs;
      pragma Assert (Counts (1) > 0);
      pragma
        Assert
          (not Wide
             or else (Counts (2) > 0 and Counts (3) > 0 and Counts (4) > 0));
      Ada.Text_IO.Put_Line
        ("streaming rows"
         & Counts (1)'Image
         & Counts (2)'Image
         & Counts (3)'Image
         & Counts (4)'Image);
   end Check;
   procedure Check64 is new Check (Long_Float);
   procedure Check32 is new Check (Float);
begin
   Check64 ("tests/data/streaming.tsv", 1.0E-12);
   Check32 ("tests/data/streaming_f32.tsv", 1.0E-4);
   Ada.Text_IO.Put_Line ("Ada streaming fixtures and invalid inputs passed");
end Check_Streaming;
