with Ada.Numerics;
with Ricemath_Ht_Conv.Float_Ops;

package body Ricemath_Ht_Conv.Fin_Math is
   package Ops is new Float_Ops (Long_Float);
   use Ops;
   Eps : constant Long_Float := Long_Float'Model_Epsilon;
   type Scaled is record
      I0, I1, K0, K1 : Long_Float;
   end record;
   --  Native translation of the recurrences derived in src/bessel_mod.rs.
   function Asymptotic
     (X, Order : Long_Float; Growing : Boolean) return Long_Float;
   function Asymptotic
     (X, Order : Long_Float; Growing : Boolean) return Long_Float
   is
      Term, Sum         : Long_Float := 1.0;
      J, Odd, Next_Term : Long_Float;
      Sign              : constant Long_Float :=
        (if Growing then -1.0 else 1.0);
   begin
      for Index in 1 .. 128 loop
         J := Long_Float (Index);
         Odd := 2.0 * J - 1.0;
         Next_Term :=
           Term * (Sign * (4.0 * Order * Order - Odd * Odd) / (8.0 * J)) / X;
         exit when abs Next_Term > abs Term;
         Term := Next_Term;
         Sum := Sum + Term;
         exit when abs Term <= Eps * abs Sum / 4.0;
      end loop;
      if Growing then
         return (Sum / Sqrt (2.0 * Ada.Numerics.Pi)) / Sqrt (X);
      end if;
      return (Sum * Sqrt (Ada.Numerics.Pi / 2.0)) / Sqrt (X);
   end Asymptotic;

   function I_Series (X : Long_Float; Order : Natural) return Long_Float;
   function I_Series (X : Long_Float; Order : Natural) return Long_Float is
      Term    : Long_Float := (if Order = 0 then 1.0 else X / 2.0);
      Sum     : Long_Float := Term;
      Divisor : Long_Float;
   begin
      for J in 1 .. 256 loop
         Divisor := Long_Float (J) * Long_Float (J + Order);
         Term := Term * ((X / 2.0) * (X / 2.0) / Divisor);
         Sum := Sum + Term;
         exit when Term <= Eps * Sum / 4.0;
      end loop;
      return Sum * Exp (-X);
   end I_Series;

   function Bessel (Target : Long_Float) return Scaled;
   function Bessel (Target : Long_Float) return Scaled is
      X                                                                      :
        Long_Float := 32.0;
      F                                                                      :
        Long_Float := Asymptotic (X, 0.0, False);
      K1                                                                     :
        Long_Float := Asymptotic (X, 1.0, False);
      Next_X, Z, Previous, Current, Value, Derivative, Power, J, Coefficient :
        Long_Float;
   begin
      if Target >= 32.0 then
         return
           (Asymptotic (Target, 0.0, True),
            Asymptotic (Target, 1.0, True),
            Asymptotic (Target, 0.0, False),
            Asymptotic (Target, 1.0, False));
      end if;
      while X > Target loop
         Next_X := Long_Float'Max (X * (7.0 / 8.0), Target);
         if Next_X >= X then
            Next_X := Target;
         end if;
         Z := (Next_X - X) / X;
         Previous := F;
         Current := X * (F - K1);
         Value := Previous + Current * Z;
         Derivative := Current;
         Power := Z;
         for Index in 0 .. 79 loop
            J := Long_Float (Index);
            Coefficient :=
              (X
               * (2.0 * J + 1.0)
               * Previous
               - (J + 1.0) * (J + 1.0 - 2.0 * X) * Current)
              / ((J + 2.0) * (J + 1.0));
            Derivative := Derivative + (J + 2.0) * Coefficient * Power;
            Power := Power * Z;
            Value := Value + Coefficient * Power;
            Previous := Current;
            Current := Coefficient;
         end loop;
         F := Value;
         K1 := F - Derivative / X;
         X := Next_X;
      end loop;
      return (I_Series (Target, 0), I_Series (Target, 1), F, K1);
   end Bessel;

   function Short (Xo, Distance, B, Area : Long_Float) return Long_Float;
   function Short (Xo, Distance, B, Area : Long_Float) return Long_Float is
      Z         : constant Long_Float := -Distance / Xo;
      Previous  : Long_Float := 0.0;
      Current   : Long_Float := (if B > 1.0 then 1.0 / B else 1.0);
      Next_Term : Long_Float := (if B > 1.0 then Distance else B * Distance);
      Value     : Long_Float := Current + Next_Term;
      Weighted  : Long_Float := Next_Term;
      J, Term   : Long_Float;
   begin
      if Distance * Distance = 0.0 and B = 0.0 then
         return 1.0;
      end if;
      for Index in 0 .. 39 loop
         J := Long_Float (Index);
         Term :=
           (Distance
            * Distance
            * (Current + Z * Previous)
            - (J + 1.0) * (J + 1.0) * Z * Next_Term)
           / ((J + 2.0) * (J + 1.0));
         Value := Value + Term;
         Weighted := Weighted + (J + 2.0) * Term;
         Previous := Current;
         Current := Next_Term;
         Next_Term := Term;
      end loop;
      return (Weighted / (Distance * Area)) / Value;
   end Short;

   function Annular (Xi, Xo, B : Long_Float) return Long_Float is
      Distance     : constant Long_Float := Xo - Xi;
      Area         : constant Long_Float :=
        Distance * (0.5 + 0.5 * (Xo / Xi)) + B * (Xo / Xi);
      Inner, Outer : Scaled;
      C, D, Decay  : Long_Float;
   begin
      if Distance < 0.01 and Distance < 0.01 * Xo then
         return Short (Xo, Distance, B, Area);
      end if;
      Inner := Bessel (Xi);
      Outer := Bessel (Xo);
      if B > 1.0 then
         C := Outer.K1 / B - Outer.K0;
         D := Outer.I1 / B + Outer.I0;
      else
         C := Outer.K1 - B * Outer.K0;
         D := Outer.I1 + B * Outer.I0;
      end if;
      Decay := Exp (-2.0 * Distance);
      return
        ((D * Inner.K1 - C * Inner.I1 * Decay)
         / (D * Inner.K0 + C * Inner.I0 * Decay))
        / Area;
   end Annular;

   --  Derivative numbers: a value and the slope for each of 3 inputs.
   type Dual is record
      V : Long_Float;
      D : Slope;
   end record;

   function Const (X : Long_Float) return Dual
   is ((X, [0.0, 0.0, 0.0]));
   function "+" (A, B : Dual) return Dual
   is ((A.V + B.V, [A.D (1) + B.D (1), A.D (2) + B.D (2), A.D (3) + B.D (3)]));
   function "-" (A, B : Dual) return Dual
   is ((A.V - B.V, [A.D (1) - B.D (1), A.D (2) - B.D (2), A.D (3) - B.D (3)]));
   function "*" (A, B : Dual) return Dual
   is ((A.V * B.V,
        [A.D (1) * B.V + A.V * B.D (1),
         A.D (2) * B.V + A.V * B.D (2),
         A.D (3) * B.V + A.V * B.D (3)]));
   function "/" (A, B : Dual) return Dual
   is ((A.V / B.V,
        [(A.D (1) * B.V - A.V * B.D (1)) / (B.V * B.V),
         (A.D (2) * B.V - A.V * B.D (2)) / (B.V * B.V),
         (A.D (3) * B.V - A.V * B.D (3)) / (B.V * B.V)]));
   function "+" (A : Dual; B : Long_Float) return Dual
   is (A + Const (B));
   function "*" (A : Long_Float; B : Dual) return Dual
   is (Const (A) * B);
   function Exp_D (A : Dual) return Dual;
   function Exp_D (A : Dual) return Dual is
      E : constant Long_Float := Exp (A.V);
   begin
      return (E, [E * A.D (1), E * A.D (2), E * A.D (3)]);
   end Exp_D;

   --  A function f of A with value F and slope Df at A.
   function Chain (A : Dual; F, Df : Long_Float) return Dual
   is ((F, [Df * A.D (1), Df * A.D (2), Df * A.D (3)]));

   type Scaled_D is record
      I0, I1, K0, K1 : Dual;
   end record;

   function Bessel_D (X : Dual) return Scaled_D;
   function Bessel_D (X : Dual) return Scaled_D is
      S : constant Scaled := Bessel (X.V);
   begin
      return
        (Chain (X, S.I0, S.I1 - S.I0),
         Chain (X, S.I1, S.I0 - S.I1 / X.V - S.I1),
         Chain (X, S.K0, S.K0 - S.K1),
         Chain (X, S.K1, S.K1 - S.K0 - S.K1 / X.V));
   end Bessel_D;

   procedure Annular_Slope
     (Xi, Xo, B : Long_Float;
      Use_Short : Boolean;
      Value     : out Long_Float;
      G         : out Slope)
   is
      Dxi   : constant Dual := (Xi, [1.0, 0.0, 0.0]);
      Dxo   : constant Dual := (Xo, [0.0, 1.0, 0.0]);
      Db    : constant Dual := (B, [0.0, 0.0, 1.0]);
      Gap : constant Dual := Dxo - Dxi;
      Area  : constant Dual :=
        Gap * (Const (0.5) + 0.5 * (Dxo / Dxi)) + Db * (Dxo / Dxi);
      R     : Dual;
   begin
      if Use_Short then
         declare
            Z        : constant Dual := Const (-1.0) * (Gap / Dxo);
            Previous : Dual := Const (0.0);
            Current  : Dual :=
              (if B > 1.0 then Const (1.0) / Db else Const (1.0));
            Next_T   : Dual := (if B > 1.0 then Gap else Db * Gap);
            Total    : Dual := Current + Next_T;
            Weighted : Dual := Next_T;
            Term     : Dual;
            J        : Long_Float;
         begin
            for Index in 0 .. 39 loop
               J := Long_Float (Index);
               Term :=
                 (Gap * Gap * (Current + Z * Previous)
                  - Const ((J + 1.0) * (J + 1.0)) * Z * Next_T)
                 / Const ((J + 2.0) * (J + 1.0));
               Total := Total + Term;
               Weighted := Weighted + Const (J + 2.0) * Term;
               Previous := Current;
               Current := Next_T;
               Next_T := Term;
            end loop;
            R := (Weighted / (Gap * Area)) / Total;
         end;
      else
         declare
            In_D  : constant Scaled_D := Bessel_D (Dxi);
            Out_D : constant Scaled_D := Bessel_D (Dxo);
            C, D  : Dual;
         begin
            if B > 1.0 then
               C := Out_D.K1 / Db - Out_D.K0;
               D := Out_D.I1 / Db + Out_D.I0;
            else
               C := Out_D.K1 - Db * Out_D.K0;
               D := Out_D.I1 + Db * Out_D.I0;
            end if;
            declare
               Decay : constant Dual := Exp_D (Const (-2.0) * Gap);
            begin
               R :=
                 ((D * In_D.K1 - C * In_D.I1 * Decay)
                  / (D * In_D.K0 + C * In_D.I0 * Decay))
                 / Area;
            end;
         end;
      end if;
      Value := R.V;
      G := R.D;
   end Annular_Slope;
end Ricemath_Ht_Conv.Fin_Math;
