--  Float helpers of the Rust Float trait, built on the Ada elementary functions.
--  No libm source is ported. Erfc and ln_gamma are not here: Ada has no such function.

generic
   type Real is digits <>;
package Ricemath_Descriptive_Stats.Float_Ops
  with SPARK_Mode => Off  --  Real arithmetic: the proof tools do not model it.
is
   NaN      : constant Real := Real'Base'Last * 0.0 / 0.0 with Warnings => Off;
   Infinity : constant Real := Real'Last * 2.0 with Warnings => Off;

   function From_F64 (V : Long_Float) return Real
   is (Real (V));
   function To_F64 (V : Real) return Long_Float
   is (Long_Float (V));

   function Is_NaN (X : Real) return Boolean
   is (X /= X);
   function Is_Finite (X : Real) return Boolean
   is (X = X and then abs X <= Real'Last);

   function Abs_Of (X : Real) return Real;
   --  The other value when X is NaN, as in the Rust trait.
   function Min (X, Y : Real) return Real;
   function Max (X, Y : Real) return Real;
   function Floor (X : Real) return Real;
   --  X * A + B. Ada has no fused operation: the product is rounded first.
   function Mul_Add (X, A, B : Real) return Real;
   function Sqrt (X : Real) return Real;
   function Exp (X : Real) return Real;
   function Ln (X : Real) return Real;

   --  The IEEE 754 total order: -1, 0 or 1.
   function Total_Cmp (X, Y : Real) return Integer;
end Ricemath_Descriptive_Stats.Float_Ops;
