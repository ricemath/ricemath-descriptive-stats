--  Descriptive statistics. Part 1: version, error values and enumerations.
--  An error is a value, not an exception. Texts equal the Rust Display texts.

package Ricemath_Descriptive_Stats
  with SPARK_Mode => On, Pure
is
   Version : constant String := "0.1.1";

   Max_Text : constant := 96;
   subtype Text_Length is Natural range 0 .. Max_Text;

   --  A short text of at most Max_Text characters.
   type Text is record
      Length : Text_Length := 0;
      Data   : String (1 .. Max_Text) := [others => ' '];
   end record;

   function To_Text (S : String) return Text
   with Pre => S'Length <= Max_Text;

   function Image (T : Text) return String
   is (T.Data (1 .. T.Length));

   type Status_Kind is (Ok, Invalid_Input, No_Value);

   --  Every variant of the Rust Error enum.
   type Error (Kind : Status_Kind := Ok) is record
      case Kind is
         when Ok =>
            null;

         when Invalid_Input =>
            Name   : Text;
            Reason : Text;

         when No_Value =>
            No_Value_Reason : Text;
      end case;
   end record;

   function Invalid (Name, Reason : String) return Error
   with Pre => Name'Length <= Max_Text and then Reason'Length <= Max_Text;

   function No_Value_Error (Reason : String) return Error
   with Pre => Reason'Length <= Max_Text;

   --  The Rust Display text of an error.
   function Display (E : Error) return String;

   type Batch_Error_Kind is (Zero_Row_Length, Length_Mismatch);

   type Batch_Error (Kind : Batch_Error_Kind := Zero_Row_Length) is record
      case Kind is
         when Zero_Row_Length =>
            null;

         when Length_Mismatch =>
            Name : Text;
      end case;
   end record;

   function Display (E : Batch_Error) return String;

   type Quantile_Type is
     (Type_1, Type_2, Type_3, Type_4, Type_5, Type_6, Type_7, Type_8, Type_9);

   function Number (T : Quantile_Type) return Positive
   is (Quantile_Type'Pos (T) + 1);

   type Bias is (Biased, Corrected);
   type Tie_Method is (Average, Min, Max, Dense, Ordinal);
   type Alternative is (Two_Sided, Less, Greater);
   type Method is (Exact, Asymptotic);
   type Zero_Method is (Wilcox, Pratt, Zsplit);
   --  The result type of a test, generic over the float type.
   generic
      type Real is digits <>;
   package Generic_Types with
       SPARK_Mode => Off  --  Real arithmetic: the proof tools do not model it.
   is
      --  Convert the generated binary64 values before using Real arithmetic.
      Mad_Normal_C64 : constant Long_Float := 1.482_602_218_505_601_8;
      Mad_Normal     : constant Real := Real (Mad_Normal_C64);
      Sn_Normal_C64  : constant Long_Float := 1.192_598_553_123_208_4;
      Sn_Normal      : constant Real := Real (Sn_Normal_C64);
      Qn_Normal_C64  : constant Long_Float := 2.219_144_465_985_076;
      Qn_Normal      : constant Real := Real (Qn_Normal_C64);

      type Test_Result is record
         Statistic : Real;
         P_Value   : Real;
      end record;
   end Generic_Types;

   package Float_Types is new Generic_Types (Real => Float);
   package Long_Float_Types is new Generic_Types (Real => Long_Float);
end Ricemath_Descriptive_Stats;
