step "assistant: docs/assistant/ has an entry for each function, true examples and questions that find them"
PYTHONPATH=python PYTHONDONTWRITEBYTECODE=1 RICEMATH_HT_CONV_LIB="$PWD/target/release/libricemath_ht_conv_capi.so" python3 tools/check_assistant.py pyrmathhtconv --self-test
PYTHONPATH=python PYTHONDONTWRITEBYTECODE=1 RICEMATH_HT_CONV_LIB="$PWD/target/release/libricemath_ht_conv_capi.so" python3 tools/check_assistant.py pyrmathhtconv
