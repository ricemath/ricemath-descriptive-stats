with Ada.Text_IO;
with Ricemath_Descriptive_Stats;
with Ricemath_Descriptive_Stats.Correlation;
with Ricemath_Descriptive_Stats.Order;

procedure Example is
   use Ricemath_Descriptive_Stats;
   package Corr is new Ricemath_Descriptive_Stats.Correlation (Long_Float);
   package Ord is new Ricemath_Descriptive_Stats.Order (Long_Float);

   X : constant Corr.Vector := [1.0, 2.0, 3.0, 4.0, 5.0, 6.0];
   Y : constant Corr.Vector := [2.0, 1.0, 4.0, 3.0, 7.0, 5.0];
   Data  : Ord.Vector := [9.0, 1.0, 5.0, 3.0, 7.0];
   Empty : Ord.Vector (1 .. 0);
   Test  : constant Corr.Result :=
     Corr.Pearson_Test (X, Y, Ricemath_Descriptive_Stats.Two_Sided);
   Mid   : constant Ord.Result := Ord.Median (Data);
   Bad   : constant Ord.Result := Ord.Median (Empty);
begin
   Ada.Text_IO.Put_Line ("median=" & Long_Float'Image (Mid.Value));
   if Test.Fault.Kind = Ok then
      Ada.Text_IO.Put_Line
        ("r=" & Long_Float'Image (Test.Statistic)
         & " p=" & Long_Float'Image (Test.P_Value));
   end if;
   if Bad.Fault.Kind /= Ok then
      Ada.Text_IO.Put_Line ("error: " & Display (Bad.Fault));
   end if;
end Example;
