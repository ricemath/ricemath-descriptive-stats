package body Ricemath_Descriptive_Stats.Quantile
  with
    SPARK_Mode => Off  --  Floating arithmetic is not modeled by proof tools.
is
   use Support;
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
end Ricemath_Descriptive_Stats.Quantile;
