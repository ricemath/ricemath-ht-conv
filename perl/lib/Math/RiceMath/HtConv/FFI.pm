package Math::RiceMath::HtConv::FFI;
use 5.020;
use strict;
use warnings;
use Carp                          qw(carp croak);
use Scalar::Util                  qw(blessed looks_like_number);
use Math::RiceMath::HtConv::Error ();
our $VERSION = 'v0.1.2';
my @KIND_CLASS = (
    undef,         'InvalidInput', 'NoValue',      'OutOfRange',
    'NullPointer', 'Panic',        'UnknownError', 'BadStdDev',
    'BadCorrelation',
);

# Record layouts as the C header: detail is code, set, three u64, two doubles, field[32], reason[128].
my $DETAIL_PACK   = 'l L Q Q Q d d Z32 Z128';
my $DETAIL_SIZE   = 208;
my %ESTIMATE_PACK = ( 0 => [ 'd l', 16 ], 1 => [ 'f l', 8 ] );
my ( $ffi, %function );

sub library_path {
    require Math::RiceMath::HtConv;
    return Math::RiceMath::HtConv::library_path();
}

sub _throw_code {
    my ( $code, $detail_buffer, $input_names ) = @_;
    my $kind = $code & 255;
    my $fn   = $function{kind_name}
        //= $ffi->function( rm_htconv_error_kind_name => ['sint32'] => 'string' );
    my ( undef, $mask, @rest ) = unpack $DETAIL_PACK, $detail_buffer;
    my ( $field, $reason ) = splice @rest, -2;
    my %args = (
        status    => $code,
        kind      => $kind,
        kind_name => $fn->($code),
        position  => ( $code >> 8 ) ? ( $code >> 8 ) - 1 : undef,
        field     => $field,
        reason    => $reason,
    );
    if ( $input_names && defined $args{position} && defined $input_names->[ $args{position} ] ) {
        my $input = $input_names->[ $args{position} ];
        $args{field}   = $field eq 'std_dev' ? "$input.std_dev" : $input;
        $args{message} = join q{: }, $args{kind_name}, $args{field}, $reason;
    }
    my $bit = 1;
    for my $name (qw(expected found index expected_value found_value)) {
        my $value = shift @rest;
        $args{$name} = $mask & $bit ? $value : undef;
        $bit <<= 1;
    }
    my $class = 'Math::RiceMath::HtConv::Error::' . ( $KIND_CLASS[$kind] // 'UnknownError' );
    return $class->throw(%args);
}

my %INTEGER_ARG
    = ( layout => 'sint32', heat_flow => 'sint32', assisting => 'sint32', rows => 'uint32' );

sub call_estimate {
    my ( $c_name, $is_f32, $arg_names, @args ) = @_;
    if ( !$ffi ) {

        # Loaded on first call, so the files compile where FFI::Platypus is absent.
        require FFI::Platypus;
        require FFI::Platypus::Buffer;
        $ffi = FFI::Platypus->new( api => 2, lib => library_path() );
    }
    my ( $layout, $size ) = @{ $ESTIMATE_PACK{ $is_f32 ? 1 : 0 } };
    my $out_buffer    = "\0" x $size;
    my $detail_buffer = "\0" x $DETAIL_SIZE;
    my ($out_ptr)     = FFI::Platypus::Buffer::scalar_to_buffer($out_buffer);
    my ($detail_ptr)  = FFI::Platypus::Buffer::scalar_to_buffer($detail_buffer);
    my $float         = $is_f32 ? 'float' : 'double';
    my $fn            = $function{$c_name}
        //= $ffi->function(
        $c_name => [ ( map { $INTEGER_ARG{$_} // $float } @{$arg_names} ), 'opaque', 'opaque' ] =>
            'sint32' );
    my $code = $fn->( @args, $out_ptr, $detail_ptr );
    _throw_code( $code, $detail_buffer ) if $code != 0;
    my ( $value, $out_of_range ) = unpack $layout, $out_buffer;
    return { value => $value, out_of_range => $out_of_range };
}

# Calls an export that takes no argument and returns a plain floating-point number.
sub call_constant {
    my ($c_name) = @_;
    my $platypus = _platypus();
    my $type     = $c_name =~ /_f32\z/xms ? 'float' : 'double';
    return $platypus->function( $c_name => [] => $type )->call();
}

sub _platypus {
    if ( !$ffi ) {
        require FFI::Platypus;
        require FFI::Platypus::Buffer;
        $ffi = FFI::Platypus->new( api => 2, lib => library_path() );
    }
    return $ffi;
}

# Calls the independent-input _propagate export. Returns value, std_dev, note, gradient list.
# A fixed choice (undef: none) goes before the arrays when $pre is true, else after the gradient.
sub call_propagate {
    my ( $c_name, $is_f32, $spec ) = @_;
    my ( $input_names, $choice, $pre, $values, $sds ) = @{$spec}{qw(inputs choice pre values sds)};
    my $platypus = _platypus();
    my $float    = $is_f32 ? 'float' : 'double';
    my $letter   = $is_f32 ? 'f'     : 'd';
    my $count    = scalar @{$values};
    my $value_in = pack "$letter*", @{$values};
    my $sd_in    = pack "$letter*", @{$sds};
    my $out_v    = "\0" x ( $is_f32 ? 4 : 8 );
    my $out_s    = $out_v;
    my $out_n    = "\0" x 4;
    my $out_g    = "\0" x ( $count * ( $is_f32 ? 4 : 8 ) );
    my $detail   = "\0" x $DETAIL_SIZE;
    my @pointers = map { ( FFI::Platypus::Buffer::scalar_to_buffer($_) )[0] } ( $value_in, $sd_in );
    push @pointers, undef;
    push @pointers,
        map { ( FFI::Platypus::Buffer::scalar_to_buffer($_) )[0] }
        ( $out_v, $out_s, $out_n, $out_g, $detail );
    my $detail_ptr = pop @pointers;
    my $fn = $function{$c_name} //= $platypus->function(
        $c_name => [
            ( defined $choice && $pre ? ('sint32') : () ),
            ('opaque') x 7,
            ( defined $choice && !$pre ? ('sint32') : () ),
            'opaque'
        ] => 'sint32'
    );
    my @call = ( defined $choice && $pre ) ? ( $choice, @pointers ) : @pointers;
    push @call, $choice if defined $choice && !$pre;
    my $code = $fn->( @call, $detail_ptr );
    _throw_code( $code, $detail, $input_names ) if $code != 0;
    return (
        unpack( $letter,    $out_v ),
        unpack( $letter,    $out_s ),
        unpack( 'l',        $out_n ),
        unpack( "$letter*", $out_g )
    );
}

sub _is_uncertain_object {
    my ($arg) = @_;
    return 0 if !blessed $arg;
    return 1 if ref($arg) =~ /Uncertain/xms || $arg->can('std_dev') || $arg->can('variance');
    return 1;    # any other object is not a plain record
}

sub _bad_argument {
    my ( $input, $reason ) = @_;
    return Math::RiceMath::HtConv::Error::InvalidInput->throw(
        kind_name => 'InvalidInput',
        field     => $input,
        reason    => $reason,
        position  => undef,
    );
}

sub _read_measured {
    my ( $arg, $arg_name ) = @_;
    return ( $arg, 0 ) if !ref $arg;
    if ( _is_uncertain_object($arg) ) {
        _bad_argument( $arg_name,
                  'RiceMath Uncertain objects are not accepted: they carry correlations that this '
                . 'call would lose; pass { value => ..., std_dev => ... } records or numbers, '
                . 'and use the gradient for correlated inputs' );
    }
    if ( ref $arg eq 'HASH' && exists $arg->{value} && exists $arg->{std_dev} ) {
        my ( $v, $s ) = @{$arg}{qw(value std_dev)};
        _bad_argument( $arg_name, 'the nominal value must be a number' )
            if !defined $v || ref $v || !looks_like_number($v);
        _bad_argument( "$arg_name.std_dev", 'std_dev must be a number' )
            if !defined $s || ref $s || !looks_like_number($s);
        return ( $v, $s );
    }
    return _bad_argument( $arg_name,
        'an argument must be a number or a { value => ..., std_dev => ... } record' );
}

# Reports the note of a result: carp for near_limit, an error when the output is unavailable.
sub _report_note {
    my ( $public, $note, $inputs ) = @_;
    my $kind  = $note & 255;
    my $input = $note >> 8 ? $inputs->[ ( $note >> 8 ) - 1 ] : undef;
    my @warnings;
    if ( $kind == 1 ) {
        push @warnings, { kind => 'near_limit', input => $input // q{} };
        carp "htconv $public: near_limit" . ( defined $input ? " on input $input" : q{} );
    }
    elsif ( $kind == 2 ) {
        croak "htconv $public: no usable output: seam jump"
            . ( defined $input ? " near input $input" : q{} );
    }
    return \@warnings;
}

# Measured call: arguments are numbers or { value => ..., std_dev => ... } records, in the plain order.
sub measured_call {
    my ( $name, $is_f32, $arg_names, @args ) = @_;
    my $public = $name . ( $is_f32 ? '_f32' : q{} );
    my ( @values, @sds, @inputs, $choice, $choice_at );
    for my $i ( 0 .. $#args ) {
        my ( $arg, $arg_name ) = ( $args[$i], $arg_names->[$i] );
        if ( $INTEGER_ARG{$arg_name} ) {
            _bad_argument( $arg_name, 'a fixed choice must be a plain number' ) if ref $arg;
            ( $choice, $choice_at ) = ( $arg, $i );
            push @values, $arg;
            next;
        }
        push @inputs, $arg_name;
        my ( $v, $sd ) = _read_measured( $arg, $arg_name );
        push @values, $v;
        push @sds,    $sd;
    }

    # The nominal values go through the plain call first, so a bad nominal fails as a plain call.
    my $plain = call_estimate( "rm_htconv_$public", $is_f32, $arg_names, @values );
    my @real  = @values;
    splice @real, $choice_at, 1 if defined $choice_at;
    my $c_name = "rm_ht_conv_${name}" . ( $is_f32 ? '_f32' : q{} ) . '_propagate';
    my ( $value, $std_dev, $note, @gradient ) = call_propagate(
        $c_name, $is_f32,
        {   inputs => \@inputs,
            choice => $choice,
            pre    => ( $choice_at // 1 ) == 0,
            values => \@real,
            sds    => \@sds
        }
    );
    my $warnings = _report_note( $public, $note, \@inputs );
    return {
        value        => $value,
        std_dev      => $std_dev,
        gradient     => \@gradient,
        out_of_range => $plain->{out_of_range},
        warnings     => $warnings,
        unavailable  => {},
    };
}
1;
__END__

=head1 NAME

Math::RiceMath::HtConv::FFI - Internal FFI::Platypus plumbing of Math::RiceMath::HtConv

C<library_path> resolves the native library through the main module loader.
C<call_estimate> uses caller-owned result and detail buffers laid out as the C
header structs, and throws on error.

=cut
