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

# One line for each public function: the name (the C name is rm_htconv_<name>) and the argument names.
my @TABLE = (
    [ concentric_cylinders_conductivity_ratio      => qw(ra pr diameter_ratio) ],
    [ concentric_spheres_conductivity_ratio        => qw(ra pr diameter_ratio) ],
    [ churchill_bernstein_cylinder_nusselt         => qw(re pr) ],
    [ zukauskas_cylinder_nusselt                   => qw(re pr pr_wall) ],
    [ whitaker_sphere_nusselt                      => qw(re pr viscosity_ratio) ],
    [ hollands_horizontal_enclosure_nusselt        => qw(ra) ],
    [ globe_dropkin_horizontal_enclosure_nusselt   => qw(ra pr) ],
    [ catton_vertical_enclosure_nusselt            => qw(ra pr h_over_l) ],
    [ macgregor_emery_vertical_enclosure_nusselt   => qw(ra pr h_over_l) ],
    [ flat_plate_laminar_local_nusselt             => qw(re pr) ],
    [ flat_plate_laminar_average_nusselt           => qw(re pr) ],
    [ flat_plate_turbulent_local_nusselt           => qw(re pr) ],
    [ flat_plate_mixed_average_nusselt             => qw(re pr re_c) ],
    [ churchill_ozoe_flat_plate_local_nusselt      => qw(re pr) ],
    [ horizontal_plate_upper_hot_nusselt           => qw(ra) ],
    [ horizontal_plate_lower_hot_nusselt           => qw(ra) ],
    [ sieder_tate_turbulent_nusselt                => qw(re pr viscosity_ratio) ],
    [ colburn_nusselt                              => qw(re pr) ],
    [ petukhov_nusselt                             => qw(re pr fd) ],
    [ fand_cylinder_nusselt                        => qw(re pr) ],
    [ perkins_leppert_cylinder_nusselt             => qw(re pr viscosity_ratio) ],
    [ sanitjai_goldstein_cylinder_nusselt          => qw(re pr) ],
    [ flat_plate_laminar_heat_flux_local_nusselt   => qw(re pr) ],
    [ flat_plate_turbulent_heat_flux_local_nusselt => qw(re pr) ],
    [ churchill_ozoe_heat_flux_local_nusselt       => qw(re pr) ],
    [ unheated_start_laminar_factor                => qw(xi_over_x) ],
    [ unheated_start_turbulent_factor              => qw(xi_over_x) ],
    [ seban_shimazaki_nusselt                      => qw(pe) ],
    [ skupinski_nusselt                            => qw(pe) ],
    [ lyon_nusselt                                 => qw(pe) ],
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

## no critic (TestingAndDebugging::ProhibitNoStrict) -- symbol table writes make the subs from the table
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

=head1 DESCRIPTION

Perl bindings to the RiceMath heat convection C library (FFI::Platypus). Each
function takes the arguments of its Rust twin, in the order shown, and returns a hash
reference with C<value> and C<out_of_range> (0 inside the validity range, else the code
of the first input outside it). The C<_f32> function of each pair computes in single precision.

=head1 FUNCTIONS

=over 4

=item concentric_cylinders_conductivity_ratio, concentric_cylinders_conductivity_ratio_f32 (ra, pr, diameter_ratio)

=item concentric_spheres_conductivity_ratio, concentric_spheres_conductivity_ratio_f32 (ra, pr, diameter_ratio)

=item churchill_bernstein_cylinder_nusselt, churchill_bernstein_cylinder_nusselt_f32 (re, pr)

=item zukauskas_cylinder_nusselt, zukauskas_cylinder_nusselt_f32 (re, pr, pr_wall)

=item whitaker_sphere_nusselt, whitaker_sphere_nusselt_f32 (re, pr, viscosity_ratio)

=item hollands_horizontal_enclosure_nusselt, hollands_horizontal_enclosure_nusselt_f32 (ra)

=item globe_dropkin_horizontal_enclosure_nusselt, globe_dropkin_horizontal_enclosure_nusselt_f32 (ra, pr)

=item catton_vertical_enclosure_nusselt, catton_vertical_enclosure_nusselt_f32 (ra, pr, h_over_l)

=item macgregor_emery_vertical_enclosure_nusselt, macgregor_emery_vertical_enclosure_nusselt_f32 (ra, pr, h_over_l)

=item flat_plate_laminar_local_nusselt, flat_plate_laminar_local_nusselt_f32 (re, pr)

=item flat_plate_laminar_average_nusselt, flat_plate_laminar_average_nusselt_f32 (re, pr)

=item flat_plate_turbulent_local_nusselt, flat_plate_turbulent_local_nusselt_f32 (re, pr)

=item flat_plate_mixed_average_nusselt, flat_plate_mixed_average_nusselt_f32 (re, pr, re_c)

=item churchill_ozoe_flat_plate_local_nusselt, churchill_ozoe_flat_plate_local_nusselt_f32 (re, pr)

=item horizontal_plate_upper_hot_nusselt, horizontal_plate_upper_hot_nusselt_f32 (ra)

=item horizontal_plate_lower_hot_nusselt, horizontal_plate_lower_hot_nusselt_f32 (ra)

=item sieder_tate_turbulent_nusselt, sieder_tate_turbulent_nusselt_f32 (re, pr, viscosity_ratio)

=item colburn_nusselt, colburn_nusselt_f32 (re, pr)

=item petukhov_nusselt, petukhov_nusselt_f32 (re, pr, fd)

=item fand_cylinder_nusselt, fand_cylinder_nusselt_f32 (re, pr)

=item perkins_leppert_cylinder_nusselt, perkins_leppert_cylinder_nusselt_f32 (re, pr, viscosity_ratio)

=item sanitjai_goldstein_cylinder_nusselt, sanitjai_goldstein_cylinder_nusselt_f32 (re, pr)

=item flat_plate_laminar_heat_flux_local_nusselt, flat_plate_laminar_heat_flux_local_nusselt_f32 (re, pr)

=item flat_plate_turbulent_heat_flux_local_nusselt, flat_plate_turbulent_heat_flux_local_nusselt_f32 (re, pr)

=item churchill_ozoe_heat_flux_local_nusselt, churchill_ozoe_heat_flux_local_nusselt_f32 (re, pr)

=item unheated_start_laminar_factor, unheated_start_laminar_factor_f32 (xi_over_x)

=item unheated_start_turbulent_factor, unheated_start_turbulent_factor_f32 (xi_over_x)

=item seban_shimazaki_nusselt, seban_shimazaki_nusselt_f32 (pe)

=item skupinski_nusselt, skupinski_nusselt_f32 (pe)

=item lyon_nusselt, lyon_nusselt_f32 (pe)

=back

=head1 ERRORS

A non-zero C status throws a subclass of L<Math::RiceMath::HtConv::Error>
(C<InvalidInput>, C<NoValue>, C<OutOfRange>, C<NullPointer>, C<Panic>,
C<UnknownError>). A missing library throws C<LibraryNotFound>. A wrong argument
count croaks.

=cut
