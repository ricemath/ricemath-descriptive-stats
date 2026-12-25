--  Adjusted p-values for many tests, and the rejection set at level alpha.
--  A p-value and alpha are probabilities with no unit. The formulas run in
--  Long_Float and the result is rounded to Real once.

generic
   type Real is digits <>;
package Ricemath_Descriptive_Stats.P_Adjust with
    SPARK_Mode => Off  --  Floating arithmetic is not modeled by proof tools.
is
   type Vector is array (Positive range <>) of Real;
   type Index_Vector is array (Positive range <>) of Natural;
   type Flags is array (Positive range <>) of Boolean;

   type Adjust_Method is
     (Bonferroni,
      Sidak,
      Holm,
      Holm_Sidak,
      Hochberg,
      Benjamini_Hochberg,
      Benjamini_Yekutieli);

   --  Writes the adjusted p-values in the order of the input. Errors name
   --  p (empty, NaN, infinite or outside [0, 1]), out or work (too short).
   function Adjust
     (P      : Vector;
      How    : Adjust_Method;
      Result : in out Vector;
      Work   : in out Index_Vector) return Error;

   --  Writes one flag per test (True for a rejected test) and the number
   --  of rejections to Count. Errors as Adjust, and alpha outside (0, 1).
   function Reject
     (P      : Vector;
      Alpha  : Real;
      How    : Adjust_Method;
      Result : in out Flags;
      Work   : in out Index_Vector;
      Count  : out Natural) return Error;
end Ricemath_Descriptive_Stats.P_Adjust;
