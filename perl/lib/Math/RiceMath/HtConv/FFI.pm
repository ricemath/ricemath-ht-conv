package Math::RiceMath::HtConv::FFI::Detail;    ## no critic (Modules::ProhibitMultiplePackages) -- record packages sit with the loader

use 5.020;
use strict;
use warnings;
use FFI::Platypus::Record;

record_layout_1(
    sint32        => 'code',
    uint32        => 'set',
    uint64        => 'expected',
    uint64        => 'found',
    uint64        => 'index',
    double        => 'expected_value',
    double        => 'found_value',
    'string(32)'  => 'field',
    'string(128)' => 'reason',
);

package Math::RiceMath::HtConv::FFI::Estimate;    ## no critic (Modules::ProhibitMultiplePackages) -- record packages sit with the loader
use FFI::Platypus::Record;
record_layout_1( double => 'value', sint32 => 'out_of_range' );

package Math::RiceMath::HtConv::FFI::EstimateF32;    ## no critic (Modules::ProhibitMultiplePackages) -- record packages sit with the loader
use FFI::Platypus::Record;
record_layout_1( float => 'value', sint32 => 'out_of_range' );

package Math::RiceMath::HtConv::FFI;                 ## no critic (Modules::ProhibitMultiplePackages) -- record packages sit with the loader

use Carp           qw(croak);
use Cwd            qw(abs_path);
use File::Basename qw(dirname);
use File::Spec;
use FFI::Platypus 2.00;
use Math::RiceMath::HtConv::Error ();

our $VERSION = '0.1.0';

my $ENV_NAME = 'RICEMATH_HT_CONV_LIB';
my @KIND_CLASS
    = ( undef, 'InvalidInput', 'NoValue', 'OutOfRange', 'NullPointer', 'Panic', 'UnknownError', );
my ( $ffi, %function );

# Release call wrappers while their record cleanup callbacks are still alive.
END {
    %function = ();
    undef $ffi;
}

sub library_path {
    my $root = abs_path( File::Spec->catdir( dirname(__FILE__), ('..') x 5 ) ) // q{};
    my $ext  = $^O eq 'darwin' ? 'dylib' : 'so';
    my $file = File::Spec->catfile( $root, 'target', 'release', "libricemath_ht_conv_capi.$ext" );
    my $env  = $ENV{$ENV_NAME};
    return $env if defined $env && length $env && -f $env;
    return $file if !( defined $env && length $env ) && -f $file;
    my $named = defined $env && length $env ? $env : q{(unset)};
    Math::RiceMath::HtConv::Error::LibraryNotFound->throw(
        message   => "C library not found: $ENV_NAME=$named; default path $file",
        kind_name => 'LibraryNotFound',
    );
    return;    # not reached
}

sub _ffi {
    return $ffi if $ffi;
    my $path = library_path();
    my $new  = FFI::Platypus->new( api => 2, lib => $path );
    $new->type( 'record(Math::RiceMath::HtConv::FFI::Detail)'      => 'detail_t' );
    $new->type( 'record(Math::RiceMath::HtConv::FFI::Estimate)'    => 'estimate_t' );
    $new->type( 'record(Math::RiceMath::HtConv::FFI::EstimateF32)' => 'estimate_f32_t' );
    $ffi = $new;
    return $ffi;
}

sub _function {
    my ( $c_name, $nargs, $is_f32 ) = @_;
    my $key = "$c_name/$nargs";
    return $function{$key} //= _ffi()->function(
        $c_name => [
            ( $is_f32 ? 'float' : 'double' ) x $nargs,
            $is_f32 ? 'estimate_f32_t*' : 'estimate_t*',
            'detail_t*'
        ] => 'sint32'
    );
}

sub _throw_code {
    my ( $code, $detail ) = @_;
    my $kind = $code & 255;
    my $fn   = $function{kind_name}
        //= _ffi()->function( rm_htconv_error_kind_name => ['sint32'] => 'string' );
    my $set  = $detail->set;
    my %args = (
        status    => $code,
        kind      => $kind,
        kind_name => $fn->($code),
        position  => ( $code >> 8 ) ? ( $code >> 8 ) - 1 : undef,
    );
    for my $part (
        [ 1,  'expected' ],
        [ 2,  'found' ],
        [ 4,  'index' ],
        [ 8,  'expected_value' ],
        [ 16, 'found_value' ]
        )
    {
        my ( $bit, $name ) = @{$part};
        $args{$name} = $set & $bit ? $detail->$name : undef;
    }
    for my $name (qw(field reason)) {
        my $text = $detail->$name // q{};
        $text =~ s/\0.*//xms;
        $args{$name} = $text;
    }
    my $class = 'Math::RiceMath::HtConv::Error::' . ( $KIND_CLASS[$kind] // 'UnknownError' );
    return $class->throw(%args);
}

sub call_estimate {
    my ( $c_name, $is_f32, @args ) = @_;
    my $out
        = ( $is_f32
        ? 'Math::RiceMath::HtConv::FFI::EstimateF32'
        : 'Math::RiceMath::HtConv::FFI::Estimate' )->new;
    my $detail = Math::RiceMath::HtConv::FFI::Detail->new;
    my $code   = _function( $c_name, scalar @args, $is_f32 )->( @args, $out, $detail );
    _throw_code( $code, $detail ) if $code != 0;
    return { value => $out->value, out_of_range => $out->out_of_range };
}

1;

__END__

=head1 NAME

Math::RiceMath::HtConv::FFI - Internal FFI::Platypus plumbing of Math::RiceMath::HtConv

=head1 DESCRIPTION

Internal. C<library_path> returns C<RICEMATH_HT_CONV_LIB>, else
C<target/release/libricemath_ht_conv_capi.so> (C<.dylib> on macOS) under the
repository root, or throws C<LibraryNotFound> naming both. C<call_estimate>
calls a C function with its own error detail and throws the class of a non-zero code.

=cut
