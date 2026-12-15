with Dome_Levy_Cases;
procedure Test_Dome_Levy with SPARK_Mode => Off is --  Test float arithmetic.
   package F64 is new Dome_Levy_Cases (Long_Float);
   package F32 is new Dome_Levy_Cases (Float);
begin
   F64.Run ("tests/fixtures/cases.tsv");
   F32.Run ("tests/fixtures/cases_f32.tsv");
end Test_Dome_Levy;
