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
   procedure Merge
     (State : in out Running_Histogram;
      Other : Running_Histogram;
      Fault : out Error)
   is
      Total : Long_Long_Integer :=
        Long_Long_Integer (State.Below)
        + Long_Long_Integer (State.Above)
        + Long_Long_Integer (Other.Below)
        + Long_Long_Integer (Other.Above);
   begin
      Fault := (Kind => Ok);
      if State.Edges /= Other.Edges then
         Fault := Invalid ("other", "must have equal edges");
         return;
      end if;
      for I in State.Counts'Range loop
         Total :=
           Total
           + Long_Long_Integer (State.Counts (I))
           + Long_Long_Integer (Other.Counts (I));
      end loop;
      if Total > Long_Long_Integer (Natural'Last) then
         Fault := Invalid ("data", "has too many values for this type");
         return;
      end if;
      for I in State.Counts'Range loop
         State.Counts (I) := State.Counts (I) + Other.Counts (I);
      end loop;
      State.Below := State.Below + Other.Below;
      State.Above := State.Above + Other.Above;
   end Merge;

   procedure Push_Slice_Skipping
     (State   : in out Running_Histogram;
      Data    : Vector;
      Skipped : out Natural;
      Fault   : out Error)
   is
      Part : Running_Histogram (State.Edge_Count);
   begin
      Skipped := 0;
      Fault := (Kind => Ok);
      if State.Edge_Count < 2 then
         Fault := Invalid ("state", "needs at least two edges");
         return;
      end if;
      Part.Edges := State.Edges;
      for X of Data loop
         if not Ops64.Is_Finite (Long_Float (X)) then
            Skipped := Skipped + 1;
         elsif X < Part.Edges (1) then
            Part.Below := Part.Below + 1;
         elsif X > Part.Edges (Part.Edge_Count) then
            Part.Above := Part.Above + 1;
         else
            for I in Part.Counts'Range loop
               if X < Part.Edges (I) or I = Part.Edge_Count then
                  Part.Counts (I) := Part.Counts (I) + 1;
                  exit;
               end if;
            end loop;
         end if;
      end loop;
      Merge (State, Part, Fault);
   end Push_Slice_Skipping;

   procedure Push_Slice
     (State : in out Running_Histogram; Data : Vector; Fault : out Error)
   is
      Skipped : Natural;
   begin
      Fault := Check_Data (Data, 0);
      if Fault.Kind = Ok then
         Push_Slice_Skipping (State, Data, Skipped, Fault);
      end if;
   end Push_Slice;

   function Quantile_Bins
     (State : Running_Histogram; Q : Real) return Interval_Result
   is
      N      : Long_Long_Integer :=
        Long_Long_Integer (State.Below) + Long_Long_Integer (State.Above);
      Cum    : Natural := State.Below;
      Target : Long_Float;
   begin
      if not (Q >= 0.0 and Q <= 1.0) then
         return (Fault => Invalid ("q", "must be in [0, 1]"), others => <>);
      end if;
      for C of State.Counts loop
         N := N + Long_Long_Integer (C);
      end loop;
      if N = 0 or else Long_Float (N) >= 2.0**Real'Machine_Mantissa then
         return
           (Fault  => Invalid ("data", "needs an exact positive count"),
            others => <>);
      end if;
      Target := Long_Float (Q) * Long_Float (N);
      if Cum > 0 and then Long_Float (Cum) >= Target then
         return
           (Fault  => No_Value_Error ("quantile below first edge"),
            others => <>);
      end if;
      for I in State.Counts'Range loop
         Cum := Cum + State.Counts (I);
         if Cum > 0 and then Long_Float (Cum) >= Target then
            return
              (Fault => (Kind => Ok),
               Lower => State.Edges (I - 1),
               Upper => State.Edges (I));
         end if;
      end loop;
      return
        (Fault => No_Value_Error ("quantile above last edge"), others => <>);
   end Quantile_Bins;

   function Bin_Count (State : Running_Sketch) return Natural;
   function Bin_Count (State : Running_Sketch) return Natural
   is ((State.Capacity - 5) / 2);

   function Bound (State : Running_Sketch; K : Natural) return Real;
   function Bound (State : Running_Sketch; K : Natural) return Real
   is (Real
         (Long_Float (State.Min_Abs)
          * Ops64.Exp (Long_Float (K) * Long_Float (State.Log_Gamma))));

   procedure Create
     (State                   : in out Running_Sketch;
      Relative_Error, Min_Abs : Real;
      Fault                   : out Error)
   is
      Gamma, Lg, Top : Long_Float;
   begin
      Fault := (Kind => Ok);
      if State.Capacity < 7 or else State.Capacity mod 2 = 0 then
         Fault :=
           Invalid ("pos", "capacity must be twice the bin count plus five");
      elsif not (Relative_Error > 0.0 and Relative_Error < 1.0) then
         Fault := Invalid ("relative_error", "must be in (0, 1)");
      elsif not Ops64.Is_Finite (Long_Float (Min_Abs)) or Min_Abs <= 0.0 then
         Fault := Invalid ("min_abs", "must be finite and above zero");
      else
         Gamma :=
           (1.0 + Long_Float (Relative_Error))
           / (1.0 - Long_Float (Relative_Error));
         Lg := Ops64.Ln (Gamma);
         if Lg <= 0.0
           or else Lg * Long_Float (Bin_Count (State) - 1)
                   > Ops64.Ln (Long_Float (Real'Last))
                     - Ops64.Ln (Long_Float (Min_Abs))
         then
            Fault := Invalid ("pos", "range is not finite for this type");
            return;
         end if;
         Top :=
           Long_Float (Min_Abs)
           * Ops64.Exp (Lg * Long_Float (Bin_Count (State) - 1));
         if not Ops64.Is_Finite (Top) then
            Fault := Invalid ("pos", "range is not finite");
            return;
         end if;
         State.Alpha := Relative_Error;
         State.Min_Abs := Min_Abs;
         State.Log_Gamma := Real (Lg);
         State.Counts := [others => 0];
      end if;
   end Create;

   procedure Merge
     (State : in out Running_Sketch; Other : Running_Sketch; Fault : out Error)
   is
      Total : Long_Long_Integer := 0;
   begin
      Fault := (Kind => Ok);
      if Bin_Count (State) /= Bin_Count (Other)
        or State.Alpha /= Other.Alpha
        or State.Min_Abs /= Other.Min_Abs
      then
         Fault := Invalid ("other", "must have equal error, range and length");
         return;
      end if;
      for I in State.Counts'Range loop
         Total :=
           Total
           + Long_Long_Integer (State.Counts (I))
           + Long_Long_Integer (Other.Counts (I));
      end loop;
      if Total > Long_Long_Integer (Natural'Last) then
         Fault := Invalid ("data", "has too many values for this type");
         return;
      end if;
      for I in State.Counts'Range loop
         State.Counts (I) := State.Counts (I) + Other.Counts (I);
      end loop;
   end Merge;

   procedure Push_Slice_Skipping
     (State   : in out Running_Sketch;
      Data    : Vector;
      Skipped : out Natural;
      Fault   : out Error)
   is
      Part     : Running_Sketch (State.Capacity) := State;
      K, Index : Natural;
   begin
      Skipped := 0;
      Fault := (Kind => Ok);
      if State.Min_Abs <= 0.0 then
         Fault := Invalid ("state", "must be initialized");
         return;
      end if;
      Part.Counts := [others => 0];
      for X of Data loop
         if not Ops64.Is_Finite (Long_Float (X)) then
            Skipped := Skipped + 1;
         else
            if X = 0.0 then
               Index := Bin_Count (State) + 3;
            else
               if abs X < State.Min_Abs then
                  K := 0;
               elsif abs X > Bound (State, Bin_Count (State) - 1) then
                  K := Bin_Count (State) + 1;
               else
                  K := 1;
                  while K < Bin_Count (State)
                    and then abs X > Bound (State, K - 1)
                  loop
                     K := K + 1;
                  end loop;
               end if;
               Index :=
                 (if X < 0.0
                  then Bin_Count (State) + 2 - K
                  else Bin_Count (State) + 4 + K);
            end if;
            Part.Counts (Index) := Part.Counts (Index) + 1;
         end if;
      end loop;
      Merge (State, Part, Fault);
   end Push_Slice_Skipping;

   procedure Push_Slice
     (State : in out Running_Sketch; Data : Vector; Fault : out Error)
   is
      Skipped : Natural;
   begin
      Fault := Check_Data (Data, 0);
      if Fault.Kind = Ok then
         Push_Slice_Skipping (State, Data, Skipped, Fault);
      end if;
   end Push_Slice;

   function Quantile (State : Running_Sketch; Q : Real) return Sketch_Result is
      N      : Long_Long_Integer := 0;
      Cum    : Natural := 0;
      Target : Long_Float;
      K      : Integer;
      R      : Sketch_Result;
   begin
      if not (Q >= 0.0 and Q <= 1.0) then
         return (Fault => Invalid ("q", "must be in [0, 1]"), others => <>);
      end if;
      for C of State.Counts loop
         N := N + Long_Long_Integer (C);
      end loop;
      if N = 0 or else Long_Float (N) >= 2.0**Real'Machine_Mantissa then
         return
           (Fault  => Invalid ("data", "needs an exact positive count"),
            others => <>);
      end if;
      Target := Long_Float (Q) * Long_Float (N);
      for I in State.Counts'Range loop
         Cum := Cum + State.Counts (I);
         if Cum > 0 and then Long_Float (Cum) >= Target then
            if I = Bin_Count (State) + 3 then
               R.Value := 0.0;
               R.Bound_Holds := True;
            else
               K :=
                 (if I < Bin_Count (State) + 3
                  then Bin_Count (State) + 2 - I
                  else I - Bin_Count (State) - 4);
               R.Bound_Holds := K > 0 and K <= Bin_Count (State);
               R.Value :=
                 (if K = 0
                  then State.Min_Abs
                  elsif K > Bin_Count (State)
                  then Bound (State, Bin_Count (State) - 1)
                  else
                    2.0
                    * Bound (State, K - 1)
                    / (Real (Ops64.Exp (Long_Float (State.Log_Gamma))) + 1.0));
               if I < Bin_Count (State) + 3 then
                  R.Value := -R.Value;
               end if;
            end if;
            return R;
         end if;
      end loop;
      return (Fault => Invalid ("data", "invalid counts"), others => <>);
   end Quantile;
end Ricemath_Descriptive_Stats.Histogram;
