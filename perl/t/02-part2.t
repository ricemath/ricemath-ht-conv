package main;
use 5.020;
use strict;
use warnings;
use Carp qw(croak);
use File::Spec;
use File::Temp                  qw(tempdir);
use Cwd                         qw(abs_path);
use FindBin                     qw($Bin);
use Math::RiceMath::HtConv      ();
use Math::RiceMath::HtConv::FFI ();
require Test2::V0;
Test2::V0->import();

is( scalar @Math::RiceMath::HtConv::EXPORT_OK, 60, 'all thirty function pairs' );
my $pm = File::Spec->catfile( $Bin, '..', 'lib', 'Math', 'RiceMath', 'HtConv.pm' );
open my $pm_fh, '<', $pm or croak "Cannot open $pm: $!";
my $text = do { local $/ = undef; <$pm_fh> };
close $pm_fh or croak "Cannot close $pm: $!";
my %inputs = (
    ra              => [ 1e5,  1e6 ],
    pr              => [ 0.7,  7 ],
    re              => [ 1e4,  2e4 ],
    diameter_ratio  => [ 2,    3 ],
    pr_wall         => [ 0.7,  7 ],
    viscosity_ratio => [ 1,    2 ],
    h_over_l        => [ 10,   20 ],
    re_c            => [ 1e3,  1e3 ],
    xi_over_x       => [ 0,    0.5 ],
    pe              => [ 0,    1e3 ],
    fd              => [ 0.03, 0.02 ]
);
my @cases;

while ( $text =~ /^ [ ] (\w+), [ ] \w+ [ ] \(([^)]+)\)/xmsg ) {
    my ( $name, @args ) = ( $1, split /, [ ]/xms, $2 );
    for my $single ( 0, 1 ) {
        push @cases, map {
            my $i = $_;
            [ $name, $single, [ map { $inputs{$_}[$i] } @args ] ]
        } 0, 1;
    }
}

# One fresh run of the Rust core supplies the expected bits, independently of the C ABI.
# No reference values are typed or saved as fixtures; f32 comparisons use pack 'f'.
sub core_bits {
    my ($cases) = @_;
    my $dir     = tempdir( CLEANUP => 1 );
    my $source  = File::Spec->catfile( $dir, 'core.rs' );
    my $program
        = "use ricemath_ht_conv::{annulus::*, cylinder_sphere::*, enclosure::*, flat_plate::*, horizontal_plate::*, internal_classic::*}; fn main() {\n";
    for my $case ( @{$cases} ) {
        my ( $name, $single, $args ) = @{$case};
        my $type   = $single ? 'f32' : 'f64';
        my $inputs = join q{,}, map {"${_}_${type}"} @{$args};
        my $value  = $name =~ /unheated/xms ? q{} : '.value';
        $program .= qq{println!("{:x}", ${name}::<$type>($inputs).unwrap()$value.to_bits());\n};
    }
    $program .= "}\n";
    open my $fh, '>', $source or croak "Cannot open $source: $!";
    print {$fh} $program;
    close $fh or croak "Cannot close $source: $!";
    my $manifest = File::Spec->catfile( $dir, 'Cargo.toml' );
    my $root     = abs_path( File::Spec->catdir( $Bin, '..', '..' ) );
    open my $toml, '>', $manifest or croak "Cannot open $manifest: $!";
    print {$toml}
        qq{[workspace]\n[package]\nname = "perl-core-proof"\nversion = "0.0.0"\nedition = "2024"\n[[bin]]\nname = "core"\npath = "core.rs"\n[dependencies]\nricemath-ht-conv = { path = "$root" }\n};
    close $toml or croak "Cannot close $manifest: $!";
    open my $out, '-|', 'nice', '-n', '10', 'cargo', 'run', '--offline', '--quiet', '-j', '2',
        '--manifest-path', $manifest
        or croak 'Cannot run Rust reference';
    my @bits = <$out>;
    close $out or croak 'Rust reference execution failed';
    chomp @bits;
    return \@bits;
}
my $bits = core_bits( \@cases );
my $ffi  = FFI::Platypus->new( api => 2, lib => Math::RiceMath::HtConv::FFI::library_path() );
for my $case (@cases) {
    my ( $name, $single, $input ) = @{$case};
    my $public   = $name . ( $single ? '_f32' : q{} );
    my $result   = Math::RiceMath::HtConv->can($public)->( @{$input} );
    my $format   = $single ? 'f<' : 'd<';
    my $hex      = shift @{$bits};
    my $expected = reverse pack 'H*', ( q{0} x ( ( $single ? 8 : 16 ) - length $hex ) ) . $hex;
    is( pack( $format, $result->{value} ), $expected, "$public matches Rust bits" );
    my @args = @{$input};
    $args[0] = -1;
    my $detail       = Math::RiceMath::HtConv::FFI::Detail->new;
    my $result_class = 'Math::RiceMath::HtConv::FFI::Estimate' . ( $single ? 'F32' : q{} );
    my $out          = $result_class->new;
    my $raw          = $ffi->function(
        "rm_htconv_$public" => [
            ( $single ? 'float' : 'double' ) x @args, "record($result_class)*",
            'record(Math::RiceMath::HtConv::FFI::Detail)*'
        ] => 'sint32'
    );
    my $code = $raw->( @args, $out, $detail );
    my $err  = eval { Math::RiceMath::HtConv->can($public)->(@args); 1 } ? undef : $@;
    isa_ok( $err, ['Math::RiceMath::HtConv::Error::InvalidInput'], $public );
    is( [ map { $err->$_ } qw(status kind kind_name position field reason) ],
        [   $code, 1, 'invalid_input', 0,
            map { unpack 'Z*', $_ } ( $detail->field, $detail->reason )
        ],
        "$public detail"
    );
    is( [ map { $err->$_ } qw(expected found index expected_value found_value) ],
        [ (undef) x 5 ],
        "$public unset numbers"
    );
    Math::RiceMath::HtConv->can($public)->( @{$input} );
    is( $err->status, $code, "$public success preserves exception" );
}
my $err_wrong = eval { Math::RiceMath::HtConv::colburn_nusselt(1); 1 } ? undef : $@;
like( $err_wrong, qr/needs\s2\sarguments/xms, 'wrong argument count croaks' );
{
    local $ENV{RICEMATH_HT_CONV_LIB} = File::Spec->catfile( $Bin, 'no-such-library.so' );
    my $err = eval { Math::RiceMath::HtConv::FFI::library_path(); 1 } ? undef : $@;
    isa_ok( $err, ['Math::RiceMath::HtConv::Error::LibraryNotFound'], 'missing library' );
    like(
        "$err",
        qr/RICEMATH_HT_CONV_LIB.*libricemath_ht_conv_capi/xms,
        'message names both places'
    ) if ref $err;
}

like( $text, qr/^ [ ] .* \b \Q$_\E (?: [,\s] | $ )/xms, "POD for $_" )
    for @Math::RiceMath::HtConv::EXPORT_OK;
done_testing();
1;
