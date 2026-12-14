package main;
use 5.020;
use strict;
use warnings;
use Carp       qw(croak);
use File::Path qw(make_path);
use File::Spec;
use File::Temp             qw(tempdir);
use version                ();
use Math::RiceMath::HtConv ();
require Test2::V0;
Test2::V0->import();

# Given a CPAN version, when parsed, then it is strict and matches this release.
ok( version::is_strict($Math::RiceMath::HtConv::VERSION), 'strict CPAN version' );
is( $Math::RiceMath::HtConv::VERSION, 'v0.1.1', 'release version' );

# Given each platform, when names are selected, then its native suffix is used.
is( [ Math::RiceMath::HtConv::library_filenames('linux') ],
    ['libricemath_ht_conv_capi.so'],
    'Linux filename'
);
is( [ Math::RiceMath::HtConv::library_filenames('darwin') ],
    ['libricemath_ht_conv_capi.dylib'],
    'macOS filename'
);
is( [ Math::RiceMath::HtConv::library_filenames('MSWin32') ],
    [qw(ricemath_ht_conv_capi.dll libricemath_ht_conv_capi.dll)],
    'Windows filenames'
);

# Given an explicit missing file, when resolving, then no fallback hides the error.
{
    local $ENV{RICEMATH_HTCONV_LIB} = File::Spec->catfile( tempdir( CLEANUP => 1 ), 'missing' );
    my $err = eval { Math::RiceMath::HtConv::FFI::library_path(); 1 } ? undef : $@;
    isa_ok( $err, ['Math::RiceMath::HtConv::Error::LibraryNotFound'], 'missing override' );
    like( "$err", qr/RICEMATH_HTCONV_LIB/xms, 'error names override' );
    like(
        "$err",
        qr{https://github[.]com/ricemath/ricemath-ht-conv/releases}xms,
        'error links native archives'
    );
}

# Given installed candidates, when searching, then each tier has fixed precedence.
{
    local $ENV{RICEMATH_HTCONV_LIB}  = q{};
    local $ENV{RICEMATH_HT_CONV_LIB} = q{};
    my $temp    = tempdir( CLEANUP => 1 );
    my ($name)  = Math::RiceMath::HtConv::library_filenames($^O);
    my $share   = File::Spec->catdir( $temp, 'auto',   'share', 'dist', 'Math-RiceMath-HtConv' );
    my $release = File::Spec->catdir( $temp, 'target', 'release' );
    make_path( $share, $release );
    my @paths = (
        File::Spec->catfile( $temp,    'alien' ),
        File::Spec->catfile( $share,   $name ),
        File::Spec->catfile( $temp,    'checklib' ),
        File::Spec->catfile( $temp,    $name ),
        File::Spec->catfile( $release, $name )
    );

    for my $path (@paths) {
        open my $fh, '>', $path or croak "Cannot create $path: $!";
        close $fh or croak "Cannot close $path: $!";
    }
    my $alien    = $paths[0];
    my $checklib = $paths[2];
    my $mock     = mock(
        'Math::RiceMath::HtConv',
        override => [
            _alien_library      => sub { return $alien },
            _checklib_library   => sub { return $checklib },
            library_search_dirs => sub { return ($temp) },
            _repo_dir           => sub { return $temp },
        ]
    );
    local @INC = ( $temp, @INC );
    local $ENV{RICEMATH_HTCONV_LIB} = $paths[4];
    is( Math::RiceMath::HtConv::FFI::library_path(), $paths[4], 'override precedes Alien' );
    local $ENV{RICEMATH_HTCONV_LIB} = q{};
    is( Math::RiceMath::HtConv::FFI::library_path(), $paths[0], 'Alien precedes share directory' );
    $alien = undef;
    is( Math::RiceMath::HtConv::FFI::library_path(), $paths[1], 'share precedes CheckLib' );
    unlink $paths[1] or croak 'Cannot remove temporary share library';
    is( Math::RiceMath::HtConv::FFI::library_path(), $paths[2], 'CheckLib precedes system scan' );
    $checklib = undef;
    is( Math::RiceMath::HtConv::FFI::library_path(), $paths[3], 'system scan precedes checkout' );
    unlink $paths[3] or croak 'Cannot remove temporary system library';
    is( Math::RiceMath::HtConv::FFI::library_path(), $paths[4], 'checkout fallback' );
    unlink $paths[4] or croak 'Cannot remove temporary checkout library';
    my $err = eval { Math::RiceMath::HtConv::FFI::library_path(); 1 } ? undef : $@;
    isa_ok( $err, ['Math::RiceMath::HtConv::Error::LibraryNotFound'], 'no candidates' );
    like( "$err", qr/\Q$name\E/xms, 'failure names platform library' );
}

# Given optional providers, when loaded, then only existing library files are accepted.
{
    my $temp = tempdir( CLEANUP => 1 );
    my $file = File::Spec->catfile( $temp, 'optional-library' );
    open my $fh, '>', $file or croak "Cannot create $file: $!";
    close $fh or croak "Cannot close $file: $!";
    local $INC{'Alien/RiceMath.pm'} = __FILE__;
    local $INC{'FFI/CheckLib.pm'}   = __FILE__;
    my $alien = mock(
        'Alien::RiceMath',
        add => [
            dynamic_libs => sub {
                return ( File::Spec->catfile( $temp, 'absent' ), $file );
            }
        ]
    );
    my $checklib = mock(
        'FFI::CheckLib',
        add => [
            find_lib => sub {
                my %args = @_;
                is( $args{lib}, 'ricemath_ht_conv_capi', 'CheckLib library name' );
                return $file;
            }
        ]
    );
    is( scalar Math::RiceMath::HtConv->can('_alien_library')->(), $file, 'Alien existing file' );
    is( scalar Math::RiceMath::HtConv->can('_checklib_library')->(),
        $file, 'CheckLib existing file' );
    unlink $file or croak 'Cannot remove temporary provider library';
    is( scalar Math::RiceMath::HtConv->can('_alien_library')->(),
        undef, 'Alien missing files ignored' );
    is( scalar Math::RiceMath::HtConv->can('_checklib_library')->(),
        undef, 'CheckLib missing file ignored' );
}

# Given platform search variables, when expanded, then the proper separator is used.
{
    local $ENV{PATH} = 'first;second';
    is( [ Math::RiceMath::HtConv::library_search_dirs('MSWin32') ],
        [qw(first second /usr/local/lib /usr/lib /opt/homebrew/lib)],
        'Windows path scan'
    );
    local $ENV{LD_LIBRARY_PATH}   = 'first:second';
    local $ENV{DYLD_LIBRARY_PATH} = 'third';
    is( [ Math::RiceMath::HtConv::library_search_dirs('darwin') ],
        [qw(first second third /usr/local/lib /usr/lib /opt/homebrew/lib)],
        'Unix path scan'
    );
}

# Given a native installation, when public functions run, then results and errors are usable.
my $native = eval { Math::RiceMath::HtConv::FFI::library_path() };
SKIP: {
    skip( 'native library not installed; see release archives', 4 ) if !defined $native;
    my $result = Math::RiceMath::HtConv::hausen_nusselt( 1000, 1, 0.008 );
    ok( $result->{value} > 0, 'positive laminar Nusselt number' );
    is( $result->{out_of_range}, 0, 'laminar input is in range' );
    ok( Math::RiceMath::HtConv::petukhov_friction_factor(1e4)->{value} > 0,
        'positive friction factor' );
    my $err = eval { Math::RiceMath::HtConv::hausen_nusselt( -1, 1, 0.008 ); 1 } ? undef : $@;
    isa_ok( $err, ['Math::RiceMath::HtConv::Error::InvalidInput'], 'FFI input exception' );
}
note('No native library found; live FFI checks skipped') if !defined $native;

done_testing();
1;
