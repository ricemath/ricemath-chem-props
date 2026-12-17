--  Caller coefficient records: one text line each, checked, then evaluated.
--  A port of src/loader.rs. No property data is included.
--  SPARK_Mode is Off: numbers are read and correlations use float arithmetic.

with Ricemath_Chem_Props.Compound;

generic
   type Real is digits <>;
package Ricemath_Chem_Props.Loader with SPARK_Mode => Off is
   package N is new Numbers (Real);
   subtype Result is N.Result;
   type Coefficients is array (1 .. 8) of Long_Float;

   --  A checked record. T in K. Coefficient (1 .. Count) are in the order
   --  of the form; the rest are 0. Text is copied from the line.
   type Line_Record (Name_Length, Property_Length : Natural) is record
      Item        : Compound.Compound (Name_Length);
      Property    : String (1 .. Property_Length);
      Kind        : Form;
      Tmin, Tmax  : Long_Float;
      Coefficient : Coefficients;
      Count       : Natural;
   end record;

   type Parse_Status is (Blank, Parsed, Failed);

   type Parse_Result
     (Status                       : Parse_Status;
      Name_Length, Property_Length : Natural;
      Err_Name_Length              : Natural;
      Err_Reason_Length            : Natural)
   is record
      case Status is
         when Blank =>
            null;

         when Parsed =>
            Line : Line_Record (Name_Length, Property_Length);

         when Failed =>
            Err : Error (Invalid_Input, Err_Name_Length, Err_Reason_Length);
      end case;
   end record;

   --  Line: name;inchikey;cid;property;form;tmin;tmax;coefficients.
   --  Fields are trimmed; coefficients are separated by white space.
   --  Formula: none. Units: tmin, tmax in K; coefficients per form.
   --  An empty line, white space only, or a first character '#': Blank.
   --  Invalid_Input in order: fields (not 8), name, inchikey, cid (not a
   --  whole number above 0), form (unknown), tmin (not finite, not above 0),
   --  tmax (not finite, not above tmin), coefficients (wrong count, or an
   --  entry not finite).
   function Parse_Record (Text : String) return Parse_Result;

   --  Formula: the correlation of Rec.Kind (Vapor, Dippr, Nasa), computed in
   --  Long_Float, then rounded once to Real. Units: t in K; the result in
   --  the units of the form (nasa7: cp/R; shomate: cp in J/(mol K)).
   --  Invalid_Input: t finite and above 0, then t in [tmin, tmax] (named t),
   --  then the errors of the form. No_Value: result not a finite normal Real.
   function Record_Eval (Rec : Line_Record; T : Real) return Result;
end Ricemath_Chem_Props.Loader;
