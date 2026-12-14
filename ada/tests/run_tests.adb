with AUnit.Reporter.Text;
with AUnit.Run;
with Stats_Suite;
with Ada.Command_Line;

procedure Run_Tests is
   function Runner is new AUnit.Run.Test_Runner_With_Status (Stats_Suite.Suite);
   Reporter : AUnit.Reporter.Text.Text_Reporter;
   use type AUnit.Status;
begin
   if Runner (Reporter) = AUnit.Success then
      Ada.Command_Line.Set_Exit_Status (Ada.Command_Line.Success);
   else
      Ada.Command_Line.Set_Exit_Status (Ada.Command_Line.Failure);
   end if;
end Run_Tests;
