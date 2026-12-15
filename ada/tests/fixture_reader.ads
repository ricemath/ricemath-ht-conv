--  Reader for the tab-separated fixture files of tests/fixtures/.
--  A line that starts with "#" is a comment. The first other line holds
--  the column names. A row with another width raises Format_Error, and
--  the message names the file and the line.

with Ada.Containers.Indefinite_Vectors;
with Ada.Containers.Vectors;

package Fixture_Reader is
   package Field_Vectors is new
     Ada.Containers.Indefinite_Vectors (Natural, String);
   subtype Row is Field_Vectors.Vector;
   package Row_Vectors is new
     Ada.Containers.Vectors (Natural, Row, Field_Vectors."=");

   type Table is record
      Columns : Row;
      Rows    : Row_Vectors.Vector;
   end record;

   --  What a replay did. Worst is the largest route O error in units of
   --  eps * scale of its row.
   type Report is record
      Rows         : Natural := 0;
      Error_Rows   : Natural := 0;
      Flagged_Rows : Natural := 0;
      X_Rows       : Natural := 0;
      Mono_Steps   : Natural := 0;
      Worst        : Long_Float := 0.0;
   end record;

   Format_Error : exception;

   function Read (Path : String) return Table;

   --  Index of a column; raises Format_Error when it is absent.
   function Col (Item : Table; Name : String) return Natural;

   --  A number field: nan, inf, -inf or decimal text.
   function Number (Field : String) return Long_Float;
end Fixture_Reader;
