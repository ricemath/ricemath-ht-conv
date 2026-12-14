package main;
use 5.020;
use strict;
use warnings;
use File::Spec;
use File::Temp qw(tempdir);
use version ();
use Math::RiceMath::HtConv ();
require Test2::V0;
Test2::V0->import();

# Given a CPAN version, when parsed, then it is strict and matches this release.
ok( version::is_strict($Math::RiceMath::HtConv::VERSION), 'strict CPAN version' );
is( $Math::RiceMath::HtConv::VERSION, 'v0.1.1', 'release version' );

# Given each platform, when names are selected, then its native suffix is used.
is( [ Math::RiceMath::HtConv::_library_names('linux') ],
    ['libricemath_ht_conv_capi.so'], 'Linux filename' );
is( [ Math::RiceMath::HtConv::_library_names('darwin') ],
    ['libricemath_ht_conv_capi.dylib'], 'macOS filename' );
is( [ Math::RiceMath::HtConv::_library_names('MSWin32') ],
    [qw(ricemath_ht_conv_capi.dll libricemath_ht_conv_capi.dll)], 'Windows filenames' );

# Given an explicit missing file, when resolving, then no fallback hides the error.
{
    local $ENV{RICEMATH_HTCONV_LIB} = File::Spec->catfile( tempdir( CLEANUP => 1 ), 'missing' );
    my $err = eval { Math::RiceMath::HtConv::FFI::library_path(); 1 } ? undef : $@;
    isa_ok( $err, ['Math::RiceMath::HtConv::Error::LibraryNotFound'], 'missing override' );
    like( "$err", qr/RICEMATH_HTCONV_LIB/xms, 'error names override' );
    like( "$err", qr{https://github[.]com/ricemath/ricemath-ht-conv/releases}xms,
        'error links native archives' );
}

done_testing();
1;
