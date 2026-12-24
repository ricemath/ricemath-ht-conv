package main;
use 5.020;
use strict;
use warnings;
use Carp qw(croak);
use File::Spec;
use FindBin                     qw($Bin);
use Math::RiceMath::HtConv      ();
use Math::RiceMath::HtConv::FFI ();

BEGIN {
    require Test2::V0;
    Test2::V0->import();
}

# The native library is replaced by two small stand-ins, so the argument handling runs everywhere.
my ( @plain_args, @propagate_args, $note );
{
    no warnings 'redefine';    ## no critic (TestingAndDebugging::ProhibitNoWarnings) -- the stand-ins replace two subs
    *Math::RiceMath::HtConv::FFI::call_estimate = sub {
        my ( $c_name, $is_f32, $names, @args ) = @_;
        @plain_args = @args;
        return { value => 2 * $args[0], out_of_range => 0 };
    };
    *Math::RiceMath::HtConv::FFI::call_propagate = sub {
        my ( $c_name, $is_f32, $spec ) = @_;
        my ( $values, $sds ) = @{$spec}{qw(values sds)};
        @propagate_args
            = ( $c_name, $spec->{inputs}, $spec->{choice}, $spec->{pre}, $values, $sds );
        return ( 2 * $values->[0], 2 * $sds->[0], $note, 2, 0 );
    };
}

# Given plain numbers, when called, then the plain path runs and no record path is used.
{
    @propagate_args = ();
    my $r = Math::RiceMath::HtConv::colburn_nusselt( 5, 0.7 );
    is( $r,               { value => 10, out_of_range => 0 }, 'plain result unchanged' );
    is( \@propagate_args, [],                                 'no propagate call' );
}

# Given records mixed with numbers, when called, then value, deviation and gradient come back in order.
{
    $note = 0;
    my $r = Math::RiceMath::HtConv::colburn_nusselt( { value => 5, std_dev => 0.5 }, 0.7 );
    is( $r->{value},        10,         'value is the plain value' );
    is( $r->{std_dev},      1,          'deviation from gradient and std_dev' );
    is( $r->{gradient},     [ 2, 0 ],   'gradient' );
    is( \@plain_args,       [ 5, 0.7 ], 'nominals in the plain call' );
    is( $propagate_args[5], [ 0.5, 0 ], 'exact input has zero deviation' );
    my $z = Math::RiceMath::HtConv::colburn_nusselt( { value => 5, std_dev => 0 },
        { value => 0.7, std_dev => 0 } );
    is( $z->{std_dev}, 0, 'all exact inputs give zero deviation' );
}

# Given an Uncertain object or a bad record, when called, then an error names the reason.
{

    package Math::RiceMath::Uncertain;    ## no critic (Modules::ProhibitMultiplePackages) -- a stand-in class for the test
    sub new { return bless {}, shift }
}
{
    my $err
        = dies { Math::RiceMath::HtConv::colburn_nusselt( Math::RiceMath::Uncertain->new, 0.7 ) };
    like( "$err", qr/correlations/xms, 'correlation loss explained' );
    $err = dies { Math::RiceMath::HtConv::colburn_nusselt( { value => 'x', std_dev => 1 }, 0.7 ) };
    like( "$err", qr/nominal/xms, 'invalid nominal' );
    $err = dies { Math::RiceMath::HtConv::colburn_nusselt( { value => 5 }, 0.7 ) };
    like( "$err", qr/record/xms, 'incomplete record' );
}

# Given a near_limit note, when called, then carp reports it with the input name.
{
    $note = 1 + 256 * 2;
    my @warn;
    local $SIG{__WARN__} = sub { push @warn, @_ };
    my $r = Math::RiceMath::HtConv::colburn_nusselt( 5, { value => 0.7, std_dev => 0.1 } );
    like( $warn[0], qr/near_limit.*pr/xms, 'carp names near_limit and input' );
    is( $r->{warnings}, [ { kind => 'near_limit', input => 'pr' } ], 'warnings list' );
}

# Given a jump note, when called, then the call throws with the reason.
{
    $note = 2 + 256 * 1;
    my $err
        = dies { Math::RiceMath::HtConv::colburn_nusselt( { value => 5, std_dev => 1 }, 0.7 ) };
    like( "$err", qr/no[ ]usable[ ]output.*seam[ ]jump/xms, 'unavailable output raises' );
}

# Given docs/perl.md, then a later section states plain calls are unchanged and shows the gradient.
{
    my $path = File::Spec->catfile( $Bin, '..', '..', 'docs', 'perl.md' );
SKIP: {
        skip 'repository checkout required', 4 if !-f $path;
        open my $fh, '<', $path or croak "Cannot open $path: $!";
        my $text = do { local $/ = undef; <$fh> };
        close $fh or croak "Cannot close $path: $!";
        my ( $intro, $later ) = split /^ ## [ ] Measured [ ] inputs /xms, $text, 2;
        unlike( $intro, qr/std_dev|uncertain/ixms, 'plain introduction has no uncertainty terms' );
        like( $later, qr/Plain[ ]calls[ ]do[ ]not[ ]change/xms, 'plain calls unchanged' );
        like( $later, qr/records[ ]are[ ]independent/xms,       'independence stated' );
        like( $later, qr/g\[\$i\]/xms, 'correlated variance uses the gradient' );
    }
}
done_testing;
1;
