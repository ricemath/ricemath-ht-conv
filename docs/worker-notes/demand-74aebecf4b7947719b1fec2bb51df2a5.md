I will add the Ada crate, public error and result types, and AUnit tests.
I will use the Rust API as the definition and the Go port as a layout guide.
I will add all Ada gate steps and keep their build outputs under target/ada.
I will run the focused checks and the repository gate, and record tool limits.
The initial AUnit build failed because the library project did not exist, as expected; the first implementation is now ready to compile.
The strict compile found indefinite-record defaults and a generic bit-width issue; I removed the defaults and now construct NaN through a fixed IEEE double representation.
