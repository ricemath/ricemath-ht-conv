with Ada.Text_IO;
with AUnit.Assertions;
with Ricemath_Ht_Conv;
with Ricemath_Ht_Conv.Single;
with Ricemath_Ht_Conv.Double;
with Ricemath_Ht_Conv.Numerics;

package body Api_Tests is
   use AUnit.Assertions;
   use Ricemath_Ht_Conv;

   generic
      with package Numbers is new Numerics (<>);
   procedure Check_Numbers
     (Expected_Epsilon, Expected_Max, Expected_Min : Long_Float;
      Expected_Mantissa                            : Positive);

   procedure Check_Numbers
     (Expected_Epsilon, Expected_Max, Expected_Min : Long_Float;
      Expected_Mantissa                            : Positive)
   is
      use Numbers;
      Inside  : constant Estimate := (0, Two, "");
      Outside : constant Estimate := (2, Two, "ra");
   begin
      Assert
        (Zero = 0.0 and One = 1.0 and Two = 2.0 and Half = 0.5,
         "exact Rust constants");
      Assert (Epsilon = Real_Type (Expected_Epsilon), "Rust epsilon");
      Assert (Max = Real_Type (Expected_Max), "Rust largest finite value");
      Assert (Min_Positive = Real_Type (Expected_Min), "Rust smallest normal");
      Assert (Mantissa_Digits = Expected_Mantissa, "Rust mantissa bits");
      Assert (In_Range (Inside), "unflagged estimate");
      Assert (Checked (Inside).Value = Two, "checked value");
      Assert (not In_Range (Outside), "flagged estimate");
      Assert
        (Checked (Outside).Fault.Kind = Out_Of_Range, "checked range error");
      Assert
        (Display (Checked (Outside).Fault)
         = "ra is outside the validity range of the correlation",
         "checked error name");
      Assert (not Nan'Valid, "Rust quiet NaN");
   end Check_Numbers;

   procedure Check_Single is new Check_Numbers (Single);
   procedure Check_Double is new Check_Numbers (Double);

   procedure Check_Api (Test : in out Fixture) is
      pragma Unreferenced (Test);
      File  : Ada.Text_IO.File_Type;
      Found : Boolean := False;
   begin
      Ada.Text_IO.Open (File, Ada.Text_IO.In_File, "Cargo.toml");
      while not Ada.Text_IO.End_Of_File (File) loop
         declare
            Line : constant String := Ada.Text_IO.Get_Line (File);
         begin
            if Line = "version = """ & Version & """" then
               Found := True;
            end if;
         end;
      end loop;
      Ada.Text_IO.Close (File);
      Assert (Found, "Version equals Cargo.toml");
      Assert
        (Display (Invalid ("re", "must be finite and greater than 0"))
         = "invalid input re: must be finite and greater than 0",
         "Rust InvalidInput text");
      Assert
        (Display (Invalid ("ra", "must be finite and at least 0"))
         = "invalid input ra: must be finite and at least 0",
         "Rust zero-allowed text");
      Assert
        (Display
           (No_Result
              ("the correlation gives no finite value "
               & "greater than 0 here"))
         = "no value: the correlation gives no finite value "
           & "greater than 0 here",
         "Rust NoValue text");
      Assert
        (Display (Outside_Range ("pr"))
         = "pr is outside the validity range of the correlation",
         "Rust OutOfRange text");
      Assert
        (Display (Invalid ("", "")) = "invalid input : ",
         "empty Rust error fields");
      Assert (Display (No_Result ("")) = "no value: ", "empty reason");
      Check_Single
        (1.1920928955078125E-7,
         3.4028234663852886E38,
         1.1754943508222875E-38,
         24);
      Check_Double
        (2.220446049250313E-16,
         1.7976931348623157E308,
         2.2250738585072014E-308,
         53);
   end Check_Api;
end Api_Tests;
