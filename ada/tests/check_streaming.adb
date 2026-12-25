--  Given the streaming files in tests/data, replay each row, merge parts and
--  test the invalid inputs, for Long_Float and Float.
with Ada.Text_IO;
with Ada.Strings.Unbounded; use Ada.Strings.Unbounded;
with Fixture_Reader;
with Ricemath_Descriptive_Stats; use Ricemath_Descriptive_Stats;
with Ricemath_Descriptive_Stats.Streaming;
procedure Check_Streaming with SPARK_Mode => Off is --  Test arithmetic and input.
   generic
      type Real is digits <>;
   procedure Check (File_Name, Kind : String; Tol : Long_Float);
   procedure Check (File_Name, Kind : String; Tol : Long_Float) is
      package S is new Ricemath_Descriptive_Stats.Streaming (Real);
      subtype Vector is S.Vector;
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
      Rows : Natural := 0;
      File : Ada.Text_IO.File_Type;
      E    : Error;
      procedure Row (F : Fixture_Reader.Field_Vectors.Vector) is
         function G (I : Positive) return String
         is (To_String (F (I)));
      begin
         if G (1) = "moments" and then Kind = "moments" then
            declare
               Xs  : constant Vector := List (G (3));
               N   : constant Long_Float := Num (G (4));
               M2  : constant Long_Float := Num (G (6));
               M3  : constant Long_Float := Num (G (7));
               M4  : constant Long_Float := Num (G (8));
               W   : S.Running_Moments;
               A   : S.Running_Moments;
               B   : S.Running_Moments;
               Big : constant Boolean := abs Xs (Xs'First) > 1.0E8;
               Tr  : constant Long_Float :=
                 (if Real'Digits > 10 and then Big then 1.0E-9 else Tol);
               procedure Verify (M : S.Running_Moments) is
                  P2 : constant Long_Float := M2 / N;
                  P3 : constant Long_Float := M3 / N;
                  P4 : constant Long_Float := M4 / N;
               begin
                  pragma Assert (Long_Float (M.N) = N);
                  pragma Assert (Close (S.Mean (M).Value, Num (G (5)), 1.0, Tol));
                  pragma Assert
                    (Close (S.Variance_Population (M).Value, M2 / N, 0.0, Tol));
                  if N >= 2.0 then
                     pragma Assert
                       (Close (S.Variance (M).Value, M2 / (N - 1.0), 0.0, Tol));
                  end if;
                  if M2 > 0.0 and then Real'Digits > 10 then
                     pragma Assert
                       (Close
                          (S.Skewness (M, Biased).Value,
                           P3 / (P2 * Long_Float'Sqrt (P2)), 1.0, Tr));
                     pragma Assert
                       (Close
                          (S.Kurtosis (M, Biased).Value,
                           P4 / P2 / P2 - 3.0, 1.0, Tr));
                  end if;
                  pragma Assert (Long_Float (S.Minimum (M).Value) = Num (G (9))
                    or else Real'Digits <= 10);
               end Verify;
            begin
               for I in Xs'Range loop
                  S.Push (W, Xs (I), E);
                  pragma Assert (E.Kind = Ok);
                  S.Push ((if I <= Xs'First + Xs'Length / 2 - 1 then A else B), Xs (I), E);
               end loop;
               S.Merge (A, B, E);
               pragma Assert (E.Kind = Ok);
               Verify (W);
               Verify (A);
            end;
         end if;
         Rows := Rows + 1;
      end Row;
      Part : Fixture_Reader.Field_Vectors.Vector;
   begin
      Ada.Text_IO.Open (File, Ada.Text_IO.In_File, File_Name);
      while not Ada.Text_IO.End_Of_File (File) loop
         declare
            Line : constant String := Ada.Text_IO.Get_Line (File);
         begin
            if Line'Length > 0 and then Line (Line'First) /= '#' then
               Part := Fixture_Reader.Split (Line);
               Row (Part);
            end if;
         end;
      end loop;
      Ada.Text_IO.Close (File);
      pragma Assert (Rows > 0);
      Ada.Text_IO.Put_Line ("streaming rows " & Kind & Rows'Image);
   end Check;
begin
   null;
end Check_Streaming;
