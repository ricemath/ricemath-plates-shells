with Ada.Text_IO;
with Plates_Example;

procedure Plates_Example_Main is
   procedure Show (Text : String) is
   begin
      Ada.Text_IO.Put_Line (Text);
   end Show;
begin
   Plates_Example.Run (Show'Access);
end Plates_Example_Main;
