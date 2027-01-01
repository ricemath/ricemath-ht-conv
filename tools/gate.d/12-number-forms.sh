step "Number forms: f64, f32, uncertain, ratio and integer"
python3 -I tools/gen_number_forms.py --check --complete
python3 -I tools/gen_capi_forms.py --check
python3 -I tools/gen_python_forms.py --check
python3 -I tools/wasm/gen_number_forms.py --check

step "Python: generated number-form overloads"
PYTHONPATH=python pyright python/pyrmathhtconv/__init__.pyi python/tests/number_types.py
