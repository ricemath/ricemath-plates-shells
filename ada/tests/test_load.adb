with Load_Cases;
with Offcentre_Cases;

procedure Test_Load with SPARK_Mode => Off is --  Test float arithmetic.
   package F64 is new Load_Cases (Long_Float);
   package F32 is new Load_Cases (Float);
   package O64 is new Offcentre_Cases (Long_Float);
   package O32 is new Offcentre_Cases (Float);
begin
   O64.Run ("../tests/data/circular_offcentre.tsv", Natural'Last, 432);
   O32.Run ("../tests/data/circular_offcentre.tsv", 200, 288);
   O64.Errors;
   F64.Run ("tests/fixtures/cases.tsv");
   F32.Run ("tests/fixtures/cases_f32.tsv");
end Test_Load;
