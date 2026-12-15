with Ada.Numerics.Generic_Elementary_Functions;

package body Ricemath_Descriptive_Stats.Float_Ops
  with SPARK_Mode => Off  --  Real arithmetic.
is
   package Fn is new Ada.Numerics.Generic_Elementary_Functions (Real);

   pragma Warnings (Off, "is not modified");
   Zero : Real := 0.0 with Volatile;  --  keeps the division at run time
   pragma Warnings (On, "is not modified");

   function NaN return Real is (Zero / Zero);
   function Infinity return Real is (1.0 / Zero);

   function Abs_Of (X : Real) return Real is
   begin
      if X < 0.0 or else (X = 0.0 and then Real'Copy_Sign (1.0, X) < 0.0) then
         return -X;
      end if;
      return X;
   end Abs_Of;

   function Min (X, Y : Real) return Real is (if X < Y then X else Y);
   function Max (X, Y : Real) return Real is (if X > Y then X else Y);

   function Floor (X : Real) return Real is
   begin
      if not Is_Finite (X) then
         return X;
      end if;
      return Real'Floor (X);
   end Floor;

   function Mul_Add (X, A, B : Real) return Real is
      P : constant Real := X * A;
   begin
      return P + B;
   end Mul_Add;

   function Sqrt (X : Real) return Real is
   begin
      if Is_NaN (X) or else X < 0.0 then
         return NaN;
      elsif X = 0.0 or else X > Real'Last then
         return X;
      end if;
      return Fn.Sqrt (X);
   end Sqrt;

   function Exp (X : Real) return Real is
   begin
      if Is_NaN (X) then
         return X;
      elsif X > Real (709.0) and then Real'Digits > 7 then
         return Infinity;
      elsif X > Real (88.0) and then Real'Digits <= 7 then
         return Infinity;
      elsif X < Real (-745.0) then
         return 0.0;
      end if;
      return Fn.Exp (X);
   end Exp;

   function Ln (X : Real) return Real is
   begin
      if Is_NaN (X) or else X < 0.0 then
         return NaN;
      elsif X = 0.0 then
         return -Infinity;
      elsif X > Real'Last then
         return X;
      end if;
      return Fn.Log (X);
   end Ln;

   function Total_Cmp (X, Y : Real) return Integer is
      function Key (V : Real) return Integer is
        (if Is_NaN (V) then
           (if Real'Copy_Sign (1.0, V) < 0.0 then -2 else 2)
         else 0);
      KX : constant Integer := Key (X);
      KY : constant Integer := Key (Y);
   begin
      if KX /= 0 or else KY /= 0 then
         return (if KX < KY then -1 elsif KX > KY then 1 else 0);
      elsif X < Y then
         return -1;
      elsif X > Y then
         return 1;
      end if;
      declare
         SX : constant Boolean := Real'Copy_Sign (1.0, X) < 0.0;
         SY : constant Boolean := Real'Copy_Sign (1.0, Y) < 0.0;
      begin
         return (if SX = SY then 0 elsif SX then -1 else 1);
      end;
   end Total_Cmp;
end Ricemath_Descriptive_Stats.Float_Ops;
