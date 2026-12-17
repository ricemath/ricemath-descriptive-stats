with Ada.Characters.Latin_1;
with Ada.IO_Exceptions;
with Ada.Text_IO;
with Ricemath_Descriptive_Stats.Float_Ops;

package body Fixture_Reader
  with SPARK_Mode => Off  --  Test code: containers and file input.
is
   use type Ada.Containers.Count_Type;
   package Ops is new Ricemath_Descriptive_Stats.Float_Ops (Long_Float);

   Tab : constant Character := Ada.Characters.Latin_1.HT;

   function Split (Line : String) return Field_Vectors.Vector is
      Result : Field_Vectors.Vector;
      First  : Positive := Line'First;
   begin
      for I in Line'Range loop
         if Line (I) = Tab then
            Result.Append (To_Unbounded_String (Line (First .. I - 1)));
            First := I + 1;
         end if;
      end loop;
      Result.Append (To_Unbounded_String (Line (First .. Line'Last)));
      return Result;
   end Split;

   function Fail (Line : Natural; Message : String) return Read_Result
   is (Status  => Read_Failed,
       Line    => Line,
       Message => To_Unbounded_String (Message));

   function Read (Path : String) return Read_Result is
      File   : Ada.Text_IO.File_Type;
      Result : Table;
      Number : Natural := 0;
      Have   : Boolean := False;

      function Failed (Line : Natural; Message : String) return Read_Result is
      begin
         Ada.Text_IO.Close (File);
         return Fail (Line, Message);
      end Failed;
   begin
      begin
         Ada.Text_IO.Open (File, Ada.Text_IO.In_File, Path);
      exception
         when Ada.IO_Exceptions.Name_Error | Ada.IO_Exceptions.Use_Error =>
            return Fail (0, "read fixture: cannot open " & Path);
      end;
      while not Ada.Text_IO.End_Of_File (File) loop
         declare
            Line : constant String := Ada.Text_IO.Get_Line (File);
         begin
            Number := Number + 1;
            if Line'Length > 0 and then Line (Line'First) = '#' then
               null;
            elsif not Have then
               Result.Columns := Split (Line);
               Have := True;
            else
               declare
                  Fields : constant Field_Vectors.Vector := Split (Line);
               begin
                  if Fields.Length /= Result.Columns.Length then
                     return
                       Failed
                         (Number,
                          "fixture row"
                          & Natural'Image (Natural (Result.Rows.Length) + 1)
                          & ": got"
                          & Ada.Containers.Count_Type'Image (Fields.Length)
                          & " fields, want"
                          & Ada.Containers.Count_Type'Image
                              (Result.Columns.Length));
                  end if;
                  Result.Rows.Append (Fields);
               end;
            end if;
         end;
      end loop;
      Ada.Text_IO.Close (File);
      if not Have then
         return Fail (Number, "fixture has no header");
      end if;
      return (Status => Read_Ok, Data => Result);
   end Read;

   function Column (T : Table; Name : String) return Natural is
   begin
      for I in 1 .. Natural (T.Columns.Length) loop
         if To_String (T.Columns (I)) = Name then
            return I;
         end if;
      end loop;
      return 0;
   end Column;

   function Parse (Field : String) return Number_Result is
   begin
      if Field = "-" then
         return (Present => False, Valid => True);
      elsif Field = "nan" then
         return (Present => True, Valid => True, Value => Ops.NaN);
      elsif Field = "inf" then
         return (Present => True, Valid => True, Value => Ops.Infinity);
      elsif Field = "-inf" then
         return (Present => True, Valid => True, Value => -Ops.Infinity);
      end if;
      return
        (Present => True, Valid => True, Value => Long_Float'Value (Field));
   exception
      when Constraint_Error =>
         return (Present => False, Valid => False);
   end Parse;

   function Within (Got, Want, Scale, K, Eps : Long_Float) return Boolean is
      Err : constant Long_Float := abs (Got - Want);
   begin
      return Err <= K * (Eps * Scale);
   end Within;

   function Replay_Value
     (Got, Want, Scale, K, Eps : Long_Float;
      Reference                : Number_Result :=
        (Present => False, Valid => True)) return Boolean
   is
      Bound : constant Long_Float := K * (Eps * Scale);
   begin
      if not Within (Got, Want, Scale, K, Eps) or else not Reference.Valid then
         return False;
      end if;
      return
        not Reference.Present
        or else abs (Got - Reference.Value)
                <= Bound + abs (Reference.Value - Want);
   end Replay_Value;

   function Same_Or_Within
     (Got, Want, Scale, K, Eps : Long_Float) return Boolean is
   begin
      if Got /= Got and then Want /= Want then
         return True;
      elsif Got = Want then
         return True;
      end if;
      return Within (Got, Want, Scale, K, Eps);
   end Same_Or_Within;
end Fixture_Reader;
