package Math::RiceMath::HtConv;

use 5.020;
use strict;
use warnings;
use Carp qw(croak);
use Exporter qw(import);
use Math::RiceMath::HtConv::Error ();
use Math::RiceMath::HtConv::FFI   ();

our $VERSION   = '0.1.0';
our @EXPORT_OK = ();

# One line for each public function: the name (the C name is rm_htconv_<name>) and the argument names.
my @TABLE = (
    [ concentric_cylinders_conductivity_ratio => qw(ra pr diameter_ratio) ],
    [ concentric_spheres_conductivity_ratio   => qw(ra pr diameter_ratio) ],
    [ churchill_bernstein_cylinder_nusselt    => qw(re pr) ],
    [ zukauskas_cylinder_nusselt              => qw(re pr pr_wall) ],
    [ whitaker_sphere_nusselt                 => qw(re pr viscosity_ratio) ],
    [ hollands_horizontal_enclosure_nusselt   => qw(ra) ],
    [ globe_dropkin_horizontal_enclosure_nusselt => qw(ra pr) ],
    [ catton_vertical_enclosure_nusselt          => qw(ra pr h_over_l) ],
    [ macgregor_emery_vertical_enclosure_nusselt => qw(ra pr h_over_l) ],
    [ flat_plate_laminar_local_nusselt           => qw(re pr) ],
    [ flat_plate_laminar_average_nusselt         => qw(re pr) ],
    [ flat_plate_turbulent_local_nusselt         => qw(re pr) ],
    [ flat_plate_mixed_average_nusselt           => qw(re pr re_c) ],
    [ churchill_ozoe_flat_plate_local_nusselt    => qw(re pr) ],
    [ horizontal_plate_upper_hot_nusselt         => qw(ra) ],
    [ horizontal_plate_lower_hot_nusselt         => qw(ra) ],
    [ sieder_tate_turbulent_nusselt              => qw(re pr viscosity_ratio) ],
    [ colburn_nusselt                            => qw(re pr) ],
    [ petukhov_nusselt                           => qw(re pr fd) ],
);

sub _make_sub {
    my ( $name, $is_f32, @arg_names ) = @_;
    my $c_name = "rm_htconv_$name" . ( $is_f32 ? '_f32' : q{} );
    my $count  = scalar @arg_names;
    return sub {
        croak "$name needs $count arguments (@arg_names)" if @_ != $count;
        return Math::RiceMath::HtConv::FFI::call_estimate( $c_name, $is_f32, @_ );
    };
}

## no critic (TestingAndDebugging::ProhibitNoStrict)
{
    no strict 'refs';
    for my $row (@TABLE) {
        my ( $name, @arg_names ) = @{$row};
        for my $is_f32 ( 0, 1 ) {
            my $public = $name . ( $is_f32 ? '_f32' : q{} );
            *{ __PACKAGE__ . "::$public" } = _make_sub( $name, $is_f32, @arg_names );
            push @EXPORT_OK, $public;
        }
    }
}
## use critic

1;

__END__

=head1 NAME

Math::RiceMath::HtConv - Convection correlations through the RiceMath C library

=head1 SYNOPSIS

    use Math::RiceMath::HtConv qw(colburn_nusselt);
    my $r = colburn_nusselt( 1000.0, 0.7 );
    print "$r->{value} $r->{out_of_range}\n";

=head1 DESCRIPTION

This distribution provides Perl bindings to the RiceMath heat convection C library
using FFI::Platypus 2.x. Each function takes its numbers as arguments and returns a
hash reference with C<value> and C<out_of_range> (0 inside the validity range, else
the code of the first input outside it). Each function has a twin with the suffix
C<_f32> that computes in single precision.

=head1 FUNCTIONS

=over 4

=item concentric_cylinders_conductivity_ratio

Conductivity ratio between concentric cylinders: C<(ra, pr, diameter_ratio)>.

=item concentric_cylinders_conductivity_ratio_f32

Single precision twin of concentric_cylinders_conductivity_ratio.

=item concentric_spheres_conductivity_ratio

Conductivity ratio between concentric spheres: C<(ra, pr, diameter_ratio)>.

=item concentric_spheres_conductivity_ratio_f32

Single precision twin of concentric_spheres_conductivity_ratio.

=item churchill_bernstein_cylinder_nusselt

Churchill-Bernstein cylinder Nusselt number: C<(re, pr)>.

=item churchill_bernstein_cylinder_nusselt_f32

Single precision twin of churchill_bernstein_cylinder_nusselt.

=item zukauskas_cylinder_nusselt

Zukauskas cylinder Nusselt number: C<(re, pr, pr_wall)>.

=item zukauskas_cylinder_nusselt_f32

Single precision twin of zukauskas_cylinder_nusselt.

=item whitaker_sphere_nusselt

Whitaker sphere Nusselt number: C<(re, pr, viscosity_ratio)>.

=item whitaker_sphere_nusselt_f32

Single precision twin of whitaker_sphere_nusselt.

=item hollands_horizontal_enclosure_nusselt

Hollands horizontal enclosure Nusselt number: C<(ra)>.

=item hollands_horizontal_enclosure_nusselt_f32

Single precision twin of hollands_horizontal_enclosure_nusselt.

=item globe_dropkin_horizontal_enclosure_nusselt

Globe-Dropkin horizontal enclosure Nusselt number: C<(ra, pr)>.

=item globe_dropkin_horizontal_enclosure_nusselt_f32

Single precision twin of globe_dropkin_horizontal_enclosure_nusselt.

=item catton_vertical_enclosure_nusselt

Catton vertical enclosure Nusselt number: C<(ra, pr, h_over_l)>.

=item catton_vertical_enclosure_nusselt_f32

Single precision twin of catton_vertical_enclosure_nusselt.

=item macgregor_emery_vertical_enclosure_nusselt

MacGregor-Emery vertical enclosure Nusselt number: C<(ra, pr, h_over_l)>.

=item macgregor_emery_vertical_enclosure_nusselt_f32

Single precision twin of macgregor_emery_vertical_enclosure_nusselt.

=item flat_plate_laminar_local_nusselt

Laminar local Nusselt number of a flat plate: C<(re, pr)>.

=item flat_plate_laminar_local_nusselt_f32

Single precision twin of flat_plate_laminar_local_nusselt.

=item flat_plate_laminar_average_nusselt

Laminar mean Nusselt number of a flat plate: C<(re, pr)>.

=item flat_plate_laminar_average_nusselt_f32

Single precision twin of flat_plate_laminar_average_nusselt.

=item flat_plate_turbulent_local_nusselt

Turbulent local Nusselt number of a flat plate: C<(re, pr)>.

=item flat_plate_turbulent_local_nusselt_f32

Single precision twin of flat_plate_turbulent_local_nusselt.

=item flat_plate_mixed_average_nusselt

Mixed mean Nusselt number of a flat plate: C<(re, pr, re_c)>.

=item flat_plate_mixed_average_nusselt_f32

Single precision twin of flat_plate_mixed_average_nusselt.

=item churchill_ozoe_flat_plate_local_nusselt

Churchill-Ozoe local Nusselt number of a flat plate: C<(re, pr)>.

=item churchill_ozoe_flat_plate_local_nusselt_f32

Single precision twin of churchill_ozoe_flat_plate_local_nusselt.

=item horizontal_plate_upper_hot_nusselt

Mean Nusselt number of a hot horizontal surface facing up: C<(ra)>.

=item horizontal_plate_upper_hot_nusselt_f32

Single precision twin of horizontal_plate_upper_hot_nusselt.

=item horizontal_plate_lower_hot_nusselt

Mean Nusselt number of a hot horizontal surface facing down: C<(ra)>.

=item horizontal_plate_lower_hot_nusselt_f32

Single precision twin of horizontal_plate_lower_hot_nusselt.

=item sieder_tate_turbulent_nusselt

Sieder-Tate turbulent Nusselt number: C<(re, pr, viscosity_ratio)>.

=item sieder_tate_turbulent_nusselt_f32

Single precision twin of sieder_tate_turbulent_nusselt.

=item colburn_nusselt

Colburn Nusselt number: C<(re, pr)>.

=item colburn_nusselt_f32

Single precision twin of colburn_nusselt.

=item petukhov_nusselt

Petukhov Nusselt number for a Darcy friction factor: C<(re, pr, fd)>.

=item petukhov_nusselt_f32

Single precision twin of petukhov_nusselt.

=back

=head1 ERRORS

A non-zero C status throws an object of a subclass of
L<Math::RiceMath::HtConv::Error>: C<InvalidInput>, C<NoValue>, C<OutOfRange>,
C<NullPointer>, C<Panic> or C<UnknownError>. A missing shared library throws
C<LibraryNotFound>. A call with a wrong number of arguments croaks.

=head1 LICENSE

Copyright Kevin J. Rice.

Licensed under MIT OR Apache-2.0, at your option.

=cut
