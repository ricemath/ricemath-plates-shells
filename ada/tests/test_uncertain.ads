package Test_Uncertain is

   --  Every function that docs/uncertainty-scope.md marks as in scope has an
   --  uncertain form, and the rows of tests/data/uncertain_reference.tsv agree.
   procedure Check_Reference;

   --  Plain calls with literals compile and keep their bits; notes and errors.
   procedure Check_Behaviour;

end Test_Uncertain;
