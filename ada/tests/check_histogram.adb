--  Given bin-width and bandwidth rows in tests/data/histogram.tsv, replay both precisions.
with Ada.Text_IO;
with Ada.Strings.Unbounded;      use Ada.Strings.Unbounded;
with Fixture_Reader;             use Fixture_Reader;
with Ricemath_Descriptive_Stats; use Ricemath_Descriptive_Stats;
with Ricemath_Descriptive_Stats.Float_Ops;
with Ricemath_Descriptive_Stats.Histogram;

procedure Check_Histogram with SPARK_Mode => Off is
   --  Test arithmetic and input.
   generic
      type Real is digits <>;
   procedure Check (Suffix : String; Rel : Long_Float);
   procedure Check (Suffix : String; Rel : Long_Float) is
      package Ops is new Ricemath_Descriptive_Stats.Float_Ops (Real);
      package H is new Ricemath_Descriptive_Stats.Histogram (Real);
      subtype Vector is H.Vector;
      use type H.Vector;
      subtype Result is H.Result;
      function List (Field : String) return Vector is
         Buffer : Vector (1 .. Field'Length + 1);
         N      : Natural := 0;
         From   : Positive := Field'First;
      begin
         for I in Field'First .. Field'Last + 1 loop
            if I > Field'Last or else Field (I) = ',' then
               N := N + 1;
               Buffer (N) := Real (Parse (Field (From .. I - 1)).Value);
               From := I + 1;
            end if;
         end loop;
         return Buffer (1 .. N);
      end List;
      procedure Replay is
         Rows  : constant Read_Result := Read ("tests/data/histogram.tsv");
         Count : Natural := 0;
      begin
         pragma Assert (Rows.Status = Read_Ok);
         for Row of Rows.Data.Rows loop
            declare
               function F (I : Positive) return String
               is (To_String (Row (I)));
               Name  : constant String := F (1);
               D     : Vector := List (F (2));
               R     : Result;
               Known : Boolean := True;
            begin
               if Name = "bin_width_sturges" then
                  R := H.Bin_Width_Sturges (D);
               elsif Name = "bin_width_scott" then
                  R := H.Bin_Width_Scott (D);
               elsif Name = "bin_width_freedman_diaconis" then
                  R := H.Bin_Width_Freedman_Diaconis (D);
               elsif Name = "bandwidth_scott" then
                  R := H.Bandwidth_Scott (D);
               elsif Name = "bandwidth_silverman" then
                  R := H.Bandwidth_Silverman (D);
               else
                  Known := False;
               end if;
               if Known then
                  Count := Count + 1;
                  pragma Assert (R.Fault.Kind = Ok, Name);
                  declare
                     Want : constant Long_Float := Parse (F (4)).Value;
                  begin
                     pragma
                       Assert
                         (abs (Long_Float (R.Value) - Want)
                            <= Rel * Long_Float'Max (abs Want, 1.0),
                          Name & F (4));
                  end;
               end if;
            end;
         end loop;
         pragma Assert (Count > 0);
         Ada.Text_IO.Put_Line ("histogram rows" & Suffix & ":" & Count'Image);
      end Replay;
      --  Value of "Key=" in a semicolon list; empty when absent.
      function Aux (S, Key : String) return String is
         Start : Natural := 0;
      begin
         for I in S'First .. S'Last - Key'Length loop
            if S (I .. I + Key'Length) = Key & "="
              and then (I = S'First or else S (I - 1) = ';')
            then
               Start := I + Key'Length + 1;
               exit;
            end if;
         end loop;
         if Start = 0 then
            return "";
         end if;
         for I in Start .. S'Last loop
            if S (I) = ';' then
               return S (Start .. I - 1);
            end if;
         end loop;
         return S (Start .. S'Last);
      end Aux;
      --  Rows of the binned functions: counts, densities and sums.
      procedure Replay_Bins is
         Rows  : constant Read_Result := Read ("tests/data/histogram.tsv");
         Count : Natural := 0;
      begin
         pragma Assert (Rows.Status = Read_Ok);
         for Row of Rows.Data.Rows loop
            declare
               function F (I : Positive) return String
               is (To_String (Row (I)));
               Name   : constant String := F (1);
               D      : constant Vector := List (F (2));
               Want   : constant Vector := List (F (4));
               Bins   : constant Natural := Want'Length;
               Cnt    : H.Count_Vector (1 .. 64);
               Dens   : Vector (1 .. 64);
               E      : Error;
               Inside : Natural := 0;
               Total  : Real := 0.0;
               Edges  : constant String := Aux (F (3), "edges");
               Lo, Hi : Real := 0.0;
               procedure Same (Got, Expect : Real) is
               begin
                  pragma
                    Assert
                      (abs (Long_Float (Got) - Long_Float (Expect))
                         <= Rel
                            * Long_Float'Max (abs Long_Float (Expect), 1.0),
                       Name & F (4));
               end Same;
            begin
               if Aux (F (3), "lo") /= "" then
                  Lo := Real (Parse (Aux (F (3), "lo")).Value);
                  Hi := Real (Parse (Aux (F (3), "hi")).Value);
               end if;
               if Name = "histogram_counts" then
                  declare
                     State   : H.Running_Histogram (Bins);
                     Initial : H.Count_Vector (3 .. Bins + 1) := [others => 7];
                  begin
                     H.Create (State, List (Edges), Initial, E);
                     pragma Assert (E.Kind = Ok);
                     pragma Assert (State.Edges = List (Edges));
                     pragma Assert (State.Below = 0 and State.Above = 0);
                     for C of Initial loop
                        pragma Assert (C = 0);
                     end loop;
                     for C of State.Counts loop
                        pragma Assert (C = 0);
                     end loop;
                     declare
                        Bad : Vector := List (Edges);
                     begin
                        Bad (Bad'Last) := Bad (Bad'First);
                        Initial := [others => 7];
                        H.Create (State, Bad, Initial, E);
                        pragma Assert (E.Kind = Invalid_Input);
                        for C of Initial loop
                           pragma Assert (C = 7);
                        end loop;
                     end;
                     H.Create (State, [1.0, 1.0], Initial, E);
                     pragma Assert (E.Kind = Invalid_Input);
                  end;

                  H.Histogram_Counts (D, List (Edges), Cnt, Inside, E);
                  pragma
                    Assert (E.Kind = Ok and Inside = Natural (Want (Bins)));
                  for I in 1 .. Bins - 1 loop
                     pragma Assert (Real (Cnt (I)) = Want (I), Name);
                  end loop;
               elsif Name = "histogram_equal_counts" then
                  H.Histogram_Equal_Counts
                    (D,
                     Lo,
                     Hi,
                     Natural'Value (Aux (F (3), "bins")),
                     Cnt,
                     Inside,
                     E);
                  pragma
                    Assert (E.Kind = Ok and Inside = Natural (Want (Bins)));
                  for I in 1 .. Bins - 1 loop
                     pragma Assert (Real (Cnt (I)) = Want (I), Name);
                  end loop;
               elsif Name = "histogram_density" then
                  H.Histogram_Density (D, List (Edges), Cnt, Dens, E);
                  pragma Assert (E.Kind = Ok, Name);
                  for I in 1 .. Bins loop
                     Same (Dens (I), Want (I));
                  end loop;
               elsif Name = "histogram_equal_density" then
                  H.Histogram_Equal_Density
                    (D,
                     Lo,
                     Hi,
                     Natural'Value (Aux (F (3), "bins")),
                     Cnt,
                     Dens,
                     E);
                  pragma Assert (E.Kind = Ok, Name);
                  for I in 1 .. Bins loop
                     Same (Dens (I), Want (I));
                  end loop;
               elsif Name = "histogram_weighted" then
                  H.Histogram_Weighted
                    (D,
                     List (Aux (F (3), "weights")),
                     List (Edges),
                     Dens,
                     Total,
                     E);
                  pragma Assert (E.Kind = Ok, Name);
                  for I in 1 .. Bins - 1 loop
                     Same (Dens (I), Want (I));
                  end loop;
                  Same (Total, Want (Bins));
               elsif Name = "histogram_weighted_density" then
                  H.Histogram_Weighted_Density
                    (D, List (Aux (F (3), "weights")), List (Edges), Dens, E);
                  pragma Assert (E.Kind = Ok, Name);
                  for I in 1 .. Bins loop
                     Same (Dens (I), Want (I));
                  end loop;
               elsif Name = "kde_gaussian" or else Name = "kde_gaussian_cdf"
               then
                  declare
                     B : constant Real :=
                       Real (Parse (Aux (F (3), "bandwidth")).Value);
                     A : constant Real :=
                       Real (Parse (Aux (F (3), "at")).Value);
                     K : constant Result :=
                       (if Name = "kde_gaussian"
                        then H.Kde_Gaussian (D, B, A)
                        else H.Kde_Gaussian_Cdf (D, B, A));
                  begin
                     pragma Assert (K.Fault.Kind = Ok, Name);
                     Same (K.Value, Want (1));
                  end;
               else
                  Count := Count - 1;
               end if;
               Count := Count + 1;
            end;
         end loop;
         pragma Assert (Count > 0);
         Ada.Text_IO.Put_Line
           ("histogram bin rows" & Suffix & ":" & Count'Image);
      end Replay_Bins;
      procedure Bin_Invalid is
         Cnt  : H.Count_Vector (1 .. 2);
         Dens : Vector (1 .. 2);
         E    : Error;
         N    : Natural;
         T    : Real;
      begin
         H.Histogram_Counts ([1.0, 2.0], [0.0, 1.0, 1.0], Cnt, N, E);
         pragma
           Assert (E.Kind = Invalid_Input and then Image (E.Name) = "edges");
         H.Histogram_Counts ([1.0, 2.0], [0.0, 1.0, 2.0, 3.0], Cnt, N, E);
         pragma
           Assert (E.Kind = Invalid_Input and then Image (E.Name) = "counts");
         H.Histogram_Equal_Counts ([1.0], 2.0, 1.0, 2, Cnt, N, E);
         pragma Assert (E.Kind = Invalid_Input and then Image (E.Name) = "hi");
         H.Histogram_Equal_Counts ([1.0], 0.0, 1.0, 0, Cnt, N, E);
         pragma
           Assert (E.Kind = Invalid_Input and then Image (E.Name) = "bins");
         H.Histogram_Density ([5.0], [0.0, 1.0], Cnt, Dens, E);
         pragma Assert (E.Kind = No_Value);
         H.Histogram_Weighted ([0.5], [-1.0], [0.0, 1.0], Dens, T, E);
         pragma
           Assert (E.Kind = Invalid_Input and then Image (E.Name) = "weights");
         H.Histogram_Weighted_Density ([0.5], [0.0], [0.0, 1.0], Dens, E);
         pragma Assert (E.Kind = No_Value);
         pragma
           Assert
             (H.Kde_Gaussian ([1.0], 0.0, 1.0).Fault.Kind = Invalid_Input);
         pragma
           Assert
             (H.Kde_Gaussian_Cdf ([1.0], 1.0, Ops.Infinity).Fault.Kind
                = Invalid_Input);
         pragma
           Assert (H.Kde_Gaussian ([], 1.0, 1.0).Fault.Kind = Invalid_Input);
         H.Histogram_Counts ([1.0, Ops.Infinity], [0.0, 1.0], Cnt, N, E);
         pragma
           Assert (E.Kind = Invalid_Input and then Image (E.Name) = "data");
      end Bin_Invalid;
      procedure Invalid_Inputs is
         One  : Vector := [1.0];
         Same : constant Vector := [2.0, 2.0, 2.0];
         Bad  : constant Vector := [1.0, Ops.Infinity];
         R    : Result;
      begin
         R := H.Bandwidth_Scott (One);
         pragma
           Assert
             (R.Fault.Kind = Invalid_Input
                and then Image (R.Fault.Name) = "data");
         R := H.Bandwidth_Silverman (Same);
         pragma Assert (R.Fault.Kind = No_Value);
         R := H.Bin_Width_Sturges (Same);
         pragma Assert (R.Fault.Kind = No_Value);
         R := H.Bin_Width_Scott (Bad);
         pragma Assert (R.Fault.Kind = Invalid_Input);
         R := H.Bin_Width_Freedman_Diaconis (One);
         pragma Assert (R.Fault.Kind = Invalid_Input);
         R := H.Bin_Width_Sturges ([0.0, 1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0]);
         pragma Assert (R.Fault.Kind = Ok and R.Value = 1.75);
      end Invalid_Inputs;
   begin
      Replay;
      Replay_Bins;
      Bin_Invalid;
      Invalid_Inputs;
   end Check;
   procedure Check64 is new Check (Long_Float);
   procedure Check32 is new Check (Float);
begin
   Check64 ("", 1.0E-12);
   Check32 ("_f32", 2.0E-6);
   Ada.Text_IO.Put_Line ("Ada histogram rules passed");
end Check_Histogram;
