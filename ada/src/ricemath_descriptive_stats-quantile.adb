with Ricemath_Descriptive_Stats.Float_Ops;
with Ricemath_Descriptive_Stats.Sums;

package body Ricemath_Descriptive_Stats.Quantile
  with
    SPARK_Mode => Off  --  Floating arithmetic is not modeled by proof tools.
is
   use Support;
   package Ops is new Ricemath_Descriptive_Stats.Float_Ops (Real);
   package Sums is new Ricemath_Descriptive_Stats.Sums (Real);
   procedure Jump (N, P : Real; Kind : Quantile_Type; J, Gamma : out Real);
   procedure Position (N, P : Real; Kind : Quantile_Type; J, Gamma : out Real);
   function Check_P (P : Real) return Error;
   function Check_P (P : Real) return Error
   is (if P in 0.0 .. 1.0
       then (Kind => Ok)
       else Invalid ("p", "must be finite, at least 0 and at most 1"));
   --  Position (j, gamma) of the types 1 to 3, from the exact product n p.
   procedure Jump (N, P : Real; Kind : Quantile_Type; J, Gamma : out Real) is
      J0, Hi, Lo : Real;
   begin
      Floor_Product (N, P, J0, Hi, Lo);
      declare
         Whole : constant Boolean := Hi = 0.0 and Lo = 0.0;
      begin
         J := J0;
         case Kind is
            when Type_1 =>
               Gamma := (if Whole then 0.0 else 1.0);

            when Type_2 =>
               Gamma := (if Whole then 0.5 else 1.0);

            when others =>
               if not (Hi > 0.5 or else (Hi = 0.5 and then Lo >= 0.0)) then
                  J := J0 - 1.0;
               end if;
               Gamma :=
                 (if Hi = 0.5
                    and then Lo = 0.0
                    and then Real'Floor (J * 0.5) = J * 0.5
                  then 0.0
                  else 1.0);
         end case;
      end;
   end Jump;
   procedure Position (N, P : Real; Kind : Quantile_Type; J, Gamma : out Real)
   is
      H : Real;
   begin
      case Kind is
         when Type_1 .. Type_3 =>
            Jump (N, P, Kind, J, Gamma);
            return;

         when Type_4           =>
            H := N * P;

         when Type_5           =>
            H := N * P + 0.5;

         when Type_6           =>
            H := (N + 1.0) * P;

         when Type_7           =>
            H := (N - 1.0) * P + 1.0;

         when Type_8           =>
            H := (N + 1.0 / 3.0) * P + 1.0 / 3.0;

         when Type_9           =>
            H := (N + 0.25) * P + 0.375;
      end case;
      J := Real'Floor (H);
      Gamma := H - J;
   end Position;
   function Quantile_Sorted
     (Sorted : Vector; P : Real; Kind : Quantile_Type) return Result
   is
      E     : constant Error := Check_Data (Sorted, 1);
      N     : constant Natural := Sorted'Length;
      J, G  : Real := 0.0;
      Index : Natural;
   begin
      if E.Kind /= Ok then
         return (Fault => E, others => <>);
      elsif (for some I in Sorted'First .. Sorted'Last - 1 =>
               Sorted (I) > Sorted (I + 1))
      then
         return
           (Fault  => Invalid ("data", "must be sorted ascending"),
            others => <>);
      elsif Check_P (P).Kind /= Ok then
         return (Fault => Check_P (P), others => <>);
      end if;
      Position (Real (N), P, Kind, J, G);
      --  Largest index in 0 .. n whose count is at most j; x(0)=x(1).
      Index := (if J < 0.0 then 0 elsif J >= Real (N) then N else Natural (J));
      declare
         Low  : constant Natural := Natural'Max (Index, 1) - 1;
         High : constant Natural := Natural'Min (Index, N - 1);
         A    : constant Real := Sorted (Sorted'First + Low);
         B    : constant Real := Sorted (Sorted'First + High);
         Step : constant Real := B - A;
      begin
         if G = 0.0 then
            return Finite_Value (A);
         elsif G = 1.0 then
            return Finite_Value (B);
         elsif abs Step <= Real'Last then
            return Finite_Value (A + G * Step);
         else
            return Finite_Value ((1.0 - G) * A + G * B);
         end if;
      end;
   end Quantile_Sorted;
   function Quantile
     (Data : in out Vector; P : Real; Kind : Quantile_Type) return Result
   is
      E : Error := Check_Data (Data, 1);
   begin
      if E.Kind = Ok and then Check_P (P).Kind /= Ok then
         E := Check_P (P);
      end if;
      if E.Kind /= Ok then
         return (Fault => E, others => <>);
      end if;
      Order_Ops.Sort_Values (Data, E);
      return Quantile_Sorted (Data, P, Kind);
   end Quantile;
   function Iqr (Data : in out Vector; Kind : Quantile_Type) return Result is
      E : Error := Check_Data (Data, 1);
   begin
      if E.Kind /= Ok then
         return (Fault => E, others => <>);
      end if;
      Order_Ops.Sort_Values (Data, E);
      declare
         Upper : constant Result := Quantile_Sorted (Data, 0.75, Kind);
         Lower : constant Result := Quantile_Sorted (Data, 0.25, Kind);
      begin
         return Finite_Value (Upper.Value - Lower.Value);
      end;
   end Iqr;
   --  Weight checks of the Rust code; Total is the compensated sum.
   procedure Check_Weights
     (Data, Weights : Vector; Total : out Real; E : out Error);
   procedure Check_Weights
     (Data, Weights : Vector; Total : out Real; E : out Error)
   is
      S : Sums.Sum;
   begin
      Total := 0.0;
      E := (Kind => Ok);
      if Weights'Length /= Data'Length then
         E :=
           Invalid
             ("weights", "must match data and be finite and nonnegative");
         return;
      end if;
      for W of Weights loop
         if not Ops.Is_Finite (W) or else W < 0.0 then
            E :=
              Invalid
                ("weights", "must match data and be finite and nonnegative");
            return;
         end if;
         Sums.Add (S, W);
      end loop;
      Total := Sums.Value (S);
      if not Ops.Is_Finite (Total) or else Total <= 0.0 then
         E := Invalid ("weights", "sum must be positive and finite");
      end if;
   end Check_Weights;
   --  Exact residual A*B-H of the rounded product H, by operand splitting.
   --  Zero when the split would overflow.
   function Product_Residual (A, B, H : Real) return Real;
   function Product_Residual (A, B, H : Real) return Real is
      Factor : constant Real := 2.0**((Real'Machine_Mantissa + 1) / 2) + 1.0;
      Ca     : constant Real := Factor * A;
      Cb     : constant Real := Factor * B;
   begin
      if abs Cb > Real'Last / 4.0 or else abs H < Real'Model_Small * 4.0 then
         return 0.0;
      end if;
      declare
         Ah : constant Real := Ca - (Ca - A);
         Al : constant Real := A - Ah;
         Bh : constant Real := Cb - (Cb - B);
         Bl : constant Real := B - Bh;
      begin
         return ((Ah * Bh - H) + Ah * Bl + Al * Bh) + Al * Bl;
      end;
   end Product_Residual;
   function Weighted_Select
     (Sorted, Weights : Vector; Total, P : Real) return Result;
   function Weighted_Select
     (Sorted, Weights : Vector; Total, P : Real) return Result
   is
      Hi   : constant Real := P * Total;
      Lo   : constant Real := Product_Residual (P, Total, Hi);
      S    : Sums.Sum;
      C    : Real;
      Last : Real := 0.0;  --  always set: the total is positive
   begin
      for I in Sorted'Range loop
         declare
            W : constant Real := Weights (Weights'First + (I - Sorted'First));
         begin
            Sums.Add (S, W);
            if W > 0.0 then
               Last := Sorted (I);
               C := Sums.Value (S);
               if C > Hi or else (C = Hi and then Lo <= 0.0) then
                  return (Fault => (Kind => Ok), Value => Sorted (I));
               end if;
            end if;
         end;
      end loop;
      return (Fault => (Kind => Ok), Value => Last);
   end Weighted_Select;
   function Weighted_Quantile_Sorted
     (Sorted, Weights : Vector; P : Real) return Result
   is
      E     : Error := Check_Data (Sorted, 1);
      Total : Real;
   begin
      if E.Kind = Ok
        and then (for some I in Sorted'First .. Sorted'Last - 1 =>
                    Sorted (I) > Sorted (I + 1))
      then
         E := Invalid ("data", "must be sorted ascending");
      end if;
      if E.Kind = Ok then
         Check_Weights (Sorted, Weights, Total, E);
      end if;
      if E.Kind = Ok then
         E := Check_P (P);
      end if;
      if E.Kind /= Ok then
         return (Fault => E, others => <>);
      end if;
      return Weighted_Select (Sorted, Weights, Total, P);
   end Weighted_Quantile_Sorted;
   --  Heap sort of Data with Weights carried along.
   procedure Sift (Data, Weights : in out Vector; Root0, Last : Natural);
   procedure Sift (Data, Weights : in out Vector; Root0, Last : Natural) is
      Root  : Natural := Root0;
      Child : Natural;
      T     : Real;
   begin
      while 2 * Root + 1 < Last loop
         Child := 2 * Root + 1;
         if Child + 1 < Last
           and then Data (Data'First + Child) < Data (Data'First + Child + 1)
         then
            Child := Child + 1;
         end if;
         exit when not (Data (Data'First + Root) < Data (Data'First + Child));
         T := Data (Data'First + Root);
         Data (Data'First + Root) := Data (Data'First + Child);
         Data (Data'First + Child) := T;
         T := Weights (Weights'First + Root);
         Weights (Weights'First + Root) := Weights (Weights'First + Child);
         Weights (Weights'First + Child) := T;
         Root := Child;
      end loop;
   end Sift;
   function Weighted_Quantile
     (Data, Weights : in out Vector; P : Real) return Result
   is
      E     : Error := Check_Data (Data, 1);
      Total : Real;
      N     : constant Natural := Data'Length;
      T     : Real;
   begin
      if E.Kind = Ok then
         Check_Weights (Data, Weights, Total, E);
      end if;
      if E.Kind = Ok then
         E := Check_P (P);
      end if;
      if E.Kind /= Ok then
         return (Fault => E, others => <>);
      end if;
      for Root in reverse 0 .. N / 2 - 1 loop
         Sift (Data, Weights, Root, N);
      end loop;
      for Last in reverse 1 .. N - 1 loop
         T := Data (Data'First);
         Data (Data'First) := Data (Data'First + Last);
         Data (Data'First + Last) := T;
         T := Weights (Weights'First);
         Weights (Weights'First) := Weights (Weights'First + Last);
         Weights (Weights'First + Last) := T;
         Sift (Data, Weights, 0, Last);
      end loop;
      return Weighted_Select (Data, Weights, Total, P);
   end Weighted_Quantile;
   function Weighted_Median (Data, Weights : in out Vector) return Result
   is (Weighted_Quantile (Data, Weights, 0.5));
end Ricemath_Descriptive_Stats.Quantile;
