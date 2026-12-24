with Ricemath_Descriptive_Stats.Numerics;

generic
   type Real is digits <>;
package Ricemath_Descriptive_Stats.Autocorr with
    SPARK_Mode => Off  --  Floating arithmetic is not modeled by proof tools.
is
   package Support is new Ricemath_Descriptive_Stats.Numerics (Real);
   subtype Vector is Support.Vector;
   subtype Result is Support.Result;
   --  Lags 0 .. Max_Lag go to Output (Output'First ...), divisor n, in
   --  squared data units. Invalid data (at least 1 value), Max_Lag (below
   --  the length of data), Output (at least Max_Lag + 1). No_Value: constant.
   procedure Autocovariance_Biased
     (Data    : Vector;
      Max_Lag : Natural;
      Output  : in out Vector;
      Fault   : out Error);
   --  Same with divisor n - k.
   procedure Autocovariance_Unbiased
     (Data    : Vector;
      Max_Lag : Natural;
      Output  : in out Vector;
      Fault   : out Error);
   --  r_k = c_k / c_0 (divisor n), no unit.
   procedure Autocorrelation_Biased
     (Data    : Vector;
      Max_Lag : Natural;
      Output  : in out Vector;
      Fault   : out Error);
   --  r_k = c_k / c_0 (divisor n - k), no unit.
   procedure Autocorrelation_Unbiased
     (Data    : Vector;
      Max_Lag : Natural;
      Output  : in out Vector;
      Fault   : out Error);
   --  Q = n (n + 2) sum(k=1..h) r_k^2 / (n - k), biased r_k, h = Max_Lag
   --  (at least 1). No p-value.
   function Ljung_Box (Data : Vector; Max_Lag : Natural) return Result;
end Ricemath_Descriptive_Stats.Autocorr;
