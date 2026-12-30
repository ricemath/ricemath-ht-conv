step "each language has each function of the C header (with self-test and library names)"
python3 -I tools/check_language_functions.py --self-test
python3 -I tools/check_language_functions.py
python3 -I tools/check_language_functions.py --exports target/release/libricemath_ht_conv_capi.so
