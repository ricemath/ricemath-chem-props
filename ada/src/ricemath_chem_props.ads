--  Chemical property correlations. A port of the Rust crate ricemath-chem-props.
--  An error is a value, not an exception.

package Ricemath_Chem_Props
  with SPARK_Mode => On
is

   Version : constant String := "0.1.1";

   --  The length of a standard InChIKey.
   Inchikey_Len : constant := 27;

   type Error_Kind is (Invalid_Input, No_Value);

   --  Why a function gave no value. Name is empty for No_Value.
   type Error
     (Kind          : Error_Kind;
      Name_Length   : Natural;
      Reason_Length : Natural)
   is record
      Name   : String (1 .. Name_Length);
      Reason : String (1 .. Reason_Length);
   end record;

   function Invalid (Name : String; Reason : String) return Error
   with
     Pre  => Name'First = 1 and then Reason'First = 1,
     Post =>
       Invalid'Result.Kind = Invalid_Input
       and then Invalid'Result.Name = Name
       and then Invalid'Result.Reason = Reason;

   function Absent (Reason : String) return Error
   with
     Pre  => Reason'First = 1,
     Post =>
       Absent'Result.Kind = No_Value and then Absent'Result.Reason = Reason;

   --  The text of the Rust Display of the error.
   function Message (E : Error) return String
   with
     Pre  =>
       (if E.Kind = Invalid_Input
        then
          E.Name_Length <= Positive'Last - 16
          and then E.Reason_Length <= Positive'Last - 16 - E.Name_Length
        else E.Reason_Length <= Positive'Last - 10),
     Post =>
       (if E.Kind = Invalid_Input
        then Message'Result = "invalid input " & E.Name & ": " & E.Reason
        else Message'Result = "no value: " & E.Reason);

   --  The caller's correlation, as in the Rust enum Form.
   type Form is
     (Antoine,
      Wagner25,
      Wagner36,
      Dippr100,
      Dippr101,
      Dippr102,
      Dippr104,
      Dippr105,
      Dippr106,
      Dippr107,
      Nasa7,
      Shomate);

   --  Shared transport of a widened value or its complete error detail.
   --  SPARK_Mode is Off: the result carries float arithmetic.
   type Numeric_Result
     (Ok                         : Boolean;
      Kind                       : Error_Kind;
      Name_Length, Reason_Length : Natural)
   is record
      case Ok is
         when True =>
            Item : Long_Float;

         when False =>
            Err : Error (Kind, Name_Length, Reason_Length);
      end case;
   end record;

   --  SPARK_Mode is Off: checks and conversions use float arithmetic.
   generic
      type Real is digits <>;
   package Numbers with SPARK_Mode => Off is
      type Result
        (Ok                         : Boolean;
         Kind                       : Error_Kind;
         Name_Length, Reason_Length : Natural)
      is record
         case Ok is
            when True =>
               Item : Real;

            when False =>
               Err : Error (Kind, Name_Length, Reason_Length);
         end case;
      end record;
      function Fail (E : Error) return Result;
      function Pack (R : Result) return Numeric_Result;
      function Check
        (Name     : String;
         X        : Long_Float;
         Positive : Boolean := True;
         Limit    : Long_Float := Long_Float'Last) return Numeric_Result;
      function Finish
        (X : Long_Float; Positive : Boolean := True) return Result;
      function Power (X, Y : Long_Float) return Long_Float;
      function Exponential (X : Long_Float) return Long_Float;
      function Ratio
        (X : Long_Float; Hyperbolic_Sine : Boolean) return Long_Float;
   end Numbers;

   --  SPARK_Mode is Off: the generic unit has float arithmetic.
   generic
      type Real is digits <>;
   package Real_Constants with SPARK_Mode => Off is

      --  The Rust constant is an f64. It is built from a Long_Float constant.
      Gas_Constant_64 : constant Long_Float := 8.314_462_618_153_24;

      Gas_Constant : constant Real := Real (Gas_Constant_64);

   end Real_Constants;

end Ricemath_Chem_Props;
