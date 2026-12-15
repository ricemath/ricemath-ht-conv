with Ada.Text_IO;
with Ada.Unchecked_Conversion;
with Interfaces;

package body Fixture_Reader is
   use type Ada.Containers.Count_Type;
   function To_Long is new
     Ada.Unchecked_Conversion (Interfaces.Unsigned_64, Long_Float);
   Tab : constant Character := Character'Val (9);

   function Split (Line : String) return Row;
   function Split (Line : String) return Row is
      Result : Row;
      First  : Positive := Line'First;
   begin
      for I in Line'Range loop
         if Line (I) = Tab then
            Result.Append (Line (First .. I - 1));
            First := I + 1;
         end if;
      end loop;
      Result.Append (Line (First .. Line'Last));
      return Result;
   end Split;

   function Read (Path : String) return Table is
      File   : Ada.Text_IO.File_Type;
      Result : Table;
      Number : Natural := 0;
      Header : Boolean := True;
   begin
      Ada.Text_IO.Open (File, Ada.Text_IO.In_File, Path);
      while not Ada.Text_IO.End_Of_File (File) loop
         declare
            Line : constant String := Ada.Text_IO.Get_Line (File);
         begin
            Number := Number + 1;
            if Line'Length = 0 or else Line (Line'First) /= '#' then
               declare
                  Fields : constant Row := Split (Line);
               begin
                  if Header then
                     Result.Columns := Fields;
                     Header := False;
                  elsif Fields.Length /= Result.Columns.Length then
                     raise Format_Error
                       with
                         Path
                         & ":"
                         & Natural'Image (Number)
                         & ": got"
                         & Ada.Containers.Count_Type'Image (Fields.Length)
                         & " fields, want"
                         & Ada.Containers.Count_Type'Image
                             (Result.Columns.Length);
                  else
                     Result.Rows.Append (Fields);
                  end if;
               end;
            end if;
         end;
      end loop;
      Ada.Text_IO.Close (File);
      return Result;
   exception
      when others =>
         if Ada.Text_IO.Is_Open (File) then
            Ada.Text_IO.Close (File);
         end if;
         raise;
   end Read;

   function Col (Item : Table; Name : String) return Natural is
   begin
      for I in Item.Columns.First_Index .. Item.Columns.Last_Index loop
         if Item.Columns (I) = Name then
            return I;
         end if;
      end loop;
      raise Format_Error with "no column " & Name;
   end Col;

   function Number (Field : String) return Long_Float is
   begin
      if Field = "nan" then
         return To_Long (16#7FF8_0000_0000_0000#);
      elsif Field = "inf" then
         return To_Long (16#7FF0_0000_0000_0000#);
      elsif Field = "-inf" then
         return To_Long (16#FFF0_0000_0000_0000#);
      end if;
      return Long_Float'Value (Field);
   end Number;
end Fixture_Reader;
