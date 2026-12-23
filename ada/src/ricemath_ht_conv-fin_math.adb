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
end Ricemath_Ht_Conv.Fin_Math;
