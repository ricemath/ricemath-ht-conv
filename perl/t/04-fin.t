package main;
use 5.020;
use strict;
use warnings;
use Carp    qw(croak);
use FindBin qw($Bin);
use File::Spec;
use Math::RiceMath::HtConv ();
require Test2::V0;
Test2::V0->import();
plan( skip_all => 'repository fin references required' )
    if !-f File::Spec->catfile( $Bin, '..', '..', 'tests', 'data', 'fin', 'fin.tsv' );
my %arity = (
    straight_fin_efficiency_adiabatic_tip  => 1,
    straight_fin_efficiency_convective_tip => 2,
    pin_fin_efficiency_adiabatic_tip       => 1,
    pin_fin_efficiency_convective_tip      => 2,
    corrected_fin_length                   => 2,
    overall_surface_efficiency             => 3,
    annular_fin_efficiency_adiabatic_tip   => 2,
    annular_fin_efficiency_convective_tip  => 3,
);

for my $single ( 0, 1 ) {
    for my $file ( 'fin.tsv', 'annular_fin.tsv' ) {
        my $path = File::Spec->catfile( $Bin, '..', '..', 'tests', 'data', 'fin', $file );
        open my $fh, '<', $path or croak "Cannot open $path: $!";
        my @lines = <$fh>;
        close $fh or croak "Cannot close $path: $!";
        my $count = 0;
        for my $line (@lines) {
            next if $line =~ /\A(?:[#]|function|inner_mr)/xms;
            chomp $line;
            my @f       = split /\t/xms, $line;
            my $annular = $file eq 'annular_fin.tsv';
            my $name    = $annular ? 'annular_fin_efficiency_convective_tip' : shift @f;
            my @args    = @f[ 0 .. $arity{$name} - 1 ];
            my $oracle  = $f[3];
            my $tol    = $annular ? ( $single ? 4e-6 : 2e-11 ) : $f[4] * 2**( $single ? -23 : -52 );
            my $call   = Math::RiceMath::HtConv->can( $name . ( $single ? '_f32' : q{} ) );
            my $result = $call->(@args);
            ok( abs( $result->{value} - $oracle ) <= $tol * abs($oracle), $name );
            is( $result->{out_of_range}, 0, 'no empirical range flag' );
            $args[0] = -1;
            my $ok = eval { $call->(@args); 1 };
            ok( !$ok && ref($@) =~ /InvalidInput/xms, 'invalid first input' );
            ++$count;
        }
        ok( $count > 20, 'reference rows covered' );
    }
}
my @examples = (
    [ 'straight_fin_efficiency_adiabatic_tip',  [0],           1 ],
    [ 'straight_fin_efficiency_convective_tip', [ 0, 0 ],      1 ],
    [ 'pin_fin_efficiency_adiabatic_tip',       [0],           1 ],
    [ 'pin_fin_efficiency_convective_tip',      [ 0, 0 ],      1 ],
    [ 'corrected_fin_length',                   [ 1, 1 ],      2 ],
    [ 'overall_surface_efficiency',             [ 0.5, 1, 2 ], 0.75 ],
    [ 'annular_fin_efficiency_adiabatic_tip',   [ 1, 1 ],      1 ],
    [ 'annular_fin_efficiency_convective_tip',  [ 1, 1, 1 ],   1 ],
);
for my $example (@examples) {
    my ( $name, $args, $expected ) = @{$example};
    for my $suffix ( q{}, '_f32' ) {
        my $call = Math::RiceMath::HtConv->can( $name . $suffix );
        is( $call->( @{$args} )->{value}, $expected, 'documented output' );
    }
}
done_testing();

1;
