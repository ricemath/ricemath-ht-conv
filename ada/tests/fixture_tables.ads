with Ada.Containers.Indefinite_Vectors;
with Ricemath_Ht_Conv;

--  Test arithmetic and IEEE special values are outside SPARK.

package Fixture_Tables
  with SPARK_Mode => Off
is
   package Fields is new Ada.Containers.Indefinite_Vectors (Positive, String);
   package Row_Lists is new
     Ada.Containers.Indefinite_Vectors (Positive, Fields.Vector, Fields."=");
   type Table is record
      Columns : Fields.Vector;
      Rows    : Row_Lists.Vector;
   end record;
   Fixture_Error : exception;
   function Split (Text : String) return Fields.Vector;
   function Read (Path : String) return Table;
   function Column (Data : Table; Name : String) return Natural;
   function Get
     (Data : Table; Row : Fields.Vector; Name : String) return String;
   function Number (Text : String) return Long_Float;
   type Optional_Value (Present : Boolean := False) is record
      case Present is
         when True =>
            Value : Long_Float;

         when False =>
            null;
      end case;
   end record;
   function Optional_Number (Text : String) return Optional_Value;

   generic
      with package Numbers is new Ricemath_Ht_Conv.Numerics (<>);
   package Replays is
      type Arguments is array (Positive range <>) of Numbers.Real_Type;
      type Report is record
         Rows, Error_Rows, Flagged_Rows, X_Rows, Mono_Steps : Natural := 0;
         Worst                                              : Long_Float :=
           0.0;
      end record;
      function Run
        (Data     : Table;
         Name     : String;
         Evaluate :
           not null access function
             (Variant : String; Args : Arguments)
              return Numbers.Estimate_Result) return Report;
   end Replays;
end Fixture_Tables;
