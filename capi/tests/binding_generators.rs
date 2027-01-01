//! Deferred C number forms must not become inputs of another language's generator.

use std::process::Command;

#[test]
fn deferred_forms_are_omitted_without_hiding_unknown_types() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap();
    let output = Command::new("python3")
        .current_dir(root)
        .args([
            "-I",
            "-c",
            r"
import runpy
from pathlib import Path
from tempfile import TemporaryDirectory
plain = 'int32_t rm_htconv_example(double x, rm_htconv_estimate *out, rm_htconv_error_detail *detail);\n'
forms = ''.join(
    f'int32_t rm_htconv_example_{suffix}({kind} x, rm_htconv_estimate *out, rm_htconv_error_detail *detail);\n'
    for suffix, kind in [('ratio', 'rm_ratio'), ('i64', 'int64_t')]
)
for path in ['fortran/tools/gen_binding.py', 'tools/matlab/gen_mex.py', 'cobol/tools/gen_binding.py']:
    module = runpy.run_path(path)
    parse = module['parse']
    assert parse(forms + plain) == parse(plain), path
    for header in [forms, plain.replace('double x', 'unknown_type x')]:
        try:
            parsed = parse(header)
            if path.startswith('fortran/'):
                module['module'](parsed, {})
        except KeyError:
            pass
        else:
            raise AssertionError(f'{path} hid an unsupported type or an orphan form')
checker = runpy.run_path('tools/check_language_functions.py')
with TemporaryDirectory() as temporary:
    root = Path(temporary)
    native = root / 'python/pyo3/src'
    native.mkdir(parents=True)
    (native / 'keep.rs').write_text('rm_htconv_example rm_htconv_example_ratio rm_htconv_example_i64 rm_htconv_example_u rm_htconv_standalone_ratio')
    (root / 'python/wrapper.py').write_text('def example(): pass')
    names = checker['names'](root, 'python')
    assert 'example' in names
    assert 'exampleratio' not in names and 'examplei64' not in names
    assert 'exampleu' in names and 'standaloneratio' in names
print('deferred forms omitted; unknown types, orphan forms and linker-only names rejected')
",
        ])
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
}
