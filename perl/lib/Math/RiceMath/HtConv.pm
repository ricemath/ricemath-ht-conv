package Math::RiceMath::HtConv;
use 5.020;
use strict;
use warnings;
use Carp                          qw(croak);
use Exporter                      qw(import);
use Math::RiceMath::HtConv::Error ();
use Math::RiceMath::HtConv::FFI   ();
our $VERSION   = '0.1.0';
our @EXPORT_OK = ();

sub _make_sub {
    my ( $name, $is_f32, @arg_names ) = @_;
    my $c_name = "rm_htconv_$name" . ( $is_f32 ? '_f32' : q{} );
    my $count  = scalar @arg_names;
    return sub {
        croak "$name needs $count arguments (@arg_names)" if @_ != $count;
        return Math::RiceMath::HtConv::FFI::call_estimate( $c_name, $is_f32, @_ );
    };
}
## no critic (TestingAndDebugging::ProhibitNoStrict) -- symbol table writes make the subs from the table
{
    no strict 'refs';

    # The POD table is also the declaration table, so names and argument order stay together.
    while ( my $row = <DATA> ) {
        my ( $name, $args ) = $row =~ /^ [ ] (\w+), [ ] \w+ [ ] \(([^)]+)\)/xms;
        next if !defined $name;
        my @arg_names = split /, [ ]/xms, $args;
        for my $is_f32 ( 0, 1 ) {
            my $public = $name . ( $is_f32 ? '_f32' : q{} );
            *{ __PACKAGE__ . "::$public" } = _make_sub( $name, $is_f32, @arg_names );
            push @EXPORT_OK, $public;
        }
    }
}
## use critic
1;
__DATA__

=head1 NAME

Math::RiceMath::HtConv - Convection correlations through the RiceMath C library

=head1 DESCRIPTION

Perl bindings to the RiceMath heat convection C library (FFI::Platypus). Each
function takes the arguments of its Rust twin, in the order shown, and returns a hash
reference with C<value> and C<out_of_range> (0 inside the validity range, else the code
of the first input outside it). The C<_f32> function of each pair computes in single precision.

=head1 FUNCTIONS

 concentric_cylinders_conductivity_ratio, concentric_cylinders_conductivity_ratio_f32 (ra, pr, diameter_ratio)
 concentric_spheres_conductivity_ratio, concentric_spheres_conductivity_ratio_f32 (ra, pr, diameter_ratio)
 churchill_bernstein_cylinder_nusselt, churchill_bernstein_cylinder_nusselt_f32 (re, pr)
 zukauskas_cylinder_nusselt, zukauskas_cylinder_nusselt_f32 (re, pr, pr_wall)
 whitaker_sphere_nusselt, whitaker_sphere_nusselt_f32 (re, pr, viscosity_ratio)
 hollands_horizontal_enclosure_nusselt, hollands_horizontal_enclosure_nusselt_f32 (ra)
 globe_dropkin_horizontal_enclosure_nusselt, globe_dropkin_horizontal_enclosure_nusselt_f32 (ra, pr)
 catton_vertical_enclosure_nusselt, catton_vertical_enclosure_nusselt_f32 (ra, pr, h_over_l)
 macgregor_emery_vertical_enclosure_nusselt, macgregor_emery_vertical_enclosure_nusselt_f32 (ra, pr, h_over_l)
 flat_plate_laminar_local_nusselt, flat_plate_laminar_local_nusselt_f32 (re, pr)
 flat_plate_laminar_average_nusselt, flat_plate_laminar_average_nusselt_f32 (re, pr)
 flat_plate_turbulent_local_nusselt, flat_plate_turbulent_local_nusselt_f32 (re, pr)
 flat_plate_mixed_average_nusselt, flat_plate_mixed_average_nusselt_f32 (re, pr, re_c)
 churchill_ozoe_flat_plate_local_nusselt, churchill_ozoe_flat_plate_local_nusselt_f32 (re, pr)
 horizontal_plate_upper_hot_nusselt, horizontal_plate_upper_hot_nusselt_f32 (ra)
 horizontal_plate_lower_hot_nusselt, horizontal_plate_lower_hot_nusselt_f32 (ra)
 sieder_tate_turbulent_nusselt, sieder_tate_turbulent_nusselt_f32 (re, pr, viscosity_ratio)
 colburn_nusselt, colburn_nusselt_f32 (re, pr)
 petukhov_nusselt, petukhov_nusselt_f32 (re, pr, fd)
 fand_cylinder_nusselt, fand_cylinder_nusselt_f32 (re, pr)
 perkins_leppert_cylinder_nusselt, perkins_leppert_cylinder_nusselt_f32 (re, pr, viscosity_ratio)
 sanitjai_goldstein_cylinder_nusselt, sanitjai_goldstein_cylinder_nusselt_f32 (re, pr)
 flat_plate_laminar_heat_flux_local_nusselt, flat_plate_laminar_heat_flux_local_nusselt_f32 (re, pr)
 flat_plate_turbulent_heat_flux_local_nusselt, flat_plate_turbulent_heat_flux_local_nusselt_f32 (re, pr)
 churchill_ozoe_heat_flux_local_nusselt, churchill_ozoe_heat_flux_local_nusselt_f32 (re, pr)
 unheated_start_laminar_factor, unheated_start_laminar_factor_f32 (xi_over_x)
 unheated_start_turbulent_factor, unheated_start_turbulent_factor_f32 (xi_over_x)
 seban_shimazaki_nusselt, seban_shimazaki_nusselt_f32 (pe)
 skupinski_nusselt, skupinski_nusselt_f32 (pe)
 lyon_nusselt, lyon_nusselt_f32 (pe)

=head1 ERRORS

A non-zero C status throws a subclass of L<Math::RiceMath::HtConv::Error>
(C<InvalidInput>, C<NoValue>, C<OutOfRange>, C<NullPointer>, C<Panic>,
C<UnknownError>). A missing library throws C<LibraryNotFound>. A wrong argument
count croaks.

=cut
