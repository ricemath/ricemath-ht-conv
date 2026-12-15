with Ricemath_Ht_Conv.Float_Ops;

package body Ricemath_Ht_Conv.Checks is
   package Ops is new Float_Ops (Real_Type);

   function Is_Bad (V : Real_Type; Zero_Ok : Boolean) return Boolean
   is (not Ops.Is_Finite (V)
       or else not (if Zero_Ok then V >= Zero else V > Zero));

   function Bad (Name : String; Zero_Ok : Boolean) return Estimate_Result is
      Reason : constant String :=
        (if Zero_Ok
         then "must be finite and at least 0"
         else "must be finite and greater than 0");
   begin
      return
        (Invalid_Input, Name'Length, Reason'Length, Invalid (Name, Reason));
   end Bad;

   function Outside (V : Real_Type; Low, High : Long_Float) return Boolean
   is (not (V >= Ops.From_F64 (Low) and V <= Ops.From_F64 (High)));

   function Finish (Nu : Real_Type; Flag : String) return Estimate_Result is
      Reason : constant String :=
        "the correlation gives no finite value greater than 0 here";
   begin
      if not Ops.Is_Finite (Nu) or else not (Nu > Zero) then
         return (No_Value, 0, Reason'Length, No_Result (Reason));
      end if;
      return (Success, Flag'Length, 0, (Flag'Length, Nu, Flag));
   end Finish;
end Ricemath_Ht_Conv.Checks;
