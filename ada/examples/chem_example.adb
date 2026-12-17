with Ada.Characters.Latin_1;
with Ada.Long_Float_Text_IO;
with Ada.Strings;
with Ada.Strings.Fixed;
with Ricemath_Chem_Props.Joback;
with Ricemath_Chem_Props.Vapor;
with Ricemath_Chem_Props.Vapor_Cs;

package body Chem_Example is

   use Ricemath_Chem_Props;

   package Vapor is new Ricemath_Chem_Props.Vapor (Long_Float);
   package Joback is new Ricemath_Chem_Props.Joback (Long_Float);
   package Vapor_Cs is new Ricemath_Chem_Props.Vapor_Cs (Long_Float);

   function Image (X : Long_Float) return String is
      Buffer : String (1 .. 24);
   begin
      Ada.Long_Float_Text_IO.Put (Buffer, X, Aft => 3, Exp => 0);
      return Ada.Strings.Fixed.Trim (Buffer, Ada.Strings.Left);
   end Image;

   function Show (Label : String; R : Numeric_Result) return String is
   begin
      if R.Ok then
         return Label & " = " & Image (R.Item) & Ada.Characters.Latin_1.LF;
      else
         return
           Label & " failed: " & Message (R.Err) & Ada.Characters.Latin_1.LF;
      end if;
   end Show;

   function Report return String is
      Antoine : constant Numeric_Result :=
        Vapor.N.Pack (Vapor.Antoine_Pressure (8.0, 1_700.0, -40.0, 350.0));
      Tb      : constant Numeric_Result :=
        Joback.N.Pack (Joback.Joback_Tb (100.0));
      Lee     : constant Numeric_Result :=
        Vapor_Cs.N.Pack
          (Vapor_Cs.Lee_Kesler_Pressure (500.0, 3.0e6, 0.25, 400.0));
      Bad     : constant Numeric_Result :=
        Vapor.N.Pack (Vapor.Antoine_Pressure (8.0, 1_700.0, -40.0, 40.0));
   begin
      return
        Show ("antoine_pressure", Antoine)
        & Show ("joback_tb", Tb)
        & Show ("lee_kesler_pressure", Lee)
        & Show ("antoine_pressure (t + c = 0)", Bad);
   end Report;

end Chem_Example;
