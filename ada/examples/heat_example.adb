--  Copyright (c) 2026 Kevin J. Rice. MIT OR Apache-2.0.

with Ada.Long_Float_Text_IO;
with Ricemath_Ht_Conv;
with Ricemath_Ht_Conv.Internal_Classic;
with Ricemath_Ht_Conv.Internal_Turbulent;

package body Heat_Example is
   use Ricemath_Ht_Conv;
   use Ricemath_Ht_Conv.Double;
   package Classic is new Ricemath_Ht_Conv.Internal_Classic (Double);
   package Turbulent is new Ricemath_Ht_Conv.Internal_Turbulent (Double);

   function Text (Value : Long_Float) return String;
   function Text (Value : Long_Float) return String is
      Buffer : String (1 .. 24);
   begin
      Ada.Long_Float_Text_IO.Put (Buffer, Value, Aft => 4, Exp => 0);
      for Start in Buffer'Range loop
         if Buffer (Start) /= ' ' then
            return Buffer (Start .. Buffer'Last);
         end if;
      end loop;
      return Buffer;
   end Text;

   function Line (Name : String; Item : Estimate_Result) return String;
   function Line (Name : String; Item : Estimate_Result) return String is
   begin
      if Item.Kind /= Success then
         return Name & " error: " & Display (Item.Fault) & ASCII.LF;
      end if;
      return
        Name
        & ": "
        & Text (Item.Value.Value)
        & "; in range: "
        & Boolean'Image (In_Range (Item.Value))
        & ASCII.LF;
   end Line;

   function Report return String is
   begin
      return
        Line ("colburn", Classic.Colburn_Nusselt (20_000.0, 0.7))
        & Line
            ("dittus-boelter",
             Turbulent.Dittus_Boelter_Nusselt (20_000.0, 0.7, To_Fluid))
        & Line
            ("dittus-boelter",
             Turbulent.Dittus_Boelter_Nusselt (0.0, 0.7, To_Fluid));
   end Report;
end Heat_Example;
