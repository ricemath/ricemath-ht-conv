package main;

use 5.020;
use strict;
use warnings;
use Carp qw(croak);
use File::Spec;
use File::Temp qw(tempdir);
use Cwd        qw(abs_path);
use FindBin    qw($Bin);
use Test2::V0;
use Math::RiceMath::HtConv      ();
use Math::RiceMath::HtConv::FFI ();

# Inputs come from generated fixtures; expected bits come from a fresh Rust core run.
sub read_rows {
    my ($file) = @_;
    my $path = File::Spec->catfile( $Bin, '..', '..', 'tests', 'fixtures', $file );
    open my $fh, '<', $path or croak "Cannot open $path: $!";
    my @lines = <$fh>;
    close $fh or croak "Cannot close $path: $!";
    my %rows;
    for my $line (@lines) {
        next if $line =~ /\A (?: \# | function \t )/xms;
        chomp $line;
        my ( $name, undef, @col ) = split /\t/xms, $line;
        push @{ $rows{$name} }, [ grep { $_ ne q{-} } @col[ 0 .. 4 ] ]
            if $col[5] eq q{-};
    }
    return \%rows;
}

my @rows_for = ( read_rows('values.tsv'), read_rows('values_f32.tsv') );
my %extra    = (
    fand_cylinder_nusselt                        => [ [ 1e4, 0.7 ],  [ 2e4, 7 ] ],
    perkins_leppert_cylinder_nusselt             => [ [ 1e4, 1, 1 ], [ 2e4, 7, 2 ] ],
    sanitjai_goldstein_cylinder_nusselt          => [ [ 1e4, 0.7 ],  [ 2e4, 7 ] ],
    flat_plate_laminar_heat_flux_local_nusselt   => [ [ 1e4, 0.7 ],  [ 2e4, 7 ] ],
    flat_plate_turbulent_heat_flux_local_nusselt => [ [ 1e6, 0.7 ],  [ 2e6, 7 ] ],
    churchill_ozoe_heat_flux_local_nusselt       => [ [ 1e4, 0.7 ],  [ 2e4, 7 ] ],
    unheated_start_laminar_factor                => [ [0],           [0.5] ],
    unheated_start_turbulent_factor              => [ [0],           [0.5] ],
    seban_shimazaki_nusselt                      => [ [0],           [1e3] ],
    skupinski_nusselt                            => [ [0],           [1e3] ],
    lyon_nusselt                                 => [ [0],           [1e3] ],
);
is( scalar @Math::RiceMath::HtConv::EXPORT_OK, 60, 'all thirty function pairs' );
my @names = sort grep { !/_f32\z/xms } @Math::RiceMath::HtConv::EXPORT_OK;

sub cases {
    my @cases;
    for my $name (@names) {
        for my $single ( 0, 1 ) {
            my @good = @{ $rows_for[$single]{$name} // [] };
            my @inputs
                = exists $extra{$name} ? @{ $extra{$name} } : @good[ 0 .. 1 ];
            push @cases, map { [ $name, $single, $_ ] } @inputs;
        }
    }

    return \@cases;
}

# One fresh run of the Rust core supplies the expected bits, independently of the C ABI.
# No reference values are typed or saved as fixtures; f32 comparisons use pack 'f'.
sub core_bits {
    my ($cases) = @_;
    my $dir     = tempdir( CLEANUP => 1 );
    my $source  = File::Spec->catfile( $dir, 'core.rs' );
    my $program = "fn main() {\n";
    for my $case ( @{$cases} ) {
        my ( $name, $single, $args ) = @{$case};
        my $module
            = $name =~ /cylinder|sphere/xms               ? 'cylinder_sphere'
            : $name =~ /enclosure/xms                     ? 'enclosure'
            : $name =~ /horizontal_plate/xms              ? 'horizontal_plate'
            : $name =~ /flat_plate|unheated|heat_flux/xms ? 'flat_plate'
            :                                               'internal_classic';
        $module = 'annulus' if $name =~ /concentric/xms;
        my $type   = $single ? 'f32' : 'f64';
        my $inputs = join q{,}, map {"${_}_${type}"} @{$args};
        my $value  = $name =~ /unheated/xms ? q{} : '.value';
        $program
            .= qq{println!("{:x}", ricemath_ht_conv::$module\::${name}::<$type>($inputs).unwrap()$value.to_bits());\n};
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

sub check_bits {
    my $cases = cases();
    my $bits  = core_bits($cases);
    for my $case ( @{$cases} ) {
        my ( $name, $single, $args ) = @{$case};
        my $public = $name . ( $single ? '_f32' : q{} );
        my $result = Math::RiceMath::HtConv->can($public)->( @{$args} );
        my $format = $single ? 'f<' : 'd<';
        my $hex    = shift @{$bits};
        $hex = ( q{0} x ( ( $single ? 8 : 16 ) - length $hex ) ) . $hex;
        my $expected = reverse pack 'H*', $hex;
        is( pack( $format, $result->{value} ), $expected, "$public matches Rust bits" );
    }

    return;
}

# Given a rejected first argument, errors preserve every detail member and caller ownership.
sub check_errors {
    my $ffi = FFI::Platypus->new( api => 2, lib => Math::RiceMath::HtConv::FFI::library_path() );
    for my $name (@names) {
        for my $single ( 0, 1 ) {
            my $public = $name . ( $single ? '_f32' : q{} );
            my @inputs = map { $_->[2] }
                grep { $_->[0] eq $name && $_->[1] == $single } @{ cases() };
            my @args = @{ $inputs[0] };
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
            isa_ok(
                $err,
                ['Math::RiceMath::HtConv::Error::InvalidInput'],
                "$public rejects negative input"
            );
            is( [   map { $err->$_ }
                        qw(status kind kind_name position field reason
                        expected found index expected_value found_value)
                ],
                [   $code, 1, 'invalid_input', 0,
                    ( map { unpack 'Z*', $_ } ( $detail->field, $detail->reason ) ),
                    (undef) x 5
                ],
                "$public error detail"
            );
            Math::RiceMath::HtConv->can($public)->( @{ $inputs[1] } );
            is( $err->status, $code, "$public success preserves previous exception" );
        }
    }

    return;
}

check_bits();
check_errors();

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
like( $text, qr/^=item \s .* \b \Q$_\E (?: [,\s] | $ )/xms, "POD for $_" )
    for @Math::RiceMath::HtConv::EXPORT_OK;

done_testing();

1;
