--  Test code: reads the tab-separated fixture files and compares replay rows.
--  The rules equal tests/common/mod.rs: comment lines start with '#', the
--  first other line holds the column names, and every row has that width.
--  An error is a value: it holds the line number and a message.

with Ada.Containers.Vectors;
with Ada.Strings.Unbounded;

package Fixture_Reader
  with SPARK_Mode => Off  --  Test code: containers and file input.
is
   use Ada.Strings.Unbounded;

   package Field_Vectors is new
     Ada.Containers.Vectors (Positive, Unbounded_String);
   package Row_Vectors is new
     Ada.Containers.Vectors
       (Positive,
        Field_Vectors.Vector,
        Field_Vectors."=");

   type Table is record
      Columns : Field_Vectors.Vector;
      Rows    : Row_Vectors.Vector;
   end record;

   type Read_Status is (Read_Ok, Read_Failed);

   --  Line is the line of the file (counting comments) that failed.
   type Read_Result (Status : Read_Status := Read_Ok) is record
      case Status is
         when Read_Ok =>
            Data : Table;

         when Read_Failed =>
            Line    : Natural := 0;
            Message : Unbounded_String;
      end case;
   end record;

   function Read (Path : String) return Read_Result;

   --  Splits a line at tab characters. A line with no tab gives one field.
   function Split (Line : String) return Field_Vectors.Vector;

   --  The index of the column, or 0 when the name is absent.
   function Column (T : Table; Name : String) return Natural;

   type Number_Result
     (Present : Boolean := False;
      Valid   : Boolean := True)
   is record
      case Present is
         when True =>
            Value : Long_Float;

         when False =>
            null;
      end case;
   end record;

   --  A number, including nan, inf and -inf. A dash is absent. Valid is
   --  false when the text is not a number.
   function Parse (Field : String) return Number_Result;

   --  Replay rule of tests/common: error <= K * Eps * Scale, false for NaN.
   function Within (Got, Want, Scale, K, Eps : Long_Float) return Boolean;

   --  Check routes O and X with the row bound and the reference discrepancy.
   function Replay_Value
     (Got, Want, Scale, K, Eps : Long_Float;
      Reference                : Number_Result :=
        (Present => False, Valid => True)) return Boolean;

   --  Equal values (two NaN values are equal), or the bound of Within.
   function Same_Or_Within
     (Got, Want, Scale, K, Eps : Long_Float) return Boolean;
end Fixture_Reader;
