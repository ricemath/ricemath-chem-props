--  Measured numbers: a value with a standard deviation, and the result record
--  of a call that takes them. A plain call needs none of this unit.
--  Output variance = sum over i and j of g(i) g(j) u(i) u(j) r(i,j).
--  SPARK_Mode is Off: propagation uses float arithmetic.

generic
   type Real is digits <>;
package Ricemath_Chem_Props.Uncertain with SPARK_Mode => Off is

   --  A value and its standard deviation. A Std_Dev of 0.0 is an exact input.
   type Measured is record
      Value   : Real;
      Std_Dev : Real;
   end record;

   function Exact (Value : Real) return Measured
   is (Value => Value, Std_Dev => 0.0);

   type Gradient_Array is array (Positive range <>) of Real;
   type Matrix is array (Positive range <>, Positive range <>) of Real;

   --  Raised for an invalid Std_Dev (the message names std_dev), for a bad
   --  correlation matrix, and for every error of the plain function.
   Uncertain_Error : exception;

   --  Raised when a caller reads a value that the call could not give.
   Unavailable_Value : exception;

   type Note_Kind is (No_Note, Near_Limit, Unavailable);

   --  What the call tells about one output.
   type Note is record
      Kind        : Note_Kind := No_Note;
      Text_Length : Natural := 0;
      Text        : String (1 .. 96) := [others => ' '];
   end record;

   --  "", "near_limit: <input>" or "unavailable: <reason>".
   function Image (N : Note) return String;

   --  One output: the value, its standard deviation and its note.
   type Output is private;

   function Available (O : Output) return Boolean;
   --  Both raise Unavailable_Value when the output is not available.
   function Value (O : Output) return Real;
   function Std_Dev (O : Output) return Real;
   function Note_Of (O : Output) return Note;

   --  An output and its gradient: one entry for each input, in plain order.
   type Propagated (Count : Positive) is record
      Result   : Output;
      Gradient : Gradient_Array (1 .. Count);
   end record;

   --  Inputs for the engine (used by the correlation units of this library).
   type Measured_Array is array (Positive range <>) of Measured;

   --  Std_Dev of the output: sqrt (sum g(i) g(j) u(i) u(j) r(i,j)).
   --  Raises Uncertain_Error for a bad Std_Dev or matrix. R may be null.
   type Matrix_Access is access constant Matrix;

   procedure Check (Inputs : Measured_Array; R : Matrix_Access);

   function Combine
     (Nominal  : Real;
      Gradient : Gradient_Array;
      Inputs   : Measured_Array;
      R        : Matrix_Access;
      Near     : String;
      Pole     : String := "") return Propagated
   with
     Pre =>
       Gradient'First = 1
       and then Inputs'First = 1
       and then Gradient'Length = Inputs'Length;
   --  Near: name of an input within two deviations of its limit, or "".
   --  Pole: reason text when the output is unavailable, or "".

   --  The engine for a function with a Measured form. Exact inputs only: no
   --  note and a zero Std_Dev. A gradient entry that is not finite: an
   --  unavailable output. Otherwise as Combine. Gradient is Long_Float.
   function Build
     (Nominal  : Real;
      Gradient : Gradient_Array;
      Inputs   : Measured_Array;
      R        : Matrix_Access;
      Near     : String;
      Pole     : String := "") return Propagated
   with
     Pre =>
       Gradient'First = 1
       and then Inputs'First = 1
       and then Gradient'Length = Inputs'Length;

   --  True when X - 2 S is below Low.
   function Below (X, S, Low : Long_Float) return Boolean
   is (X - 2.0 * S < Low);

   --  Linear spread of a combination c(i) x(i), using the same rules.
   function Linear_Std_Dev
     (C : Gradient_Array; Inputs : Measured_Array; R : Matrix_Access)
      return Long_Float;

private
   type Output is record
      Is_Available : Boolean := False;
      Nominal      : Real := 0.0;
      Deviation    : Real := 0.0;
      Info         : Note;
   end record;
end Ricemath_Chem_Props.Uncertain;
