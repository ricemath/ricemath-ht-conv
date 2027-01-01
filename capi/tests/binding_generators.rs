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
print('deferred forms omitted; unknown types and orphan forms rejected')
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
