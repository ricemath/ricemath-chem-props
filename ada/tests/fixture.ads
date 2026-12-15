--  Test code: a reader for the .tsv fixtures of tests/fixtures/, and the replay rules of
--  tests/common/. Comment lines start with "#". The first other line holds the column names.

with Ada.Containers.Indefinite_Vectors;

package Fixture is

   --  A bad file or row. The message names the line.
   Fixture_Error : exception;

   package String_Vectors is new
     Ada.Containers.Indefinite_Vectors (Positive, String);

   package Row_Vectors is new
     Ada.Containers.Indefinite_Vectors
       (Positive, String_Vectors.Vector, String_Vectors."=");

   type Table is record
      Columns : String_Vectors.Vector;
      Rows    : Row_Vectors.Vector;
   end record;

   function Read (Path : String) return Table;

   --  The index of a column, or 0 when absent.
   function Col (T : Table; Name : String) return Natural;

   --  A number: nan, infinities and finite values. "-" and "" are absent.
   procedure Parse_Float
     (Field : String; Value : out Long_Float; Present : out Boolean);

   --  The replay rule of tests/common/: |y - o| <= k * eps * scale. False for NaN.
   function Within
     (Y, O, K, Eps, Scale : Long_Float) return Boolean;

   --  Equal bits, so NaN equals NaN and 0.0 differs from -0.0.
   function Same_Bits (A, B : Long_Float) return Boolean;

   --  The error text of a row matches: "InvalidInput:<name>" or "NoValue".
   function Error_Matches (Want : String; Got_Invalid : Boolean;
                           Got_Name : String) return Boolean;

end Fixture;
