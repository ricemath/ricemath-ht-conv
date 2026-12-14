--  Float constants and comparisons use IEEE arithmetic outside SPARK.

package body Ricemath_Ht_Conv.Numerics
  with SPARK_Mode => Off
is
   function In_Range (Item : Estimate) return Boolean
   is (Item.Name_Length = 0);

   function Checked (Item : Estimate) return Scalar_Result is
   begin
      if In_Range (Item) then
         return (Success, 0, 0, Item.Value);
      end if;
      return
        (Out_Of_Range, Item.Name_Length, 0, Outside_Range (Item.Out_Of_Range));
   end Checked;
end Ricemath_Ht_Conv.Numerics;
