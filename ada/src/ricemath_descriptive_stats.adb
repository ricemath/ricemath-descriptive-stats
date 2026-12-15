package body Ricemath_Descriptive_Stats
  with SPARK_Mode => On
is
   function To_Text (S : String) return Text is
      Result : Text;
   begin
      Result.Length := S'Length;
      Result.Data (1 .. S'Length) := S;
      return Result;
   end To_Text;

   function Invalid (Name, Reason : String) return Error
   is (Kind   => Invalid_Input,
       Name   => To_Text (Name),
       Reason => To_Text (Reason));

   function No_Value_Error (Reason : String) return Error
   is (Kind => No_Value, No_Value_Reason => To_Text (Reason));

   function Display (E : Error) return String
   is (case E.Kind is
         when Ok            => "ok",
         when Invalid_Input =>
           "invalid input " & Image (E.Name) & ": " & Image (E.Reason),
         when No_Value      => "no value: " & Image (E.No_Value_Reason));

   function Display (E : Batch_Error) return String
   is (case E.Kind is
         when Zero_Row_Length => "row_len must be at least 1",
         when Length_Mismatch =>
           Image (E.Name) & " must hold row_len values for each output lane");
end Ricemath_Descriptive_Stats;
