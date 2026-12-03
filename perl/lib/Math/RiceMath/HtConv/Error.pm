package Math::RiceMath::HtConv::Error;

use 5.020;
use strict;
use warnings;

use overload
    '""'     => \&message,
    'bool'   => sub {1},
    fallback => 1;

our $VERSION = '0.1.0';

my @FIELDS
    = qw(status kind kind_name field reason position expected found index expected_value found_value);
my @KINDS = qw(InvalidInput NoValue OutOfRange NullPointer Panic UnknownError LibraryNotFound);

## no critic (TestingAndDebugging::ProhibitNoStrict) -- symbol table writes make accessors and subclasses
{
    no strict 'refs';
    for my $field (@FIELDS) {
        *{ __PACKAGE__ . "::$field" } = sub { return $_[0]{$field} };
    }
    for my $kind (@KINDS) {
        @{ __PACKAGE__ . "::${kind}::ISA" } = (__PACKAGE__);
    }
}
## use critic

sub throw {
    my ( $class, %args ) = @_;
    my $self = bless {%args}, $class;
    $self->{message} //= $self->_default_message;
    die $self;    ## no critic (ErrorHandling::RequireCarping) -- the exception object is thrown as is
}

sub _default_message {
    my ($self) = @_;
    my $name   = $self->{kind_name} // 'error';
    my $text   = "htconv $name";
    $text .= " in argument $self->{field}" if defined $self->{field}  && length $self->{field};
    $text .= ": $self->{reason}"           if defined $self->{reason} && length $self->{reason};
    return $text;
}

sub message {
    my ($self) = @_;
    return $self->{message};
}

1;

__END__

=head1 NAME

Math::RiceMath::HtConv::Error - Exception classes of Math::RiceMath::HtConv

=head1 DESCRIPTION

The base class holds the data of the C error detail. A thrown object
stringifies to its message. Subclasses: C<InvalidInput>, C<NoValue>,
C<OutOfRange>, C<NullPointer>, C<Panic>, C<UnknownError> (the C kinds) and
C<LibraryNotFound> (the shared library is missing).

=head1 METHODS

C<throw> (class method: builds an object from key and value pairs and dies with it);
C<status>, C<kind> (C<status & 255>), C<kind_name>, C<field>, C<reason>, C<position>
(zero-based, undef if none), C<message>; and the number fields C<expected>, C<found>,
C<index>, C<expected_value>, C<found_value>, each undef unless the C C<set> mask marks it.

=cut
