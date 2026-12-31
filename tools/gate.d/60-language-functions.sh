# Each language has the functions of the C header, or a reason or a gap line for it.
python3 -I tools/check_language_functions.py --self-test
python3 -I tools/check_language_functions.py
python3 -I tools/check_language_functions.py --exports target/release/libricemath_plates_shells_capi.so
