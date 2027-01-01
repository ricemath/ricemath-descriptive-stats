with Ricemath_Descriptive_Stats.Numerics;

generic
   type Real is digits <>;
package Ricemath_Descriptive_Stats.Regression with
    SPARK_Mode => Off  --  Floating arithmetic is not modeled by proof tools.
is
   package Support is new Ricemath_Descriptive_Stats.Numerics (Real);
   subtype Vector is Support.Vector;
   type Linear_Result is record
      Fault                                                : Error;
      Slope, Intercept, Slope_Se, Intercept_Se, Covariance : Real := 0.0;
      R_Squared, Residual_Sd, T_Slope, P_Slope, Df         : Real := 0.0;
   end record;
   type Band_Result is record
      Fault                                                    : Error;
      Estimate, Conf_Lower, Conf_Upper, Pred_Lower, Pred_Upper : Real := 0.0;
   end record;
   type Fit_Summary is record
      Fault                      : Error;
      R_Squared, Residual_Sd, Df : Real := 0.0;
   end record;
   --  Centred least squares; at least three finite pairs, nonconstant x/y.
   function Linear_Fit (X, Y : Vector) return Linear_Result;
   --  Reliability weights, nonnegative, at least three positive weights.
   function Linear_Fit_Weighted (X, Y, Weights : Vector) return Linear_Result;
   --  Least squares through zero, at least two pairs.
   --  Intercept fields are zero.
   function Linear_Fit_Origin (X, Y : Vector) return Linear_Result;
   --  Confidence and prediction bands for the unweighted line, level in (0,1).
   function Linear_Band (X, Y : Vector; At_X, Level : Real) return Band_Result;
   --  Saturates to Natural Last on overflow.
   function Fit_Work_Len (N, P : Natural) return Natural;
   --  Row-major design, no implicit intercept. N > Columns > 0.
   --  Work has Fit_Work_Len entries; coefficients and errors have Columns.
   procedure Multi_Fit
     (Design, Y                           : Vector;
      Columns                             : Natural;
      Coefficients, Standard_Errors, Work : in out Vector;
      Summary                             : out Fit_Summary);
   --  Columns (x-center)**k, k=0..degree; same workspace and output rules.
   procedure Poly_Fit
     (X, Y                                : Vector;
      Degree                              : Natural;
      Center                              : Real;
      Coefficients, Standard_Errors, Work : in out Vector;
      Summary                             : out Fit_Summary);
   type Theil_Sen_Result is record
      Fault                                      : Error;
      Slope, Intercept, Slope_Lower, Slope_Upper : Real := 0.0;
   end record;
   --  Pairwise slopes, median residual intercept, normal slope interval.
   function Theil_Sen_Work_Len (N : Natural) return Natural;
   function Theil_Sen
     (X, Y : Vector; Level : Real; Work : in out Vector)
      return Theil_Sen_Result;
end Ricemath_Descriptive_Stats.Regression;
