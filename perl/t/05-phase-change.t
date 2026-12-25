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
my $path
    = File::Spec->catfile( $Bin, '..', '..', 'tests', 'data', 'phase_change', 'phase_change.tsv' );
plan( skip_all => 'repository phase change references required' ) if !-f $path;

# Which of the 11 numbers of a row each function takes, in call order.
my @fluid = ( 0 .. 7 );
my %pick  = (
    rohsenow_heat_flux              => [ @fluid, 8, 9, 10 ],
    rohsenow_excess_temperature     => [ @fluid, 8, 9, 10 ],
    zuber_critical_heat_flux        => [ @fluid, 8 ],
    nusselt_film_thickness          => [ @fluid, 8, 9 ],
    nusselt_film_local_coefficient  => [ @fluid, 8, 9 ],
    nusselt_film_condensation_plate => [ @fluid, 8, 9 ],
    condensate_flow_per_width       => [ 8,      9, 10, 5 ],
    film_reynolds_number            => [ 8,      2 ],
    inclined_plate_gravity          => [ 7,      8 ],
    zuber_large_plate_constant      => [],
);

open my $fh, '<', $path or croak "Cannot open $path: $!";
my @lines = <$fh>;
close $fh or croak "Cannot close $path: $!";
for my $single ( 0, 1 ) {
    my $count = 0;
    for my $line (@lines) {
        next if $line =~ /\A(?:[#]|function)/xms;
        chomp $line;
        my ( $name, @f ) = split /\t/xms, $line;
        my @args   = @f[ @{ $pick{$name} } ];
        my $oracle = $f[11];
        my $tol    = $f[12] * 2**( $single ? -23 : -52 );
        my $call   = Math::RiceMath::HtConv->can( $name . ( $single ? '_f32' : q{} ) );
        my $got    = $call->(@args);
        $got = $got->{value} if ref $got;
        ok( abs( $got - $oracle ) <= $tol * abs($oracle), $name );
        ++$count;
    }
    ok( $count >= 90, 'reference rows covered' );
}

my @water = ( 960, 0.5, 0.000244140625, 0.625, 4224, 2257000, 0.0625, 9.75 );
my $ok    = eval { Math::RiceMath::HtConv::rohsenow_heat_flux( @water, 0.015625, 1, -1 ); 1 };
ok( !$ok && ref($@) =~ /InvalidInput/xms, 'negative excess temperature is invalid' );
$ok = eval { Math::RiceMath::HtConv::inclined_plate_gravity_f32( 9.75, 2 ); 1 };
ok( !$ok && ref($@) =~ /InvalidInput/xms, 'angle above a right angle is invalid' );
done_testing();

1;
