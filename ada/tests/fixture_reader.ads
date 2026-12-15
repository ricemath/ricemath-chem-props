--  Test code: a reader for the .tsv files of tests/fixtures/.
--  Lines that start with '#' are comments. The first other line holds the
--  column names. A row must have as many fields as the header.

with Ada.Containers.Indefinite_Vectors;

package Fixture_Reader is

   package String_Vectors is new
     Ada.Containers.Indefinite_Vectors (Positive, String);

   package Row_Vectors is new
     Ada.Containers.Indefinite_Vectors
       (Positive,
        String_Vectors.Vector,
        String_Vectors."=");

   type Table is record
      Columns : String_Vectors.Vector;
      Rows    : Row_Vectors.Vector;
   end record;

   --  Raised on a bad file. The message names the file and the line.
   Fixture_Error : exception;

   function Read (Path : String) return Table;

   --  The index of a column, or 0 when it is absent.
   function Column (T : Table; Name : String) return Natural;

   --  A number. Accepts nan, inf, -inf and +inf (any case).
   --  Raises Fixture_Error for text that is not a number.
   function To_Float (Field : String) return Long_Float;

   --  True for the field "-", which means: no value.
   function Is_Absent (Field : String) return Boolean;

   --  The list "a,b,c" as numbers. "-" gives an empty list.
   type Float_Array is array (Positive range <>) of Long_Float;
   function To_List (Field : String) return Float_Array;

end Fixture_Reader;
