--  Given order fixtures, replay all rows and Rust properties in both types.
with Ada.Text_IO;
with Ada.Strings.Fixed;
with Ada.Strings.Unbounded; use Ada.Strings.Unbounded;
with Fixture_Reader; use Fixture_Reader;
with Ricemath_Descriptive_Stats; use Ricemath_Descriptive_Stats;
with Ricemath_Descriptive_Stats.Order;

procedure Check_Order with SPARK_Mode => Off is  --  Test arithmetic and file input.
   generic
      type Real is digits <>;
   procedure Check (Suffix : String);
   procedure Check (Suffix : String) is
      package O is new Ricemath_Descriptive_Stats.Order (Real);
      use O;
      use type O.Vector;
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
      procedure Replay is
         Rows : constant Read_Result := Read ("tests/fixtures/values" & Suffix & ".tsv");
         Counts, Errors : array (1 .. 3) of Natural := [others => 0];
      begin
         for Row of Rows.Data.Rows loop
            declare
               function S (I : Positive) return String is (To_String (Row (I)));
               function V (I : Positive) return Long_Float is (Parse (S (I)).Value);
               F : constant String := S (1);
               Which : constant Natural := (if F = "sort_values" then 1 elsif F = "median" then 2
                                            elsif F = "rank" then 3 else 0);
            begin
               if Which /= 0 then
                  declare
                     Slash : constant Positive := Ada.Strings.Fixed.Index (S (2), "/");
                     X : constant Vector := Sample (S (2) (1 .. Slash - 1));
                     --  Distinct lower bounds and a spare tail check positional indexing.
                     Data : Vector (11 .. 10 + X'Length) := X;
                     Work : Positions (21 .. 21 + X'Length) := [others => 99];
                     Out_Data : Vector (31 .. 31 + X'Length) := [others => 99.0];
                     R : Result;
                     E : Error;
                     Got : Real := 0.0;
                  begin
                     Counts (Which) := Counts (Which) + 1;
                     if Which = 1 then Sort_Values (Data, E);
                     elsif Which = 2 then R := Median (Data); E := R.Fault; Got := R.Value;
                     else Rank (Data, Tie_Method'Val (Integer (V (3))), Work, Out_Data, E);
                     end if;
                     pragma Assert (Work (Work'Last) = 99 and Out_Data (Out_Data'Last) = 99.0);
                     if S (8) /= "-" then
                        Errors (Which) := Errors (Which) + 1;
                        pragma Assert (E.Kind = Invalid_Input and then S (8) = "InvalidInput:" & Image (E.Name));
                     else
                        pragma Assert (E.Kind = Ok);
                        if Which /= 2 then
                           declare
                              Index : constant Natural := Natural'Value (S (2) (Slash + 1 .. S (2)'Last));
                           begin
                              Got := (if Which = 1 then Data (Data'First + Index)
                                      else Out_Data (Out_Data'First + Index));
                           end;
                        end if;
                        pragma Assert (Replay_Value (Long_Float (Got), V (9), V (11), V (12),
                          Long_Float (Real'Model_Epsilon), Parse (S (13))), F & " " & S (2));
                     end if;
                  end;
               end if;
            end;
         end loop;
         pragma Assert (Counts = [ (if Suffix = "" then 112 else 108), 15, 265]);
         pragma Assert (Errors = [ (if Suffix = "" then 2 else 3), (if Suffix = "" then 3 else 5), 15]);
      end Replay;
      procedure Properties is
         X : constant Vector := [4.5, -2.0, 7.25, 0.5, 3.0, 3.0];
         D : Vector := X;
         M : constant Result := Median (D);
         Moved : constant Vector := [for V of X => 10.0 + 4.0 * V];
         Reversed : Vector := [for I in X'Range => X (X'Last - I + 1)];
         A, B : Vector (1 .. 6);
         Work : Positions (1 .. 6);
         E : Error;
         Total : Real := 0.0;
      begin
         D := Moved;
         pragma Assert (Median (D).Value = 10.0 + 4.0 * M.Value);
         pragma Assert (Median (Reversed).Value = M.Value);
         Rank (X, Average, Work, A, E); pragma Assert (E.Kind = Ok);
         Rank (Moved, Average, Work, B, E); pragma Assert (E.Kind = Ok and A = B);
         for V of A loop Total := Total + V; end loop;
         pragma Assert (Total = 21.0);
         for Method in Tie_Method loop
            declare
               Data : constant Vector := [3.0, 1.0, 3.0, 2.0, 3.0];
               Out_Data : Vector (1 .. 5);
               Order_Data : Positions (1 .. 5);
               Want : constant Vector := (case Method is
                 when Average => [4.0, 1.0, 4.0, 2.0, 4.0], when Min | Dense => [3.0, 1.0, 3.0, 2.0, 3.0],
                 when Max => [5.0, 1.0, 5.0, 2.0, 5.0], when Ordinal => [3.0, 1.0, 4.0, 2.0, 5.0]);
            begin
               Rank (Data, Method, Order_Data, Out_Data, E);
               pragma Assert (E.Kind = Ok and Out_Data = Want and Order_Data = [1, 3, 0, 2, 4]);
            end;
         end loop;
      end Properties;
      procedure Edges is
         D : Vector := [0.0, -0.0];
         A : Vector (1 .. 2);
         Work : Positions (1 .. 2);
         E : Error;
         Empty : Vector (1 .. 0);
         Huge : Vector := [Real'Last, Real'Last * 0.5];
         One : Vector := [1 => 7.0];
      begin
         Sort_Values (D, E); pragma Assert (E.Kind = Ok);
         pragma Assert (Real'Copy_Sign (1.0, D (1)) = -1.0 and Real'Copy_Sign (1.0, D (2)) = 1.0);
         Rank (D, Average, Work, A, E); pragma Assert (A = [1.5, 1.5] and Work = [0, 1]);
         pragma Assert (Median (Huge).Value = Real'Last * 0.75 and Median (One).Value = 7.0);
         pragma Assert (Median (Empty).Fault.Kind = Invalid_Input);
         Sort_Values (Empty, E); pragma Assert (E.Kind = Ok);
         for Text of Field_Vectors.Vector'(Split ("nan" & ASCII.HT & "inf" & ASCII.HT & "-inf")) loop
            D := [2.0, Real (Parse (To_String (Text)).Value)];
            Sort_Values (D, E);
            pragma Assert (E.Kind = Invalid_Input and D (1) = 2.0);
            pragma Assert (Same_Or_Within (Long_Float (D (2)), Parse (To_String (Text)).Value, 0.0, 0.0, 0.0));
            pragma Assert (Display (E) = "invalid input data: every value must be finite (no NaN, no infinity)");
            Work := [others => 99]; A := [others => 99.0];
            Rank (D, Min, Work (1 .. 1), A (1 .. 1), E);
            pragma Assert (Image (E.Name) = "data" and Work = [99, 99] and A = [99.0, 99.0]);
            pragma Assert (Median (D).Fault.Kind = Invalid_Input and D (1) = 2.0);
         end loop;
         D := [1.0, 2.0]; Work := [others => 99]; A := [others => 99.0];
         Rank (Empty, Min, Work, A, E); pragma Assert (Image (E.Name) = "data");
         Rank (D, Min, Work (1 .. 1), A, E); pragma Assert (Image (E.Name) = "order");
         Rank (D, Min, Work, A (1 .. 1), E); pragma Assert (Image (E.Name) = "out");
         pragma Assert (Work = [99, 99] and A = [99.0, 99.0]);
         pragma Assert (Display (E) = "invalid input out: is too short");
      end Edges;
   begin
      Replay; Properties; Edges;
      pragma Assert (Support.Center ([1.0, 3.0]) = 2.0);
      pragma Assert (Support.Center ([1000.0, 1001.0, 1002.0]) = 1001.0);
      pragma Assert (Support.Finite_Value (Real (Parse ("inf").Value)).Fault.Kind = No_Value);
      pragma Assert (Support.Finite_Value (3.0).Value = 3.0);
      declare
         Data : Vector (Positive'Last - 1 .. Positive'Last) := [2.0, 1.0];
         Work : Positions (Positive'Last - 1 .. Positive'Last);
         Output : Vector (Positive'Last - 1 .. Positive'Last);
         E : Error;
      begin
         Rank (Data, Ordinal, Work, Output, E);
         pragma Assert (E.Kind = Ok and Work = [1, 0] and Output = [2.0, 1.0]);
         pragma Assert (Median (Data).Value = 1.5);
      end;
   end Check;
   procedure Check64 is new Check (Long_Float);
   procedure Check32 is new Check (Float);
begin
   Check64 (""); Check32 ("_f32");
   Ada.Text_IO.Put_Line ("Ada order replay and properties passed");
end Check_Order;
