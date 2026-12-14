package Math::RiceMath::HtConv;
use 5.020;
use strict;
use warnings;
use Carp           qw(croak);
use Exporter       qw(import);
use Cwd            qw(abs_path);
use File::Basename qw(dirname);
use File::Spec;
use Math::RiceMath::HtConv::Error ();
use Math::RiceMath::HtConv::FFI   ();
our $VERSION   = 'v0.1.1';
our @EXPORT_OK = ();

sub library_filenames {
    my ($os) = @_;
    return qw(ricemath_ht_conv_capi.dll libricemath_ht_conv_capi.dll) if $os eq 'MSWin32';
    return ('libricemath_ht_conv_capi.dylib')                         if $os eq 'darwin';
    return ('libricemath_ht_conv_capi.so');
}

sub _first_file {
    my @files = @_;
    for my $file (@files) {
        return $file if defined $file && length $file && -f $file;
    }
    return;
}

sub _alien_library {
    my @files = eval {
        require Alien::RiceMath;
        Alien::RiceMath->dynamic_libs();
    };
    return _first_file(@files);
}

sub _checklib_library {
    my @files = eval {
        require FFI::CheckLib;
        FFI::CheckLib::find_lib( lib => 'ricemath_ht_conv_capi' );
    };
    return _first_file(@files);
}

sub library_search_dirs {
    my ($os)      = @_;
    my $separator = $os eq 'MSWin32' ? qr/;/xms : qr/:/xms;
    my @variables = $os eq 'MSWin32' ? ('PATH') : qw(LD_LIBRARY_PATH DYLD_LIBRARY_PATH);
    return (
        ( map { split $separator, $ENV{$_} // q{} } @variables ),
        qw(/usr/local/lib /usr/lib /opt/homebrew/lib)
    );
}

sub _repo_dir {
    return abs_path( File::Spec->catdir( dirname(__FILE__), ('..') x 4 ) ) // q{};
}

sub _missing_library {
    my ($context) = @_;
    my $names     = join q{, }, library_filenames($^O);
    Math::RiceMath::HtConv::Error::LibraryNotFound->throw(
        message => "C library not found: $context; expected $names. "
            . 'Set RICEMATH_HTCONV_LIB to a native library from '
            . 'https://github.com/ricemath/ricemath-ht-conv/releases',
        kind_name => 'LibraryNotFound',
    );
    return;    # not reached
}

sub library_path {

    # Retain the earlier override for callers that already use it.
    for my $variable (qw(RICEMATH_HTCONV_LIB RICEMATH_HT_CONV_LIB)) {
        my $path = $ENV{$variable} // q{};
        next         if !length $path;
        return $path if -f $path;
        return _missing_library("$variable=$path");
    }
    my $path = _alien_library();
    return $path if defined $path;
    my @names = library_filenames($^O);
    for my $inc (@INC) {
        next if ref $inc;
        $path = _first_file(
            map { File::Spec->catfile( $inc, 'auto', 'share', 'dist', 'Math-RiceMath-HtConv', $_ ) }
                @names
        );
        return $path if defined $path;
    }
    $path = _checklib_library();
    return $path if defined $path;
    for my $dir ( library_search_dirs($^O) ) {
        $path = _first_file( map { File::Spec->catfile( $dir, $_ ) } @names );
        return $path if defined $path;
    }
    $path
        = _first_file( map { File::Spec->catfile( _repo_dir(), 'target', 'release', $_ ) } @names );
    return $path if defined $path;
    return _missing_library('no installed native library');
}

## no critic (TestingAndDebugging::ProhibitNoStrict) -- symbol table writes make the subs from the table
{
    no strict 'refs';

    # The POD table is also the declaration table, so names and argument order stay together.
    while ( my $row = <DATA> ) {
        my ( $name, $args ) = $row =~ /^ [ ] (\w+), [ ] \w+ [ ] (?: takes [ ] )? \(([^)]+)\)/xms;
        next if !defined $name;
        my @arg_names = split /, [ ]/xms, $args;
        for my $is_f32 ( 0, 1 ) {
            my $public = $name . ( $is_f32 ? '_f32' : q{} );
            my $count  = scalar @arg_names;
            *{ __PACKAGE__ . "::$public" } = sub {
                croak "$name needs $count arguments (@arg_names)" if @_ != $count;
                return Math::RiceMath::HtConv::FFI::call_estimate( "rm_htconv_$public", $is_f32,
                    \@arg_names, @_ );
            };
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

Functions take Rust arguments in the order below and return C<value> and
C<out_of_range> in a hash reference. Zero means in range; other range codes name
an input. C<_f32> variants compute in single precision through FFI::Platypus.

=head1 NATIVE LIBRARY

Set C<RICEMATH_HTCONV_LIB> to the native library file to select it explicitly.
A missing override raises C<LibraryNotFound>. The earlier
C<RICEMATH_HT_CONV_LIB> override is also accepted.
Otherwise the loader tries optional C<Alien::RiceMath>, installed share directories,
optional C<FFI::CheckLib>, system library paths, and the checkout release directory.
Linux uses C<.so>, macOS uses C<.dylib>, and Windows uses C<.dll>.
Get native archives from L<https://github.com/ricemath/ricemath-ht-conv/releases>.
The native library loads on the first function call.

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

Part 3 functions follow. C<layout>, C<heat_flow> and C<assisting> are integer
codes (layout 0 aligned, 1 staggered; heat_flow 0 to fluid, 1 from fluid;
assisting 0 opposing, 1 assisting); C<rows> is an unsigned integer.

 hausen_nusselt, hausen_nusselt_f32 takes (re, pr, d_over_l)
 sieder_tate_laminar_nusselt, sieder_tate_laminar_nusselt_f32 takes (re, pr, d_over_l, viscosity_ratio)
 vdi_laminar_mean_nusselt_t, vdi_laminar_mean_nusselt_t_f32 takes (re, pr, d_over_l)
 shah_entry_mean_nusselt_t, shah_entry_mean_nusselt_t_f32 takes (re, pr, d_over_l)
 shah_london_rectangular_nusselt_t, shah_london_rectangular_nusselt_t_f32 takes (aspect)
 shah_london_rectangular_nusselt_h1, shah_london_rectangular_nusselt_h1_f32 takes (aspect)
 rectangular_hydraulic_diameter, rectangular_hydraulic_diameter_f32 takes (width, height)
 dittus_boelter_nusselt, dittus_boelter_nusselt_f32 takes (re, pr, heat_flow)
 gnielinski_nusselt, gnielinski_nusselt_f32 takes (re, pr, fd)
 petukhov_friction_factor, petukhov_friction_factor_f32 takes (re)
 haaland_friction_factor, haaland_friction_factor_f32 takes (re, rel_roughness)
 swamee_jain_friction_factor, swamee_jain_friction_factor_f32 takes (re, rel_roughness)
 colebrook_friction_factor, colebrook_friction_factor_f32 takes (re, rel_roughness)
 churchill_chu_vertical_plate_nusselt, churchill_chu_vertical_plate_nusselt_f32 takes (ra, pr)
 churchill_chu_vertical_plate_laminar_nusselt, churchill_chu_vertical_plate_laminar_nusselt_f32 takes (ra, pr)
 churchill_chu_horizontal_cylinder_nusselt, churchill_chu_horizontal_cylinder_nusselt_f32 takes (ra, pr)
 churchill_sphere_natural_nusselt, churchill_sphere_natural_nusselt_f32 takes (ra, pr)
 mixed_convection_nusselt, mixed_convection_nusselt_f32 takes (nu_forced, nu_natural, exponent, assisting)
 richardson_number, richardson_number_f32 takes (gr, re)
 popiel_churchill_vertical_cylinder_nusselt, popiel_churchill_vertical_cylinder_nusselt_f32 takes (ra, pr, l_over_d)
 kuehn_goldstein_horizontal_cylinder_nusselt, kuehn_goldstein_horizontal_cylinder_nusselt_f32 takes (ra, pr)
 zukauskas_tube_bank_nusselt, zukauskas_tube_bank_nusselt_f32 takes (layout, re, pr, pr_wall, st_over_sl)
 zukauskas_row_correction, zukauskas_row_correction_f32 takes (layout, rows)
 tube_bank_max_velocity_ratio, tube_bank_max_velocity_ratio_f32 takes (layout, st_over_d, sl_over_d)

=head1 ERRORS

Non-zero C status throws the matching L<Math::RiceMath::HtConv::Error> subclass.
Missing libraries throw C<LibraryNotFound>; wrong argument counts croak.

=head1 LICENSE

Copyright Kevin J. Rice. Licensed under MIT OR Apache-2.0, at your option.

=cut
