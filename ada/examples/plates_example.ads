package Plates_Example is

   type Line_Writer is access procedure (Text : String);

   --  Calls Put once for each output line of the example.
   procedure Run (Put : not null Line_Writer);

end Plates_Example;
