with Ricemath_Ht_Conv.Float_Ops;

package body Ricemath_Ht_Conv.Correlation is
   package Ops is new Float_Ops (Real_Type);
   function Validate
     (A, B, D      : Real_Type;
      First, Third : String := "";
      Annulus      : Boolean := False) return Estimate_Result
   is
      type Values is array (1 .. 3) of Real_Type;
      V : constant Values := [A, B, D];
   begin
      for I in V'Range loop
         declare
            Name        : constant String :=
              (if I = 1 then First elsif I = 2 then "pr" else Third);
            Lower       : constant Real_Type :=
              (if Annulus and I = 3 then One else Zero);
            Nonnegative : constant Boolean := Annulus and I = 1;
            Reason      : constant String :=
              "must be finite and "
              & (if Nonnegative
                 then "at least 0"
                 elsif Lower = One
                 then "greater than 1"
                 else "greater than 0");
         begin
            if Name /= ""
              and then (not Ops.Is_Finite (V (I))
                        or else (if Nonnegative
                                 then not (V (I) >= Lower)
                                 else not (V (I) > Lower)))
            then
               return
                 (Invalid_Input,
                  Name'Length,
                  Reason'Length,
                  Invalid (Name, Reason));
            end if;
         end;
      end loop;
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
