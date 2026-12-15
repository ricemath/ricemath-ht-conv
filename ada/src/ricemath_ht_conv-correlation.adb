with Ricemath_Ht_Conv.Float_Ops;

package body Ricemath_Ht_Conv.Correlation is
   package Ops is new Float_Ops (Real_Type);
   function Validate
     (A, B, D      : Real_Type;
      First, Third : String := "";
      Annulus      : Boolean := False) return Estimate_Result
   is
      function Bad (Name, Reason : String) return Estimate_Result
      is (Invalid_Input, Name'Length, Reason'Length, Invalid (Name, Reason));
      Positive : constant String := "must be finite and greater than 0";
   begin
      if not Ops.Is_Finite (A)
        or else (if Annulus then not (A >= Zero) else not (A > Zero))
      then
         return
           Bad
             (First,
              (if Annulus then "must be finite and at least 0" else Positive));
      elsif not Ops.Is_Finite (B) or else not (B > Zero) then
         return Bad ("pr", Positive);
      elsif Third /= ""
        and then (not Ops.Is_Finite (D)
                  or else not (D > (if Annulus then One else Zero)))
      then
         return
           Bad
             (Third,
              (if Annulus
               then "must be finite and greater than 1"
               else Positive));
      end if;
      return (Success, 0, 0, (0, One, ""));
   end Validate;
   function Finish (V : Real_Type; Flag : String) return Estimate_Result is
      Reason : constant String :=
        "the correlation gives no finite value greater than 0 here";
   begin
      if not Ops.Is_Finite (V) or else not (V > Zero) then
         return (No_Value, 0, Reason'Length, No_Result (Reason));
      end if;
      return (Success, Flag'Length, 0, (Flag'Length, V, Flag));
   end Finish;
end Ricemath_Ht_Conv.Correlation;
