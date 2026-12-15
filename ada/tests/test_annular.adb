with Annular_Cases;

procedure Test_Annular with SPARK_Mode => Off is --  Test float arithmetic.
   package F64 is new Annular_Cases (Long_Float);
   package F32 is new Annular_Cases (Float);
begin
   F64.Run ("tests/fixtures/cases.tsv");
   F32.Run ("tests/fixtures/cases_f32.tsv");
end Test_Annular;
