package body Ricemath_Ht_Conv
  with SPARK_Mode => On
is
   function Invalid (Name, Reason : String) return Error
   is (Invalid_Input, Name'Length, Reason'Length, Name, Reason);

   function No_Result (Reason : String) return Error
   is (No_Value, 0, Reason'Length, "", Reason);

   function Outside_Range (Name : String) return Error
   is (Out_Of_Range, Name'Length, 0, Name, "");

   function Display (Fault : Error) return String is
   begin
      case Fault.Kind is
         when Success       =>
            return "";

         when Invalid_Input =>
            return "invalid input " & Fault.Name & ": " & Fault.Reason;

         when No_Value      =>
            return "no value: " & Fault.Reason;

         when Out_Of_Range  =>
            return
              Fault.Name & " is outside the validity range of the correlation";
      end case;
   end Display;

end Ricemath_Ht_Conv;
