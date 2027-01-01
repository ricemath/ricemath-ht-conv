step "Number forms: f64, f32, uncertain, ratio and integer"
python3 -I tools/gen_number_forms.py --check --complete
python3 -I tools/gen_capi_forms.py --check
<<<<<<< HEAD
python3 -I tools/gen_python_forms.py --check
=======
python3 -I tools/wasm/gen_number_forms.py --check
>>>>>>> 6179d5af40858b0f70f2ce2bb880bc446ca89b08
