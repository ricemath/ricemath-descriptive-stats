with Ricemath_Descriptive_Stats.Float_Ops;
with Ricemath_Descriptive_Stats.Sums;

package body Ricemath_Descriptive_Stats.Categorical
  with
    SPARK_Mode => Off  --  Floating arithmetic is not modeled by proof tools.
is
   use type Interfaces.Unsigned_64;
   package Ops64 is new Ricemath_Descriptive_Stats.Float_Ops (Long_Float);
   package Sums64 is new Ricemath_Descriptive_Stats.Sums (Long_Float);
   subtype F64 is Long_Float;
   type Wide is range -2**127 .. 2**127 - 1;
   Pi    : constant := 3.14159_26535_89793_23846_26433_83279_50288;
   Limit : constant F64 := 2.0**Real'Machine_Mantissa;

   function Bad (Name, Reason : String) return Test
   is (Fault => Invalid (Name, Reason), others => <>);

   function Erfc (X : F64) return F64;
   function Erfc (X : F64) return F64 is
      Root_Pi : constant F64 := Ops64.Sqrt (Pi);
      X2      : constant F64 := X * X;
      Term    : F64 := X;
      Total   : F64 := X;
      T       : F64 := X;
   begin
      if X < 0.0 then
         return 2.0 - Erfc (-X);
      elsif X > 40.0 then
         return 0.0;
      elsif X < 0.5 then
         for N in 0 .. 60 loop
            Term := Term * (2.0 * X2) / F64 (2 * N + 3);
            Total := Total + Term;
         end loop;
         return 1.0 - 2.0 / Root_Pi * Ops64.Exp (-X2) * Total;
      end if;
      for K in reverse 1 .. 1_000 loop
         T := X + (F64 (K) / 2.0) / T;
      end loop;
      return Ops64.Exp (-X2) / Root_Pi / T;
   end Erfc;

   --  ln Gamma(x) for x > 0: shift above 15, then the Stirling series.
   function Ln_Gamma (X : F64) return F64;
   function Ln_Gamma (X : F64) return F64 is
      Y    : F64 := X;
      Prod : F64 := 1.0;
   begin
      while Y < 15.0 loop
         Prod := Prod * Y;
         Y := Y + 1.0;
      end loop;
      declare
         Y2     : constant F64 := Y * Y;
         Series : constant F64 :=
           1.0
           / (12.0 * Y)
           - 1.0 / (360.0 * Y * Y2)
           + 1.0 / (1260.0 * Y * Y2 * Y2)
           - 1.0 / (1680.0 * Y * Y2 * Y2 * Y2)
           + 1.0 / (1188.0 * Y * Y2 * Y2 * Y2 * Y2);
      begin
         return
           (Y - 0.5)
           * Ops64.Ln (Y)
           - Y
           + 0.5 * Ops64.Ln (2.0 * Pi)
           + Series
           - Ops64.Ln (Prod);
      end;
   end Ln_Gamma;

   --  Upper tail of the chi-square distribution with Df degrees.
   function Chi_Square_Sf (Chi, Df : F64) return F64;
   function Chi_Square_Sf (Chi, Df : F64) return F64 is
      Eps   : constant F64 := F64'Model_Epsilon;
      A     : constant F64 := Df * 0.5;
      X     : constant F64 := Chi * 0.5;
      Front : F64;
   begin
      if Ops64.Is_NaN (Chi) or else Chi <= 0.0 then
         return 1.0;
      elsif not Ops64.Is_Finite (Chi) then
         return 0.0;
      elsif Df = 1.0 then
         return Erfc (Ops64.Sqrt (X));
      end if;
      Front := Ops64.Exp (A * Ops64.Ln (X) - X - Ln_Gamma (A));
      if X < A + 1.0 then
         declare
            Term  : F64 := 1.0 / A;
            Total : F64 := Term;
            N     : F64 := A;
         begin
            for Unused in 1 .. 200_000 loop
               N := N + 1.0;
               Term := Term * X / N;
               Total := Total + Term;
               exit when Term <= Total * Eps * 0.5;
            end loop;
            return Ops64.Max (1.0 - Front * Total, 0.0);
         end;
      end if;
      declare
         Terms : Natural := 32;
         Prev  : F64 := -1.0;
         Cur   : F64;
         T     : F64;
         Nf, B : F64;
      begin
         loop
            T := X + F64 (2 * Terms + 1) - A;
            for N in reverse 1 .. Terms loop
               Nf := F64 (N);
               B := X + F64 (2 * N - 1) - A;
               T := B - Nf * (Nf - A) / T;
            end loop;
            Cur := Front / T;
            exit when
              abs (Cur - Prev) <= 4.0 * Eps * abs (Cur) or else Terms >= 2**20;
            Prev := Cur;
            Terms := Terms * 2;
         end loop;
         return Ops64.Min (Cur, 1.0);
      end;
   end Chi_Square_Sf;

   --  Regularized incomplete beta I_x (a, b) at x = 1/2.
   function Inc_Beta_Half (A, B : F64) return F64;
   function Inc_Beta_Half (A, B : F64) return F64 is
      X     : constant F64 := 0.5;
      function Coefficient (P, Q : F64; K : Natural) return F64;
      function Coefficient (P, Q : F64; K : Natural) return F64 is
         M : constant F64 := F64 (K / 2);
      begin
         if K mod 2 = 0 then
            return M * (Q - M) * X / ((P + M + M - 1.0) * (P + M + M));
         end if;
         return
           -((P + M) * (P + Q + M) * X) / ((P + M + M) * (P + M + M + 1.0));
      end Coefficient;
      function Fraction (P, Q : F64) return F64;
      function Fraction (P, Q : F64) return F64 is
         Terms : Natural := 16;
         Prev  : F64;
         Cur   : F64;
         G     : F64;
      begin
         G := 1.0;
         for K in reverse 1 .. Terms loop
            G := 1.0 + Coefficient (P, Q, K) / G;
         end loop;
         Prev := 1.0 / G;
         while Terms < 16_384 loop
            Terms := Terms * 2;
            G := 1.0;
            for K in reverse 1 .. Terms loop
               G := 1.0 + Coefficient (P, Q, K) / G;
            end loop;
            Cur := 1.0 / G;
            exit when abs (Cur - Prev) <= 4.0 * F64'Model_Epsilon * abs (Cur);
            Prev := Cur;
         end loop;
         return Cur;
      end Fraction;
      Front : constant F64 :=
        Ops64.Exp
          (Ln_Gamma (A + B)
           - Ln_Gamma (A)
           - Ln_Gamma (B)
           + (A + B) * Ops64.Ln (0.5));
   begin
      if X < (A + 1.0) / (A + B + 2.0) then
         return Front / A * Fraction (A, B);
      end if;
      return 1.0 - Front / B * Fraction (B, A);
   end Inc_Beta_Half;

   function Ln_1P (X : F64) return F64;
   function Ln_1P (X : F64) return F64 is
      U : constant F64 := 1.0 + X;
   begin
      if U = 1.0 then
         return X;
      elsif U <= 0.0 then
         return X;
      end if;
      return Ops64.Ln (U) * X / (U - 1.0);
   end Ln_1P;

   --  ln (1 + x) - x, by its series for a small x.
   function Ln_1P_Minus_X (X : F64) return F64;
   function Ln_1P_Minus_X (X : F64) return F64 is
      Power : F64 := X * X;
      Sign  : F64 := -1.0;
      Term  : F64;
      S     : Sums64.Sum;
   begin
      if abs X >= 0.25 then
         return Ln_1P (X) - X;
      end if;
      for K in 2 .. 199 loop
         Term := Sign * Power / F64 (K);
         Sums64.Add (S, Term);
         exit when abs Term <= F64'Model_Epsilon * 0.01 * X * X;
         Power := Power * X;
         Sign := -Sign;
      end loop;
      return Sums64.Value (S);
   end Ln_1P_Minus_X;

   --  O ln (O/E) - (O-E) from Dd = O-E.
   function G_Term (O, E, Dd : F64) return F64
   is (if O = 0.0 then E else O * Ln_1P_Minus_X (Dd / E) + Dd * Dd / E);

   function To_F (N : Interfaces.Unsigned_64) return F64
   is (F64 (N));

   function Check_Table
     (Table : Counts; Rows, Cols : Natural; Total : out Interfaces.Unsigned_64)
      return Error;
   function Check_Table
     (Table : Counts; Rows, Cols : Natural; Total : out Interfaces.Unsigned_64)
      return Error
   is
      Row_Sum, Col_Sum : Interfaces.Unsigned_64;
   begin
      Total := 0;
      if Rows = 0 or else Cols = 0 or else Table'Length /= Rows * Cols then
         return Invalid ("table", "length must be rows * cols, both above 0");
      end if;
      for V of Table loop
         if V > Interfaces.Unsigned_64'Last - Total then
            return Invalid ("table", "total overflows");
         end if;
         Total := Total + V;
      end loop;
      if To_F (Total) >= Limit then
         return Invalid ("table", "count is too large for this type");
      elsif Total = 0 then
         return Invalid ("table", "total is 0");
      end if;
      for I in 0 .. Rows - 1 loop
         Row_Sum := 0;
         for J in 0 .. Cols - 1 loop
            Row_Sum := Row_Sum + Table (Table'First + I * Cols + J);
         end loop;
         if Row_Sum = 0 then
            return Invalid ("table", "a row sum is 0");
         end if;
      end loop;
      for J in 0 .. Cols - 1 loop
         Col_Sum := 0;
         for I in 0 .. Rows - 1 loop
            Col_Sum := Col_Sum + Table (Table'First + I * Cols + J);
         end loop;
         if Col_Sum = 0 then
            return Invalid ("table", "a column sum is 0");
         end if;
      end loop;
      return (Kind => Ok);
   end Check_Table;

   function Check_Shape (Rows, Cols : Natural) return Error
   is (if Rows < 2
       then Invalid ("rows", "must be at least 2")
       elsif Cols < 2
       then Invalid ("cols", "must be at least 2")
       else (Kind => Ok));

   --  Calls Action per cell with O, E, d = O N - r c (exact), N.
   procedure Each_Cell
     (Table      : Counts;
      Rows, Cols : Natural;
      Total      : Interfaces.Unsigned_64;
      Action     : not null access procedure (O, E, D, Nt : F64));
   procedure Each_Cell
     (Table      : Counts;
      Rows, Cols : Natural;
      Total      : Interfaces.Unsigned_64;
      Action     : not null access procedure (O, E, D, Nt : F64))
   is
      Nt               : constant F64 := To_F (Total);
      Row_Sum, Col_Sum : Wide;
      Cell             : Wide;
   begin
      for I in 0 .. Rows - 1 loop
         Row_Sum := 0;
         for J in 0 .. Cols - 1 loop
            Row_Sum := Row_Sum + Wide (Table (Table'First + I * Cols + J));
         end loop;
         for J in 0 .. Cols - 1 loop
            Col_Sum := 0;
            for K in 0 .. Rows - 1 loop
               Col_Sum := Col_Sum + Wide (Table (Table'First + K * Cols + J));
            end loop;
            Cell := Wide (Table (Table'First + I * Cols + J));
            Action
              (F64 (Cell),
               F64 (Row_Sum * Col_Sum) / Nt,
               F64 (Cell * Wide (Total) - Row_Sum * Col_Sum),
               Nt);
         end loop;
      end loop;
   end Each_Cell;

   function Make (Stat, Df, Min_E : F64) return Test
   is (Fault        => (Kind => Ok),
       Statistic    => Real (Stat),
       DF           => Real (Df),
       P_Value      => Real (Chi_Square_Sf (Stat, Df)),
       Min_Expected => Real (Min_E));

   function Min_Expected
     (Table : Counts; Rows, Cols : Natural; Total : Interfaces.Unsigned_64)
      return F64;
   function Min_Expected
     (Table : Counts; Rows, Cols : Natural; Total : Interfaces.Unsigned_64)
      return F64
   is
      M : F64 := F64'Last;
      procedure Visit (O, E, D, Nt : F64);
      procedure Visit (O, E, D, Nt : F64) is
         pragma Unreferenced (O, D, Nt);
      begin
         M := Ops64.Min (M, E);
      end Visit;
   begin
      Each_Cell (Table, Rows, Cols, Total, Visit'Access);
      return M;
   end Min_Expected;

   function Chi_Square_Independence
     (Table : Counts; Rows, Cols : Natural; Yates : Boolean) return Test
   is
      Total : Interfaces.Unsigned_64;
      E     : Error := Check_Table (Table, Rows, Cols, Total);
      S     : Sums64.Sum;
      procedure Visit (O, Ex, D, Nt : F64);
      procedure Visit (O, Ex, D, Nt : F64) is
         pragma Unreferenced (O);
         Q : F64 := abs (D / Nt);
      begin
         if Yates then
            Q := Ops64.Max (Q - 0.5, 0.0);
         end if;
         Sums64.Add (S, Q * Q / Ex);
      end Visit;
   begin
      if E.Kind = Ok then
         E := Check_Shape (Rows, Cols);
      end if;
      if E.Kind /= Ok then
         return (Fault => E, others => <>);
      elsif Yates and then (Rows /= 2 or else Cols /= 2) then
         return Bad ("yates", "needs a 2 x 2 table");
      end if;
      Each_Cell (Table, Rows, Cols, Total, Visit'Access);
      return
        Make
          (Sums64.Value (S),
           F64 ((Rows - 1) * (Cols - 1)),
           Min_Expected (Table, Rows, Cols, Total));
   end Chi_Square_Independence;

   function Expected_Counts
     (Table : Counts; Rows, Cols : Natural; Out_Values : in out Reals)
      return Error
   is
      Total : Interfaces.Unsigned_64;
      E     : constant Error := Check_Table (Table, Rows, Cols, Total);
      Next  : Integer := Out_Values'First;
      procedure Visit (O, Ex, D, Nt : F64);
      procedure Visit (O, Ex, D, Nt : F64) is
         pragma Unreferenced (O, D, Nt);
      begin
         Out_Values (Next) := Real (Ex);
         Next := Next + 1;
      end Visit;
   begin
      if E.Kind /= Ok then
         return E;
      elsif Out_Values'Length < Table'Length then
         return Invalid ("out", "must hold rows * cols values");
      end if;
      Each_Cell (Table, Rows, Cols, Total, Visit'Access);
      return (Kind => Ok);
   end Expected_Counts;

   --  Checks a goodness-of-fit input; returns the minimum expected count.
   function Check_Gof
     (Observed  : Counts;
      Expected  : Reals;
      Estimated : Natural;
      Min_E     : out F64) return Error;
   function Check_Gof
     (Observed  : Counts;
      Expected  : Reals;
      Estimated : Natural;
      Min_E     : out F64) return Error
   is
      So, Se : F64 := 0.0;
      K      : constant Natural := Observed'Length;
   begin
      Min_E := F64'Last;
      if K = 0 or else K /= Expected'Length then
         return
           Invalid ("expected", "must have the length of observed, above 0");
      elsif Estimated >= K or else K - 1 - Estimated < 1 then
         return
           Invalid
             ("estimated_parameters", "leaves fewer than 1 degree of freedom");
      end if;
      for I in 0 .. K - 1 loop
         declare
            E : constant F64 := F64 (Expected (Expected'First + I));
            O : constant Interfaces.Unsigned_64 :=
              Observed (Observed'First + I);
         begin
            if Ops64.Is_NaN (E)
              or else E <= 0.0
              or else not Ops64.Is_Finite (E)
            then
               return
                 Invalid
                   ("expected", "every value must be finite and above 0");
            elsif To_F (O) >= Limit then
               return Invalid ("table", "count is too large for this type");
            end if;
            So := So + To_F (O);
            Se := Se + E;
            Min_E := Ops64.Min (Min_E, E);
         end;
      end loop;
      if abs (So - Se) > 1.0E-8 * Ops64.Max (abs So, abs Se) then
         return
           Invalid ("expected", "must have the sum of observed within 1e-8");
      end if;
      return (Kind => Ok);
   end Check_Gof;

   function Chi_Square_Gof
     (Observed : Counts; Expected : Reals; Estimated : Natural) return Test
   is
      Min_E : F64;
      E     : constant Error :=
        Check_Gof (Observed, Expected, Estimated, Min_E);
      S     : Sums64.Sum;
   begin
      if E.Kind /= Ok then
         return (Fault => E, others => <>);
      end if;
      for I in 0 .. Observed'Length - 1 loop
         declare
            Ex : constant F64 := F64 (Expected (Expected'First + I));
            D  : constant F64 := To_F (Observed (Observed'First + I)) - Ex;
         begin
            Sums64.Add (S, D * D / Ex);
         end;
      end loop;
      return
        Make (Sums64.Value (S), F64 (Observed'Length - 1 - Estimated), Min_E);
   end Chi_Square_Gof;

   function Chi_Square_Gof_Uniform (Observed : Counts) return Test is
      Total : Interfaces.Unsigned_64 := 0;
      S     : Sums64.Sum;
      Mean  : F64;
   begin
      if Observed'Length < 2 then
         return Bad ("observed", "needs at least 2 classes");
      end if;
      for V of Observed loop
         if V > Interfaces.Unsigned_64'Last - Total then
            return Bad ("observed", "total overflows");
         end if;
         Total := Total + V;
      end loop;
      if To_F (Total) >= Limit then
         return Bad ("table", "count is too large for this type");
      elsif Total = 0 then
         return Bad ("observed", "total is 0");
      end if;
      Mean := To_F (Total) / F64 (Observed'Length);
      for V of Observed loop
         Sums64.Add (S, (To_F (V) - Mean) * (To_F (V) - Mean) / Mean);
      end loop;
      return Make (Sums64.Value (S), F64 (Observed'Length - 1), Mean);
   end Chi_Square_Gof_Uniform;

   function G_Test_Gof
     (Observed : Counts; Expected : Reals; Estimated : Natural) return Test
   is
      Min_E : F64;
      E     : constant Error :=
        Check_Gof (Observed, Expected, Estimated, Min_E);
      S     : Sums64.Sum;
   begin
      if E.Kind /= Ok then
         return (Fault => E, others => <>);
      end if;
      for I in 0 .. Observed'Length - 1 loop
         declare
            Ex : constant F64 := F64 (Expected (Expected'First + I));
            O  : constant F64 := To_F (Observed (Observed'First + I));
         begin
            Sums64.Add (S, G_Term (O, Ex, O - Ex) + (O - Ex));
         end;
      end loop;
      return
        Make
          (2.0 * Sums64.Value (S),
           F64 (Observed'Length - 1 - Estimated),
           Min_E);
   end G_Test_Gof;

   function G_Test_Independence
     (Table : Counts; Rows, Cols : Natural) return Test
   is
      Total : Interfaces.Unsigned_64;
      E     : Error := Check_Table (Table, Rows, Cols, Total);
      S     : Sums64.Sum;
      procedure Visit (O, Ex, D, Nt : F64);
      procedure Visit (O, Ex, D, Nt : F64) is
      begin
         Sums64.Add (S, G_Term (O, Ex, D / Nt));
      end Visit;
   begin
      if E.Kind = Ok then
         E := Check_Shape (Rows, Cols);
      end if;
      if E.Kind /= Ok then
         return (Fault => E, others => <>);
      end if;
      Each_Cell (Table, Rows, Cols, Total, Visit'Access);
      return
        Make
          (2.0 * Sums64.Value (S),
           F64 ((Rows - 1) * (Cols - 1)),
           Min_Expected (Table, Rows, Cols, Total));
   end G_Test_Independence;

   function Cramers_V
     (Table : Counts; Rows, Cols : Natural) return Value_Result
   is
      R : constant Test := Chi_Square_Independence (Table, Rows, Cols, False);
      N : Interfaces.Unsigned_64 := 0;
   begin
      if R.Fault.Kind /= Ok then
         return (Fault => R.Fault, Value => 0.0);
      end if;
      for V of Table loop
         N := N + V;
      end loop;
      return
        (Fault => (Kind => Ok),
         Value =>
           Real
             (Ops64.Min
                (Ops64.Sqrt
                   (F64 (R.Statistic)
                    / (To_F (N) * F64 (Natural'Min (Rows, Cols) - 1))),
                 1.0)));
   end Cramers_V;

   function Phi_Coefficient
     (A, B, C, D : Interfaces.Unsigned_64) return Value_Result
   is
      Wa : constant Wide := Wide (A);
      Wb : constant Wide := Wide (B);
      Wc : constant Wide := Wide (C);
      Wd : constant Wide := Wide (D);
      M1 : constant Wide := Wa + Wb;
      M2 : constant Wide := Wc + Wd;
      M3 : constant Wide := Wa + Wc;
      M4 : constant Wide := Wb + Wd;
   begin
      if M1 = 0 or else M2 = 0 or else M3 = 0 or else M4 = 0 then
         return
           (Fault => No_Value_Error ("a margin of the table is 0"),
            Value => 0.0);
      end if;
      declare
         Top : constant F64 := F64 (Wa * Wd - Wb * Wc);
         Den : constant F64 :=
           Ops64.Sqrt (F64 (M1 * M2)) * Ops64.Sqrt (F64 (M3 * M4));
      begin
         return
           (Fault => (Kind => Ok),
            Value => Real (Ops64.Max (Ops64.Min (Top / Den, 1.0), -1.0)));
      end;
   end Phi_Coefficient;

   --  sum_{k <= m} C (n, k) / 2**n, for n <= 1000, in Long_Float.
   function Binomial_Half_Cdf (N, M : Interfaces.Unsigned_64) return F64;
   function Binomial_Half_Cdf (N, M : Interfaces.Unsigned_64) return F64 is
      Term  : F64 := 2.0**(-Integer (N));
      Total : F64 := Term;
   begin
      for K in 0 .. Natural (M) - 1 loop
         Term := Term * To_F (N - Interfaces.Unsigned_64 (K)) / F64 (K + 1);
         Total := Total + Term;
      end loop;
      return Total;
   end Binomial_Half_Cdf;

   function McNemar
     (B, C : Interfaces.Unsigned_64; Exact : Boolean) return Pair_Result
   is
      M             : constant Interfaces.Unsigned_64 :=
        Interfaces.Unsigned_64'Min (B, C);
      N             : Interfaces.Unsigned_64;
      Tail, D, Stat : F64;
   begin
      if B > Interfaces.Unsigned_64'Last - C then
         return (Fault => Invalid ("b", "b + c overflows"), others => <>);
      end if;
      N := B + C;
      if N = 0 then
         return
           (Fault => Invalid ("b", "b + c must be above 0"), others => <>);
      elsif To_F (N) >= Limit then
         return
           (Fault  => Invalid ("table", "count is too large for this type"),
            others => <>);
      end if;
      if not Exact then
         D := To_F (Interfaces.Unsigned_64'Max (B, C)) - To_F (M);
         Stat := D * D / To_F (N);
         return
           (Fault     => (Kind => Ok),
            Statistic => Real (Stat),
            P_Value   => Real (Chi_Square_Sf (Stat, 1.0)));
      end if;
      if N <= 1000 then
         Tail := Binomial_Half_Cdf (N, M);
      elsif 2 * M >= N then
         Tail := 1.0;
      else
         Tail := Inc_Beta_Half (To_F (N) - To_F (M), To_F (M) + 1.0);
      end if;
      return
        (Fault     => (Kind => Ok),
         Statistic => Real (To_F (M)),
         P_Value   => Real (Ops64.Min (2.0 * Tail, 1.0)));
   end McNemar;
end Ricemath_Descriptive_Stats.Categorical;
