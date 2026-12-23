with AUnit.Assertions;
with Ada.Containers;
with Ada.Containers.Indefinite_Vectors;
with Ada.Strings.Fixed;
with Ada.Text_IO;
with Heat_Example;

--  Checks docs/ada.md: the example code, the example output and one section
--  for each public function of the Ada library.

procedure Docs_Tests is
   use AUnit.Assertions;
   use type Ada.Containers.Count_Type;
   package Lines is new Ada.Containers.Indefinite_Vectors (Natural, String);
   Page : constant String := "docs/ada.md";

   function Read (Path : String) return Lines.Vector;
   function Read (Path : String) return Lines.Vector is
      File   : Ada.Text_IO.File_Type;
      Result : Lines.Vector;
   begin
      Ada.Text_IO.Open (File, Ada.Text_IO.In_File, Path);
      while not Ada.Text_IO.End_Of_File (File) loop
         Result.Append (Ada.Text_IO.Get_Line (File));
      end loop;
      Ada.Text_IO.Close (File);
      return Result;
   end Read;

   function Split (Text : String) return Lines.Vector;
   function Split (Text : String) return Lines.Vector is
      Result : Lines.Vector;
      First  : Positive := Text'First;
   begin
      for I in Text'Range loop
         if Text (I) = ASCII.LF then
            Result.Append (Text (First .. I - 1));
            First := I + 1;
         end if;
      end loop;
      if First <= Text'Last then
         Result.Append (Text (First .. Text'Last));
      end if;
      return Result;
   end Split;

   --  The lines of the fenced block that follows the marker line.
   function Block (Doc : Lines.Vector; Marker : String) return Lines.Vector;
   function Block (Doc : Lines.Vector; Marker : String) return Lines.Vector is
      Result : Lines.Vector;
      I      : Natural := 0;
   begin
      while I <= Doc.Last_Index and then Doc (I) /= Marker loop
         I := I + 1;
      end loop;
      Assert (I <= Doc.Last_Index, Page & " has no marker " & Marker);
      I := I + 2;
      while I <= Doc.Last_Index and then Doc (I) /= "```" loop
         Result.Append (Doc (I));
         I := I + 1;
      end loop;
      return Result;
   end Block;

   procedure Same (Name : String; Doc, Real : Lines.Vector);
   procedure Same (Name : String; Doc, Real : Lines.Vector) is
   begin
      for I in 0 .. Natural'Min (Doc.Last_Index, Real.Last_Index) loop
         Assert
           (Doc (I) = Real (I),
            Page
            & " "
            & Name
            & " line"
            & Natural'Image (I + 1)
            & " differs: "
            & Doc (I));
      end loop;
      Assert
        (Doc.Length = Real.Length,
         Page & " " & Name & " has a different number of lines");
   end Same;

   procedure Check_Functions (Doc : Lines.Vector);
   procedure Check_Functions (Doc : Lines.Vector) is
      Modules : constant Lines.Vector :=
        ["fin",
         "annulus",
         "cylinder_sphere",
         "enclosure",
         "flat_plate",
         "horizontal_plate",
         "internal_classic",
         "internal_laminar",
         "internal_turbulent",
         "natural_external",
         "tube_bank"];
      Prefix  : constant String := "   function ";
      Count   : Natural := 0;
   begin
      for Module of Modules loop
         for Row of Read ("ada/src/ricemath_ht_conv-" & Module & ".ads") loop
            if Row'Length > Prefix'Length
              and then Row (Row'First .. Row'First + Prefix'Length - 1)
                       = Prefix
            then
               declare
                  Rest  : constant String :=
                    Row (Row'First + Prefix'Length .. Row'Last);
                  Stop  : constant Natural :=
                    Ada.Strings.Fixed.Index (Rest, " ");
                  Name  : constant String :=
                    (if Stop = 0 then Rest else Rest (Rest'First .. Stop - 1));
                  Found : Boolean := False;
               begin
                  for Line of Doc loop
                     Found := Found or else Line = "### " & Name;
                  end loop;
                  Count := Count + 1;
                  Assert
                    (Found or else Name = "Row_Factor",
                     Page & " has no section for " & Name);
               end;
            end if;
         end loop;
      end loop;
      Assert (Count >= 50, "found the public functions of the library");
   end Check_Functions;

   --  The Alire index shows these fields (owner decision D70).
   procedure Check_Alire (Toml : Lines.Vector);
   procedure Check_Alire (Toml : Lines.Vector) is
      Needed : constant Lines.Vector :=
        ["description = ",
         "long-description = ",
         "website = ",
         "authors = [""Kevin J. Rice""]",
         "maintainers = [""Kevin J. Rice <info@ricemath.com>""]",
         "licenses = ",
         "tags = ",
         "maintainers-logins = [""justanyone""]"];
   begin
      for Field of Needed loop
         declare
            Found : Boolean := False;
         begin
            for Line of Toml loop
               Found :=
                 Found
                 or else (Line'Length >= Field'Length
                          and then Line
                                     (Line'First
                                      .. Line'First + Field'Length - 1)
                                   = Field);
            end loop;
            Assert (Found, "ada/alire.toml has no field " & Field);
         end;
      end loop;
      for Line of Toml loop
         if Line'Length > 14
           and then Line (Line'First .. Line'First + 13) = "description = "
         then
            Assert
              (Line'Length - 16 <= 72,
               "the description has more than 72 characters");
         end if;
      end loop;
   end Check_Alire;

   Doc : constant Lines.Vector := Read (Page);
begin
   Same
     ("example code",
      Block (Doc, "<!-- code of ada/examples/heat_example.adb -->"),
      Read ("ada/examples/heat_example.adb"));
   Same
     ("example output",
      Block (Doc, "<!-- expected output of ada/examples/run_example.adb -->"),
      Split (Heat_Example.Report));
   Check_Functions (Doc);
   Check_Alire (Read ("ada/alire.toml"));
end Docs_Tests;
