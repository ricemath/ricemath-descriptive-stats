with Ada.Numerics;
with Ada.Numerics.Long_Elementary_Functions;
with Ricemath_Descriptive_Stats.Float_Ops;
with Ricemath_Descriptive_Stats.Wilcoxon;

package body Ricemath_Descriptive_Stats.Histogram
  with
    SPARK_Mode => Off  --  Floating arithmetic is not modeled by proof tools.
is
   use Support;
   use Ada.Numerics.Long_Elementary_Functions;
   package Ops64 is new Ricemath_Descriptive_Stats.Float_Ops (Long_Float);
   package Normal is new Ricemath_Descriptive_Stats.Wilcoxon (Real);
   function Failed (E : Error) return Result
   is (Fault => E, others => <>);
   function Constant_Data (Data : Vector) return Boolean
   is (for all V of Data => V = Data (Data'First));
   --  Sample standard deviation in Long_Float, with a second pass.
   procedure Spread (Data : Vector; S, N : out Long_Float; E : out Error);
   procedure Spread (Data : Vector; S, N : out Long_Float; E : out Error) is
      M0, Sum, Corr, Sq : Long_Float := 0.0;
   begin
      S := 0.0;
      N := 0.0;
      E := Check_Data (Data, 2);
      if E.Kind /= Ok then
         return;
      elsif Constant_Data (Data) then
         E := No_Value_Error ("the data are constant");
         return;
      end if;
      N := Long_Float (Data'Length);
      for V of Data loop
         Sum := Sum + Long_Float (V);
      end loop;
      M0 := Sum / N;
      for V of Data loop
         Corr := Corr + (Long_Float (V) - M0);
      end loop;
      M0 := M0 + Corr / N;
      for V of Data loop
         Sq := Sq + (Long_Float (V) - M0) * (Long_Float (V) - M0);
      end loop;
      S := Ops64.Sqrt (Sq / (N - 1.0));
   end Spread;
   function Bin_Width_Sturges (Data : Vector) return Result is
      E      : constant Error := Check_Data (Data, 1);
      Lo, Hi : Long_Float;
      K      : Long_Float := 1.0;
      Power  : Long_Float := 1.0;
   begin
      if E.Kind /= Ok then
         return Failed (E);
      elsif Constant_Data (Data) then
         return Failed (No_Value_Error ("the data are constant"));
      end if;
      Lo := Long_Float (Data (Data'First));
      Hi := Lo;
      for V of Data loop
         Lo := Long_Float'Min (Lo, Long_Float (V));
         Hi := Long_Float'Max (Hi, Long_Float (V));
      end loop;
      while Power < Long_Float (Data'Length) loop
         Power := Power * 2.0;
         K := K + 1.0;
      end loop;
      return Finite_Value (Real ((Hi - Lo) / K));
   end Bin_Width_Sturges;
   function Bin_Width_Scott (Data : Vector) return Result is
      S, N : Long_Float;
      E    : Error;
   begin
      Spread (Data, S, N, E);
      if E.Kind /= Ok then
         return Failed (E);
      end if;
      return
        Finite_Value
          (Real
             ((24.0 * Ops64.Sqrt (Ada.Numerics.Pi))
              **(1.0 / 3.0)
              * S
              / N**(1.0 / 3.0)));
   end Bin_Width_Scott;
   function Bin_Width_Freedman_Diaconis (Data : in out Vector) return Result is
      E : constant Error := Check_Data (Data, 2);
   begin
      if E.Kind /= Ok then
         return Failed (E);
      end if;
      declare
         Q : constant Result := Quantile_Ops.Iqr (Data, Type_7);
      begin
         if Q.Fault.Kind /= Ok then
            return Q;
         elsif Q.Value <= 0.0 then
            return Failed (No_Value_Error ("the interquartile range is 0"));
         end if;
         return
           Finite_Value
             (Real
                (2.0
                 * Long_Float (Q.Value)
                 / Long_Float (Data'Length)**(1.0 / 3.0)));
      end;
   end Bin_Width_Freedman_Diaconis;
   function Bandwidth_Scott (Data : Vector) return Result is
      S, N : Long_Float;
      E    : Error;
   begin
      Spread (Data, S, N, E);
      if E.Kind /= Ok then
         return Failed (E);
      end if;
      return Finite_Value (Real (S * N**(-0.2)));
   end Bandwidth_Scott;
   function Bandwidth_Silverman (Data : Vector) return Result is
      S, N : Long_Float;
      E    : Error;
   begin
      Spread (Data, S, N, E);
      if E.Kind /= Ok then
         return Failed (E);
      end if;
      return Finite_Value (Real ((4.0 / 3.0)**0.2 * S * N**(-0.2)));
   end Bandwidth_Silverman;
   --  Bin layout: explicit edges, or Bins equal bins from Lo to Hi.
   type Grid is record
      Equal  : Boolean := False;
      Lo, Hi : Long_Float := 0.0;
      Bins   : Natural := 0;
   end record;
   function Edge (G : Grid; Edges : Vector; I : Natural) return Long_Float;
   function Edge (G : Grid; Edges : Vector; I : Natural) return Long_Float is
   begin
      if not G.Equal then
         return Long_Float (Edges (Edges'First + I));
      elsif I >= G.Bins then
         return G.Hi;
      end if;
      return G.Lo + (G.Hi - G.Lo) * Long_Float (I) / Long_Float (G.Bins);
   end Edge;
   --  Bin index (0 based) of X, or -1 when X is outside the edges.
   function Bin_Of (G : Grid; Edges : Vector; X : Long_Float) return Integer;
   function Bin_Of (G : Grid; Edges : Vector; X : Long_Float) return Integer is
      Low  : Natural := 0;
      High : Natural := G.Bins;
      Mid  : Natural;
   begin
      if X < Edge (G, Edges, 0) or else X > Edge (G, Edges, G.Bins) then
         return -1;
      end if;
      while High - Low > 1 loop
         Mid := Low + (High - Low) / 2;
         if Edge (G, Edges, Mid) <= X then
            Low := Mid;
         else
            High := Mid;
         end if;
      end loop;
      return Low;
   end Bin_Of;
   --  Check_Data with another name for the argument.
   function Named (E : Error; Name : String) return Error;
   function Named (E : Error; Name : String) return Error
   is (if E.Kind = Invalid_Input then Invalid (Name, Image (E.Reason)) else E);
   procedure Check_Edges (Edges : Vector; Bins : out Natural; E : out Error);
   procedure Check_Edges (Edges : Vector; Bins : out Natural; E : out Error) is
   begin
      Bins := 0;
      E := Named (Check_Data (Edges, 2), "edges");
      if E.Kind /= Ok then
         return;
      end if;
      for I in Edges'First .. Edges'Last - 1 loop
         if not (Edges (I) < Edges (I + 1)) then
            E := Invalid ("edges", "must increase strictly");
            return;
         end if;
      end loop;
      Bins := Edges'Length - 1;
   end Check_Edges;
   procedure Check_Equal (Lo, Hi : Real; Bins : Natural; E : out Error);
   procedure Check_Equal (Lo, Hi : Real; Bins : Natural; E : out Error) is
   begin
      E := (Kind => Ok);
      if not (Lo in -Real'Last .. Real'Last) then
         E := Invalid ("lo", "must be finite");
      elsif not (Hi in -Real'Last .. Real'Last)
        or else Hi <= Lo
        or else abs (Long_Float (Hi) - Long_Float (Lo)) > Long_Float'Last
      then
         E := Invalid ("hi", "must be finite and above lo");
      elsif Bins = 0 then
         E := Invalid ("bins", "must be at least 1");
      end if;
   end Check_Equal;
   procedure Check_Weights (Data, Weights : Vector; E : out Error);
   procedure Check_Weights (Data, Weights : Vector; E : out Error) is
   begin
      E := Named (Check_Data (Weights, 1), "weights");
      if E.Kind /= Ok then
         return;
      elsif Weights'Length /= Data'Length then
         E := Invalid ("weights", "must have the length of data");
      elsif (for some W of Weights => W < 0.0) then
         E := Invalid ("weights", "must not be negative");
      end if;
   end Check_Weights;
   procedure Count_Into
     (Data   : Vector;
      G      : Grid;
      Edges  : Vector;
      Counts : in out Count_Vector;
      Inside : out Natural;
      Fault  : out Error);
   procedure Count_Into
     (Data   : Vector;
      G      : Grid;
      Edges  : Vector;
      Counts : in out Count_Vector;
      Inside : out Natural;
      Fault  : out Error)
   is
      B : Integer;
   begin
      Inside := 0;
      Fault := Check_Data (Data, 1);
      if Fault.Kind /= Ok then
         return;
      elsif Counts'Length < G.Bins then
         Fault := Invalid ("counts", "is too short");
         return;
      end if;
      for I in 1 .. G.Bins loop
         Counts (Counts'First + I - 1) := 0;
      end loop;
      for V of Data loop
         B := Bin_Of (G, Edges, Long_Float (V));
         if B >= 0 then
            Counts (Counts'First + B) := Counts (Counts'First + B) + 1;
            Inside := Inside + 1;
         end if;
      end loop;
   end Count_Into;
   procedure Density_From_Counts
     (G       : Grid;
      Edges   : Vector;
      Counts  : Count_Vector;
      Inside  : Natural;
      Density : in out Vector;
      Fault   : out Error);
   procedure Density_From_Counts
     (G       : Grid;
      Edges   : Vector;
      Counts  : Count_Vector;
      Inside  : Natural;
      Density : in out Vector;
      Fault   : out Error) is
   begin
      Fault := (Kind => Ok);
      if Inside = 0 then
         Fault := No_Value_Error ("no data value lies inside the edges");
         return;
      end if;
      for I in 0 .. G.Bins - 1 loop
         Density (Density'First + I) :=
           Real
             (Long_Float (Counts (Counts'First + I))
              / (Long_Float (Inside)
                 * (Edge (G, Edges, I + 1) - Edge (G, Edges, I))));
      end loop;
   end Density_From_Counts;
   procedure Histogram_Counts
     (Data, Edges : Vector;
      Counts      : in out Count_Vector;
      Inside      : out Natural;
      Fault       : out Error)
   is
      Bins : Natural;
   begin
      Inside := 0;
      Fault := Check_Data (Data, 1);
      if Fault.Kind = Ok then
         Check_Edges (Edges, Bins, Fault);
      end if;
      if Fault.Kind = Ok then
         Count_Into
           (Data, (Bins => Bins, others => <>), Edges, Counts, Inside, Fault);
      end if;
   end Histogram_Counts;
   procedure Histogram_Density
     (Data, Edges : Vector;
      Counts      : in out Count_Vector;
      Density     : in out Vector;
      Fault       : out Error)
   is
      Bins   : Natural;
      Inside : Natural;
   begin
      Fault := Check_Data (Data, 1);
      if Fault.Kind = Ok then
         Check_Edges (Edges, Bins, Fault);
      end if;
      if Fault.Kind = Ok and then Counts'Length < Bins then
         Fault := Invalid ("counts", "is too short");
      elsif Fault.Kind = Ok and then Density'Length < Bins then
         Fault := Invalid ("density", "is too short");
      end if;
      if Fault.Kind /= Ok then
         return;
      end if;
      declare
         G : constant Grid := (Bins => Bins, others => <>);
      begin
         Count_Into (Data, G, Edges, Counts, Inside, Fault);
         if Fault.Kind = Ok then
            Density_From_Counts (G, Edges, Counts, Inside, Density, Fault);
         end if;
      end;
   end Histogram_Density;
   procedure Histogram_Equal_Counts
     (Data   : Vector;
      Lo, Hi : Real;
      Bins   : Natural;
      Counts : in out Count_Vector;
      Inside : out Natural;
      Fault  : out Error)
   is
      None : constant Vector (1 .. 0) := [];
   begin
      Inside := 0;
      Fault := Check_Data (Data, 1);
      if Fault.Kind = Ok then
         Check_Equal (Lo, Hi, Bins, Fault);
      end if;
      if Fault.Kind = Ok then
         Count_Into
           (Data,
            (Equal => True,
             Lo    => Long_Float (Lo),
             Hi    => Long_Float (Hi),
             Bins  => Bins),
            None,
            Counts,
            Inside,
            Fault);
      end if;
   end Histogram_Equal_Counts;
   procedure Histogram_Equal_Density
     (Data    : Vector;
      Lo, Hi  : Real;
      Bins    : Natural;
      Counts  : in out Count_Vector;
      Density : in out Vector;
      Fault   : out Error)
   is
      None   : constant Vector (1 .. 0) := [];
      Inside : Natural;
   begin
      Fault := Check_Data (Data, 1);
      if Fault.Kind = Ok then
         Check_Equal (Lo, Hi, Bins, Fault);
      end if;
      if Fault.Kind = Ok and then Counts'Length < Bins then
         Fault := Invalid ("counts", "is too short");
      elsif Fault.Kind = Ok and then Density'Length < Bins then
         Fault := Invalid ("density", "is too short");
      end if;
      if Fault.Kind /= Ok then
         return;
      end if;
      declare
         G : constant Grid :=
           (Equal => True,
            Lo    => Long_Float (Lo),
            Hi    => Long_Float (Hi),
            Bins  => Bins);
      begin
         Count_Into (Data, G, None, Counts, Inside, Fault);
         if Fault.Kind = Ok then
            Density_From_Counts (G, None, Counts, Inside, Density, Fault);
         end if;
      end;
   end Histogram_Equal_Density;
   --  Weight sums per bin in Sums (first Bins items); returns the total.
   procedure Weigh_Into
     (Data, Weights, Edges : Vector;
      G                    : Grid;
      Sums                 : in out Vector;
      Total                : out Long_Float);
   procedure Weigh_Into
     (Data, Weights, Edges : Vector;
      G                    : Grid;
      Sums                 : in out Vector;
      Total                : out Long_Float)
   is
      B : Integer;
   begin
      Total := 0.0;
      for I in 1 .. G.Bins loop
         Sums (Sums'First + I - 1) := 0.0;
      end loop;
      for I in Data'Range loop
         B := Bin_Of (G, Edges, Long_Float (Data (I)));
         if B >= 0 then
            declare
               W : constant Real := Weights (Weights'First + (I - Data'First));
            begin
               Sums (Sums'First + B) := Sums (Sums'First + B) + W;
               Total := Total + Long_Float (W);
            end;
         end if;
      end loop;
   end Weigh_Into;
   procedure Histogram_Weighted
     (Data, Weights, Edges : Vector;
      Sums                 : in out Vector;
      Total                : out Real;
      Fault                : out Error)
   is
      Bins : Natural;
      T    : Long_Float;
   begin
      Total := 0.0;
      Fault := Check_Data (Data, 1);
      if Fault.Kind = Ok then
         Check_Weights (Data, Weights, Fault);
      end if;
      if Fault.Kind = Ok then
         Check_Edges (Edges, Bins, Fault);
      end if;
      if Fault.Kind = Ok and then Sums'Length < Bins then
         Fault := Invalid ("sums", "is too short");
      end if;
      if Fault.Kind = Ok then
         Weigh_Into
           (Data, Weights, Edges, (Bins => Bins, others => <>), Sums, T);
         Fault := Finite_Value (Real (T)).Fault;
         Total := Real (T);
      end if;
   end Histogram_Weighted;
   procedure Histogram_Weighted_Density
     (Data, Weights, Edges : Vector;
      Density              : in out Vector;
      Fault                : out Error)
   is
      Bins : Natural;
      T    : Long_Float;
   begin
      Fault := Check_Data (Data, 1);
      if Fault.Kind = Ok then
         Check_Weights (Data, Weights, Fault);
      end if;
      if Fault.Kind = Ok then
         Check_Edges (Edges, Bins, Fault);
      end if;
      if Fault.Kind = Ok and then Density'Length < Bins then
         Fault := Invalid ("density", "is too short");
      end if;
      if Fault.Kind /= Ok then
         return;
      end if;
      declare
         G : constant Grid := (Bins => Bins, others => <>);
      begin
         Weigh_Into (Data, Weights, Edges, G, Density, T);
         if T <= 0.0 or else T > Long_Float'Last then
            Fault :=
              No_Value_Error ("the weight inside the edges is not positive");
            return;
         end if;
         for I in 0 .. Bins - 1 loop
            Density (Density'First + I) :=
              Real
                (Long_Float (Density (Density'First + I))
                 / (T * (Edge (G, Edges, I + 1) - Edge (G, Edges, I))));
         end loop;
      end;
   end Histogram_Weighted_Density;
   function Check_Kde (Data : Vector; Bandwidth, X : Real) return Error;
   function Check_Kde (Data : Vector; Bandwidth, X : Real) return Error is
      E : constant Error := Check_Data (Data, 1);
   begin
      if E.Kind /= Ok then
         return E;
      elsif not (Bandwidth > 0.0 and then Bandwidth <= Real'Last) then
         return Invalid ("bandwidth", "must be finite and above 0");
      elsif not (X in -Real'Last .. Real'Last) then
         return Invalid ("at", "must be finite");
      end if;
      return (Kind => Ok);
   end Check_Kde;
   function Kde_Gaussian (Data : Vector; Bandwidth, X : Real) return Result is
      E   : constant Error := Check_Kde (Data, Bandwidth, X);
      H   : constant Long_Float := Long_Float (Bandwidth);
      Sum : Long_Float := 0.0;
      Z   : Long_Float;
   begin
      if E.Kind /= Ok then
         return Failed (E);
      end if;
      for V of Data loop
         Z := (Long_Float (X) - Long_Float (V)) / H;
         Sum := Sum + Ops64.Exp (-0.5 * Z * Z);
      end loop;
      return
        Finite_Value
          (Real
             (Sum
              / (Long_Float (Data'Length)
                 * H
                 * Ops64.Sqrt (2.0 * Ada.Numerics.Pi))));
   end Kde_Gaussian;
   function Kde_Gaussian_Cdf (Data : Vector; Bandwidth, X : Real) return Result
   is
      E   : constant Error := Check_Kde (Data, Bandwidth, X);
      H   : constant Long_Float := Long_Float (Bandwidth);
      Sum : Long_Float := 0.0;
      Z   : Long_Float;
   begin
      if E.Kind /= Ok then
         return Failed (E);
      end if;
      for V of Data loop
         Z := (Long_Float (X) - Long_Float (V)) / H;
         Sum := Sum + Long_Float (Normal.Normal_Sf (Real (-Z)));
      end loop;
      return
        Finite_Value
          (Real
             (Long_Float'Min
                (1.0, Long_Float'Max (0.0, Sum / Long_Float (Data'Length)))));
   end Kde_Gaussian_Cdf;
   procedure Create
     (State  : in out Running_Histogram;
      Edges  : Vector;
      Counts : in out Count_Vector;
      Fault  : out Error) is
   begin
      Fault := (Kind => Ok);
      if Counts'Length = 0 then
         Fault := Invalid ("counts", "must hold at least one bin");
      elsif Edges'Length /= Counts'Length + 1 then
         Fault := Invalid ("edges", "must have one more value than counts");
      elsif State.Edge_Count /= Edges'Length then
         Fault := Invalid ("counts", "must match the state bin count");
      else
         for I in Edges'Range loop
            if not Ops64.Is_Finite (Long_Float (Edges (I)))
              or else (I > Edges'First and then Edges (I) <= Edges (I - 1))
            then
               Fault :=
                 Invalid ("edges", "must be finite and strictly increasing");
               return;
            end if;
         end loop;
         State.Edges := Edges;
         State.Counts := [others => 0];
         State.Below := 0;
         State.Above := 0;
         Counts := [others => 0];
      end if;
   end Create;
end Ricemath_Descriptive_Stats.Histogram;
