--  Chi-square and G tests for counts, Cramer's V, phi and McNemar.
--  Tables are row-major arrays of counts. Statistics, degrees of freedom
--  and p-values have no unit. The arithmetic runs in Long_Float and the
--  result is rounded to Real once.
with Interfaces;

generic
   type Real is digits <>;
package Ricemath_Descriptive_Stats.Categorical with
    SPARK_Mode => Off  --  Floating arithmetic is not modeled by proof tools.
is
   type Counts is array (Positive range <>) of Interfaces.Unsigned_64;
   type Reals is array (Positive range <>) of Real;

   --  The four values of a chi-square or G test. Min_Expected under 5
   --  warns that the approximation is weak.
   type Test is record
      Fault        : Error;
      Statistic    : Real := 0.0;
      DF           : Real := 0.0;
      P_Value      : Real := 0.0;
      Min_Expected : Real := 0.0;
   end record;

   type Value_Result is record
      Fault : Error;
      Value : Real := 0.0;
   end record;

   type Pair_Result is record
      Fault     : Error;
      Statistic : Real := 0.0;
      P_Value   : Real := 0.0;
   end record;

   --  E = (row)(column)/N, chi2 = sum (O-E)^2/E, df = (r-1)(c-1). Yates
   --  (2 x 2 only) uses max (0, |O-E|-1/2). Errors name table (length,
   --  total 0 or too large, zero row or column sum), rows, cols or yates.
   function Chi_Square_Independence
     (Table : Counts; Rows, Cols : Natural; Yates : Boolean) return Test;

   --  Writes the counts under independence to Out_Values (row-major).
   --  Errors: those of Chi_Square_Independence, and out when too short.
   function Expected_Counts
     (Table      : Counts;
      Rows, Cols : Natural;
      Out_Values : in out Reals) return Error;

   --  df = k-1-Estimated. Errors name expected or estimated_parameters.
   function Chi_Square_Gof
     (Observed : Counts; Expected : Reals; Estimated : Natural)
      return Test;

   --  Equal expected counts. Errors name observed.
   function Chi_Square_Gof_Uniform (Observed : Counts) return Test;

   --  Likelihood-ratio form; a class with O = 0 adds E.
   function G_Test_Gof
     (Observed : Counts; Expected : Reals; Estimated : Natural)
      return Test;

   function G_Test_Independence
     (Table : Counts; Rows, Cols : Natural) return Test;

   --  From 0 to 1; the errors of Chi_Square_Independence.
   function Cramers_V
     (Table : Counts; Rows, Cols : Natural) return Value_Result;

   --  (ad-bc)/sqrt((a+b)(c+d)(a+c)(b+d)), from -1 to 1; No_Value when a
   --  margin is 0.
   function Phi_Coefficient (A, B, C, D : Interfaces.Unsigned_64)
      return Value_Result;

   --  Not exact: (b-c)^2/(b+c), 1 df. Exact: min (b, c) and the two-sided
   --  binomial p-value. Error b when b + c is 0 or too large.
   function McNemar
     (B, C : Interfaces.Unsigned_64; Exact : Boolean) return Pair_Result;
end Ricemath_Descriptive_Stats.Categorical;
