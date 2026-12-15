with Ricemath_Ht_Conv.Float_Ops;

package body Ricemath_Ht_Conv.Correlation is
   package Ops is new Float_Ops (Real_Type);
   use Ops;
   function Validate
     (A, B, D      : Real_Type;
      First, Third : String := "";
      Annulus      : Boolean := False) return Estimate_Result
   is
      Pos    : constant String := "must be finite and greater than 0";
      Nonneg : constant String := "must be finite and at least 0";
      Ratio  : constant String := "must be finite and greater than 1";
      function Bad (N, R : String) return Estimate_Result
      is (Invalid_Input, N'Length, R'Length, Invalid (N, R));
      Good_A : constant Boolean := (if Annulus then A >= Zero else A > Zero);
      Good_D : constant Boolean := D > (if Annulus then One else Zero);
   begin
      if not Is_Finite (A) or else not Good_A then
         return Bad (First, (if Annulus then Nonneg else Pos));
      elsif not Is_Finite (B) or else not (B > Zero) then
         return Bad ("pr", Pos);
      elsif Third /= "" and then (not Is_Finite (D) or else not Good_D) then
         return Bad (Third, (if Annulus then Ratio else Pos));
      end if;
      return (Success, 0, 0, (0, One, ""));
   end Validate;
   function Finish (V : Real_Type; Flag : String) return Estimate_Result is
      Reason : constant String :=
        "the correlation gives no finite value greater than 0 here";
   begin
      if not Is_Finite (V) or else not (V > Zero) then
         return (No_Value, 0, Reason'Length, No_Result (Reason));
      end if;
      return (Success, Flag'Length, 0, (Flag'Length, V, Flag));
   end Finish;
end Ricemath_Ht_Conv.Correlation;
