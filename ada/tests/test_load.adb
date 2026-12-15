with Load_Cases;

procedure Test_Load with SPARK_Mode => Off is --  Test float arithmetic.
   package F64 is new Load_Cases (Long_Float);
   package F32 is new Load_Cases (Float);
begin
   F64.Run ("tests/fixtures/cases.tsv");
   F32.Run ("tests/fixtures/cases_f32.tsv");
end Test_Load;
