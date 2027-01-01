with Ada.Numerics.Long_Elementary_Functions;
with Ricemath_Descriptive_Stats.Hypothesis;
with Ricemath_Descriptive_Stats.Wilcoxon;
with Ada.Containers.Generic_Array_Sort;
with Ricemath_Descriptive_Stats.Float_Ops;

package body Ricemath_Descriptive_Stats.Regression is
   package Math renames Ada.Numerics.Long_Elementary_Functions;
   package H is new Ricemath_Descriptive_Stats.Hypothesis (Real);
   package Ops is new Ricemath_Descriptive_Stats.Float_Ops (Real);
   subtype Wide is Long_Float;

   function Check_Fit (X, Y, W : Vector; Origin : Boolean) return Error;
   function Check_Fit (X, Y, W : Vector; Origin : Boolean) return Error is
      E : Error := Support.Check_Data (X, (if Origin then 2 else 3));
      N : Natural := 0;
   begin
      if E.Kind /= Ok then
         return Invalid ("x", "needs enough finite values");
      elsif Y'Length /= X'Length then
         return Invalid ("y", "must have the length of x");
      elsif W'Length /= X'Length then
         return Invalid ("weights", "must have the length of x");
      end if;
      E := Support.Check_Data (Y, 0);
      if E.Kind /= Ok then
         return Invalid ("y", "every value must be finite");
      end if;
      for V of W loop
         if not Ops.Is_Finite (V) or else V < 0.0 then
            return Invalid ("weights", "must be finite and nonnegative");
         elsif V > 0.0 then
            N := N + 1;
         end if;
      end loop;
      if N < (if Origin then 2 else 3) then
         return
           Invalid
             ((if N = 0 then "weights" else "x"), "too few positive weights");
      end if;
      return (Kind => Ok);
   end Check_Fit;

   function Fit_Core (X, Y, W : Vector; Origin : Boolean) return Linear_Result;
   function Fit_Core (X, Y, W : Vector; Origin : Boolean) return Linear_Result
   is
      R                           : Linear_Result;
      Sw, Mx, My, Xx, Xy, Yy, Rss : Wide := 0.0;
      Wi, Dx, Dy, B, A, V, Se, T  : Wide;
      N                           : Natural := 0;
   begin
      R.Fault := Check_Fit (X, Y, W, Origin);
      if R.Fault.Kind /= Ok then
         return R;
      end if;
      for I in 0 .. X'Length - 1 loop
         Wi := Wide (W (W'First + I));
         if Wi > 0.0 then
            N := N + 1;
            Sw := Sw + Wi;
            Mx := Mx + Wi * Wide (X (X'First + I));
            My := My + Wi * Wide (Y (Y'First + I));
         end if;
      end loop;
      if Origin then
         Mx := 0.0;
         My := 0.0;
      else
         Mx := Mx / Sw;
         My := My / Sw;
      end if;
      for I in 0 .. X'Length - 1 loop
         Wi := Wide (W (W'First + I));
         Dx := Wide (X (X'First + I)) - Mx;
         Dy := Wide (Y (Y'First + I)) - My;
         Xx := Xx + Wi * Dx * Dx;
         Xy := Xy + Wi * Dx * Dy;
         Yy := Yy + Wi * Dy * Dy;
      end loop;
      if Xx <= 0.0 then
         R.Fault := Invalid ("x", "design has no spread");
         return R;
      elsif Yy <= 0.0 then
         R.Fault := No_Value_Error ("zero variance in y");
         return R;
      end if;
      B := Xy / Xx;
      A := My - B * Mx;
      for I in 0 .. X'Length - 1 loop
         Dy :=
           (Wide (Y (Y'First + I)) - My) - B * (Wide (X (X'First + I)) - Mx);
         Rss := Rss + Wide (W (W'First + I)) * Dy * Dy;
      end loop;
      R.Df := Real (N - (if Origin then 1 else 2));
      V := Rss / Wide (R.Df);
      Se := Math.Sqrt (V / Xx);
      T := (if Se > 0.0 then B / Se else 0.0);
      R.Slope := Real (B);
      R.Intercept := Real (A);
      R.Slope_Se := Real (Se);
      if not Origin then
         R.Intercept_Se := Real (Math.Sqrt (V * (1.0 / Sw + Mx * Mx / Xx)));
         R.Covariance := Real (-Mx * V / Xx);
      end if;
      R.R_Squared := Real (1.0 - Rss / Yy);
      R.Residual_Sd := Real (Math.Sqrt (V));
      R.T_Slope :=
        (if Se > 0.0
         then Real (T)
         else (if B < 0.0 then -Ops.Infinity else Ops.Infinity));
      R.P_Slope :=
        (if Se > 0.0
         then Real (H.Student_Two_Sided (T, Wide (R.Df)))
         else 0.0);
      return R;
   end Fit_Core;

   function Linear_Fit (X, Y : Vector) return Linear_Result is
      W : constant Vector (X'Range) := [others => 1.0];
   begin
      return Fit_Core (X, Y, W, False);
   end Linear_Fit;

   function Linear_Fit_Weighted (X, Y, Weights : Vector) return Linear_Result
   is
   begin
      return Fit_Core (X, Y, Weights, False);
   end Linear_Fit_Weighted;

   function Linear_Fit_Origin (X, Y : Vector) return Linear_Result is
      W : constant Vector (X'Range) := [others => 1.0];
   begin
      return Fit_Core (X, Y, W, True);
   end Linear_Fit_Origin;

   function Linear_Band (X, Y : Vector; At_X, Level : Real) return Band_Result
   is
      Fit                          : constant Linear_Result :=
        Linear_Fit (X, Y);
      R                            : Band_Result :=
        (Fault => Fit.Fault, others => <>);
      M, S, Leverage, Q, Est, C, P : Wide := 0.0;
   begin
      if R.Fault.Kind /= Ok then
         return R;
      elsif not Ops.Is_Finite (At_X) then
         R.Fault := Invalid ("at", "must be finite");
         return R;
      elsif not (Level > 0.0 and Level < 1.0) then
         R.Fault := Invalid ("level", "must be above zero and below one");
         return R;
      end if;
      M := Wide (Support.Center (X));
      for V of X loop
         S := S + (Wide (V) - M)**2;
      end loop;
      Leverage := 1.0 / Wide (X'Length) + (Wide (At_X) - M)**2 / S;
      Q :=
        H.Student_Quantile (Wide (Fit.Df), Wide (Level))
        * Wide (Fit.Residual_Sd);
      Est := Wide (Fit.Intercept) + Wide (Fit.Slope) * Wide (At_X);
      C := Q * Math.Sqrt (Leverage);
      P := Q * Math.Sqrt (1.0 + Leverage);
      return
        (Fault      => (Kind => Ok),
         Estimate   => Real (Est),
         Conf_Lower => Real (Est - C),
         Conf_Upper => Real (Est + C),
         Pred_Lower => Real (Est - P),
         Pred_Upper => Real (Est + P));
   end Linear_Band;

   function Fit_Work_Len (N, P : Natural) return Natural is
   begin
      if P > Natural'Last / 3 or else N > (Natural'Last - 3 * P) / (P + 1) then
         return Natural'Last;
      end if;
      return N * P + N + 3 * P;
   end Fit_Work_Len;

   function Check_Design
     (Design, Y                           : Vector;
      P                                   : Natural;
      Coefficients, Standard_Errors, Work : Vector) return Error;
   function Check_Design
     (Design, Y                           : Vector;
      P                                   : Natural;
      Coefficients, Standard_Errors, Work : Vector) return Error
   is
      N       : constant Natural := Y'Length;
      Summary : Fit_Summary;
   begin
      Summary.Fault := Support.Check_Data (Y, 1);
      if Summary.Fault.Kind /= Ok then
         return Summary.Fault;
      elsif P = 0 or else P >= N then
         Summary.Fault :=
           Invalid ((if P = 0 then "design" else "y"), "invalid column count");
         return Summary.Fault;
      elsif Design'Length / P /= N or else Design'Length mod P /= 0 then
         Summary.Fault :=
           Invalid ("design", "must have n times columns values");
         return Summary.Fault;
      elsif Coefficients'Length < P or else Standard_Errors'Length < P then
         Summary.Fault := Invalid ("coefficients", "output is too short");
         return Summary.Fault;
      elsif Work'Length < Fit_Work_Len (N, P) then
         Summary.Fault := Invalid ("work", "is too short");
         return Summary.Fault;
      end if;
      Summary.Fault := Support.Check_Data (Design, 1);
      if Summary.Fault.Kind /= Ok then
         return Summary.Fault;
      end if;
      return (Kind => Ok);
   end Check_Design;

   procedure Multi_Fit
     (Design, Y                           : Vector;
      Columns                             : Natural;
      Coefficients, Standard_Errors, Work : in out Vector;
      Summary                             : out Fit_Summary)
   is
      N : constant Natural := Y'Length;
      P : constant Natural := Columns;
   begin
      Summary := (others => <>);
      Summary.Fault :=
        Check_Design (Design, Y, P, Coefficients, Standard_Errors, Work);
      if Summary.Fault.Kind /= Ok then
         return;
      end if;
      declare
         --  Column-scaled QR with a second orthogonalisation pass.
         Q                                   : array (1 .. N, 1 .. P) of Wide;
         R                                   :
           array (1 .. P, 1 .. P) of Wide := [others => [others => 0.0]];
         B, C, Z, Scale                      : array (1 .. P) of Wide :=
           [others => 0.0];
         Norm, Dot, Residual, Rss, Sst, Mean : Wide := 0.0;
         procedure Orthogonalise (J : Positive);
         procedure Orthogonalise (J : Positive) is
         begin
            for Pass in 1 .. 2 loop
               for K in 1 .. J - 1 loop
                  Dot := 0.0;
                  for I in 1 .. N loop
                     Dot := Dot + Q (I, K) * Q (I, J);
                  end loop;
                  R (K, J) := R (K, J) + Dot;
                  for I in 1 .. N loop
                     Q (I, J) := Q (I, J) - Dot * Q (I, K);
                  end loop;
               end loop;
            end loop;
         end Orthogonalise;
      begin
         for J in 1 .. P loop
            for I in 1 .. N loop
               Scale (J) :=
                 Wide'Max
                   (Scale (J),
                    abs Wide (Design (Design'First + (I - 1) * P + J - 1)));
            end loop;
            if Scale (J) = 0.0 then
               Summary.Fault := No_Value_Error ("rank deficient design");
               return;
            end if;
            for I in 1 .. N loop
               Q (I, J) :=
                 Wide (Design (Design'First + (I - 1) * P + J - 1))
                 / Scale (J);
            end loop;
            Orthogonalise (J);
            Norm := 0.0;
            for I in 1 .. N loop
               Norm := Norm + Q (I, J)**2;
            end loop;
            Norm := Math.Sqrt (Norm);
            if Norm <= Wide'Model_Epsilon * Wide (N) then
               Summary.Fault := No_Value_Error ("rank deficient design");
               return;
            end if;
            R (J, J) := Norm;
            for I in 1 .. N loop
               Q (I, J) := Q (I, J) / Norm;
               B (J) := B (J) + Q (I, J) * Wide (Y (Y'First + I - 1));
            end loop;
         end loop;
         for J in reverse 1 .. P loop
            Dot := B (J);
            for K in J + 1 .. P loop
               Dot := Dot - R (J, K) * C (K);
            end loop;
            C (J) := Dot / R (J, J);
         end loop;
         Mean := Wide (Support.Center (Y));
         for I in 1 .. N loop
            Residual := Wide (Y (Y'First + I - 1));
            for J in 1 .. P loop
               Residual :=
                 Residual
                 - Wide (Design (Design'First + (I - 1) * P + J - 1))
                   * C (J)
                   / Scale (J);
            end loop;
            Work (Work'First + I - 1) := Real (Residual);
            Rss := Rss + Residual**2;
            Sst := Sst + (Wide (Y (Y'First + I - 1)) - Mean)**2;
         end loop;
         if Sst <= 0.0 then
            Summary.Fault := No_Value_Error ("zero variance in y");
            return;
         end if;
         Summary.Df := Real (N - P);
         Summary.Residual_Sd := Real (Math.Sqrt (Rss / Wide (N - P)));
         Summary.R_Squared := Real (1.0 - Rss / Sst);
         for J in 1 .. P loop
            Coefficients (Coefficients'First + J - 1) :=
              Real (C (J) / Scale (J));
            Z := [others => 0.0];
            --  R transpose z = e_j: squared norm is covariance diagonal.
            for K in 1 .. P loop
               Dot := (if K = J then 1.0 else 0.0);
               for L in 1 .. K - 1 loop
                  Dot := Dot - R (L, K) * Z (L);
               end loop;
               Z (K) := Dot / R (K, K);
            end loop;
            Norm := 0.0;
            for V of Z loop
               Norm := Norm + V * V;
            end loop;
            Standard_Errors (Standard_Errors'First + J - 1) :=
              Real (Math.Sqrt (Rss / Wide (N - P) * Norm) / Scale (J));
         end loop;
      end;
   end Multi_Fit;

   procedure Poly_Fit
     (X, Y                                : Vector;
      Degree                              : Natural;
      Center                              : Real;
      Coefficients, Standard_Errors, Work : in out Vector;
      Summary                             : out Fit_Summary) is
   begin
      Summary := (others => <>);
      Summary.Fault := Support.Check_Data (X, 1);
      if Summary.Fault.Kind /= Ok then
         return;
      elsif Degree >= X'Length - 1 then
         Summary.Fault := Invalid ("x", "too few values for degree");
         return;
      elsif X'Length /= Y'Length then
         Summary.Fault := Invalid ("y", "must have the length of x");
         return;
      elsif not Ops.Is_Finite (Center) then
         Summary.Fault := Invalid ("center", "must be finite");
         return;
      end if;
      declare
         Design : Vector (1 .. X'Length * (Degree + 1));
         V      : Real;
      begin
         for I in 0 .. X'Length - 1 loop
            V := 1.0;
            for J in 0 .. Degree loop
               Design (1 + I * (Degree + 1) + J) := V;
               V := V * (X (X'First + I) - Center);
            end loop;
         end loop;
         Multi_Fit
           (Design,
            Y,
            Degree + 1,
            Coefficients,
            Standard_Errors,
            Work,
            Summary);
      end;
   end Poly_Fit;
   function Theil_Sen_Work_Len (N : Natural) return Natural is
   begin
      if N > 1 and then N > Natural'Last / (N - 1) then
         return Natural'Last;
      end if;
      return Natural'Max (N, N * (if N = 0 then 0 else N - 1) / 2);
   end Theil_Sen_Work_Len;

   function Theil_Sen
     (X, Y : Vector; Level : Real; Work : in out Vector)
      return Theil_Sen_Result
   is
      package Normal is new Ricemath_Descriptive_Stats.Wilcoxon (Long_Float);
      procedure Sort is new
        Ada.Containers.Generic_Array_Sort (Positive, Real, Vector);
      R         : Theil_Sen_Result;
      N         : constant Natural := X'Length;
      Pairs, Lo : Natural := 0;
      Left      : Long_Float := 0.0;
      Right     : Long_Float := 64.0;
      Z, C      : Long_Float;
      function Middle (Length : Positive) return Real
      is (if Length mod 2 = 1
          then Work (Work'First + Length / 2)
          else
            Support.Midpoint
              (Work (Work'First + Length / 2 - 1),
               Work (Work'First + Length / 2)));
   begin
      R.Fault := Support.Check_Data (X, 2);
      if R.Fault.Kind /= Ok then
         R.Fault := Invalid ("x", "needs at least two finite values");
      elsif Y'Length /= N or else Support.Check_Data (Y, 0).Kind /= Ok then
         R.Fault := Invalid ("y", "needs matching finite values");
      elsif not (Level > 0.0 and Level < 1.0) then
         R.Fault := Invalid ("level", "must be in (0, 1)");
      elsif Work'Length < Theil_Sen_Work_Len (N) then
         R.Fault := Invalid ("work", "is too short");
      end if;
      if R.Fault.Kind /= Ok then
         return R;
      end if;
      for I in 0 .. N - 1 loop
         for J in I + 1 .. N - 1 loop
            if X (X'First + J) /= X (X'First + I) then
               declare
                  V : constant Real :=
                    (Y (Y'First + J) - Y (Y'First + I))
                    / (X (X'First + J) - X (X'First + I));
               begin
                  if not Ops.Is_Finite (V) then
                     R.Fault := No_Value_Error ("the slope is not finite");
                     return R;
                  end if;
                  Work (Work'First + Pairs) := V;
                  Pairs := Pairs + 1;
               end;
            end if;
         end loop;
      end loop;
      if Pairs = 0 then
         R.Fault := Invalid ("x", "all x are equal");
         return R;
      end if;
      Sort (Work (Work'First .. Work'First + Pairs - 1));
      R.Slope := Middle (Pairs);
      for I in 1 .. 100 loop
         Z := (Left + Right) / 2.0;
         if 1.0 - 2.0 * Normal.Normal_Sf (Z) < Long_Float (Level) then
            Left := Z;
         else
            Right := Z;
         end if;
      end loop;
      C :=
        (Left + Right)
        / 2.0
        * Math.Sqrt
            (Long_Float (N)
             * Long_Float (N - 1)
             * (2.0 * Long_Float (N) + 5.0)
             / 18.0);
      Z := Long_Float'Floor ((Long_Float (Pairs) - C) / 2.0);
      Lo :=
        Natural
          (Long_Float'Max (0.0, Long_Float'Min (Long_Float (Pairs - 1), Z)));
      R.Slope_Lower := Work (Work'First + Lo);
      R.Slope_Upper := Work (Work'First + Pairs - 1 - Lo);
      for I in 0 .. N - 1 loop
         Work (Work'First + I) := Y (Y'First + I) - R.Slope * X (X'First + I);
      end loop;
      Sort (Work (Work'First .. Work'First + N - 1));
      R.Intercept := Middle (N);
      return R;
   end Theil_Sen;
end Ricemath_Descriptive_Stats.Regression;
