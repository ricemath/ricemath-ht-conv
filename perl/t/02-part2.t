package main;
use 5.020;
use strict;
use warnings;
use Carp qw(croak);
use File::Spec;
use JSON::PP                    qw(decode_json);
use File::Temp                  qw(tempdir);
use Cwd                         qw(abs_path);
use FindBin                     qw($Bin);
use Math::RiceMath::HtConv      ();
use Math::RiceMath::HtConv::FFI ();
require Test2::V0;
Test2::V0->import();

is( scalar @Math::RiceMath::HtConv::EXPORT_OK, 60, 'all thirty function pairs' );
my @cases;
while ( my $row = <DATA> ) {
    my ( $name, @inputs ) = split /\s+/xms, $row;
    for my $single ( 0, 1 ) {
        push @cases, map { [ $name, $single, [ split /,/xms, $_ ] ] } @inputs;
    }
}
# One fresh run of the Rust core supplies the expected bits, independently of the C ABI.
# No reference values are typed or saved as fixtures; f32 comparisons use pack 'f'.
sub core_bits {
    my ($cases) = @_;
    my $dir     = tempdir( CLEANUP => 1 );
    my $source  = File::Spec->catfile( $dir, 'core.rs' );
    my $program = "use ricemath_ht_conv::{annulus::*, cylinder_sphere::*, enclosure::*, flat_plate::*, horizontal_plate::*, internal_classic::*}; fn main() {\n";
    for my $case ( @{$cases} ) {
        my ( $name, $single, $args ) = @{$case};
        my $type   = $single ? 'f32' : 'f64';
        my $inputs = join q{,}, map {"${_}_${type}"} @{$args};
        my $value  = $name =~ /unheated/xms ? q{} : '.value';
        $program
            .= qq{println!("{:x}", ${name}::<$type>($inputs).unwrap()$value.to_bits());\n};
    }
    $program .= "}\n";
    open my $fh, '>', $source or croak "Cannot open $source: $!";
    print {$fh} $program;
    close $fh or croak "Cannot close $source: $!";
    my $manifest = File::Spec->catfile( $dir, 'Cargo.toml' );
    my $root = abs_path( File::Spec->catdir( $Bin, '..', '..' ) );
    open my $toml, '>', $manifest or croak "Cannot open $manifest: $!";
    print {$toml} qq{[workspace]\n[package]\nname = "perl-core-proof"\nversion = "0.0.0"\nedition = "2024"\n[[bin]]\nname = "core"\npath = "core.rs"\n[dependencies]\nricemath-ht-conv = { path = "$root" }\n};
    close $toml or croak "Cannot close $manifest: $!";
    open my $out, '-|', 'nice', '-n', '10', 'cargo', 'run', '--offline', '--quiet', '-j', '2',
        '--manifest-path', $manifest or croak 'Cannot run Rust reference';
    my @bits = <$out>;
    close $out or croak 'Rust reference execution failed';
    chomp @bits;
    return \@bits;
}
my $bits = core_bits( \@cases );
for my $case (@cases) {
    my ( $name, $single, $args ) = @{$case};
    my $public   = $name . ( $single ? '_f32' : q{} );
    my $result   = Math::RiceMath::HtConv->can($public)->( @{$args} );
    my $format   = $single ? 'f<' : 'd<';
    my $hex      = shift @{$bits};
    my $expected = reverse pack 'H*', ( q{0} x ( ( $single ? 8 : 16 ) - length $hex ) ) . $hex;
    is( pack( $format, $result->{value} ), $expected, "$public matches Rust bits" );
}

    my $ffi = FFI::Platypus->new( api => 2, lib => Math::RiceMath::HtConv::FFI::library_path() );
    for my $case (@cases) {
            my ( $name, $single, $input ) = @{$case};
            my $public = $name . ( $single ? '_f32' : q{} );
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
            Math::RiceMath::HtConv->can($public)->(@{$input});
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

# Every exported name has POD.
my $pm = File::Spec->catfile( $Bin, '..', 'lib', 'Math', 'RiceMath', 'HtConv.pm' );
open my $pm_fh, '<', $pm or croak "Cannot open $pm: $!";
my $text = do { local $/ = undef; <$pm_fh> };
close $pm_fh or croak "Cannot close $pm: $!";
like( $text, qr/^ [ ] .* \b \Q$_\E (?: [,\s] | $ )/xms, "POD for $_" )
    for @Math::RiceMath::HtConv::EXPORT_OK;
done_testing();
1;
__DATA__
concentric_cylinders_conductivity_ratio 1e5,0.7,2 1e6,7,3
concentric_spheres_conductivity_ratio 1e5,0.7,2 1e6,7,3
churchill_bernstein_cylinder_nusselt 1e4,0.7 2e4,7
zukauskas_cylinder_nusselt 1e4,0.7,0.7 2e4,7,7
whitaker_sphere_nusselt 1e4,0.7,1 2e4,7,2
hollands_horizontal_enclosure_nusselt 1e5 1e6
globe_dropkin_horizontal_enclosure_nusselt 1e5,0.7 1e6,7
catton_vertical_enclosure_nusselt 1e5,0.7,10 1e6,7,20
macgregor_emery_vertical_enclosure_nusselt 1e5,0.7,10 1e6,7,20
flat_plate_laminar_local_nusselt 1e4,0.7 2e4,7
flat_plate_laminar_average_nusselt 1e4,0.7 2e4,7
flat_plate_turbulent_local_nusselt 1e6,0.7 2e6,7
flat_plate_mixed_average_nusselt 1e6,0.7,5e5 2e6,7,5e5
churchill_ozoe_flat_plate_local_nusselt 1e4,0.7 2e4,7
horizontal_plate_upper_hot_nusselt 1e5 1e6
horizontal_plate_lower_hot_nusselt 1e5 1e6
sieder_tate_turbulent_nusselt 1e6,0.7,1 2e6,7,2
colburn_nusselt 1e4,0.7 2e4,7
petukhov_nusselt 1e4,0.7,0.03 2e4,7,0.02
fand_cylinder_nusselt 1e4,0.7 2e4,7
perkins_leppert_cylinder_nusselt 1e4,0.7,1 2e4,7,2
sanitjai_goldstein_cylinder_nusselt 1e4,0.7 2e4,7
flat_plate_laminar_heat_flux_local_nusselt 1e4,0.7 2e4,7
flat_plate_turbulent_heat_flux_local_nusselt 1e6,0.7 2e6,7
churchill_ozoe_heat_flux_local_nusselt 1e4,0.7 2e4,7
unheated_start_laminar_factor 0 0.5
unheated_start_turbulent_factor 0 0.5
seban_shimazaki_nusselt 0 1e3
skupinski_nusselt 0 1e3
lyon_nusselt 0 1e3
