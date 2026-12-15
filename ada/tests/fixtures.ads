with Ada.Containers.Vectors;
with Ada.Strings.Unbounded;
with Ricemath_Plates_Shells;

--  Test support. File errors include the physical line number.

package Fixtures
  with SPARK_Mode => Off  --  test file IO and float arithmetic
is
   use Ada.Strings.Unbounded;
   Tab    : constant Character := Character'Val (9);
   Header : constant String :=
     "function"
     & Tab
     & "method"
     & Tab
     & "case"
     & Tab
     & "args"
     & Tab
     & "index"
     & Tab
     & "error"
     & Tab
     & "o"
     & Tab
     & "scale"
     & Tab
     & "k"
     & Tab
     & "x";
   type Number_Kind is
     (Missing, Finite, Not_A_Number, Positive_Infinity, Negative_Infinity);
   type Number is record
      Kind  : Number_Kind := Missing;
      Value : Long_Float := 0.0;
   end record;
   package Numbers is new Ada.Containers.Vectors (Positive, Number);
   type Row is record
      Function_Name, Method, Label_Name, Error_Name : Unbounded_String;
      Args                                          : Numbers.Vector;
      Index, Line                                   : Natural := 0;
      Oracle, Scale, K, X                           : Number;
   end record;
   function Parse_Number (Text : String) return Number;
   procedure Read (Path : String; Visit : not null access procedure (R : Row));

   generic
      type Real is digits <>;
   package Replays is
      subtype Value_Index is Natural range 0 .. 4;
      type Values is array (Value_Index) of Real;
      type Outcome is record
         Data    : Values := [others => 0.0];
         Length  : Natural range 0 .. 5 := 0;
         Failure : Ricemath_Plates_Shells.Error;
      end record;
      type Report is record
         Rows, Error_Rows, X_Rows, Failures : Natural := 0;
         Worst                              : Long_Float := 0.0;
      end record;
      procedure Compare (R : Row; Got : Outcome; Stats : in out Report);
      --  Same O and X bounds and error-name matching as tests/common/mod.rs.
      function Replay
        (Path, Function_Name, Method : String;
         Evaluate                    :
           not null access function (R : Row) return Outcome) return Report;
   end Replays;
end Fixtures;
