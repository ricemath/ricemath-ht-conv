package Math::RiceMath::HtConv::Error;

use 5.020;
use strict;
use warnings;

use overload
    '""'     => \&message,
    'bool'   => sub {1},
    fallback => 1;

our $VERSION = '0.1.0';

my @FIELDS = qw(status kind kind_name field reason position expected found index expected_value found_value message);
my @KINDS  = qw(InvalidInput NoValue OutOfRange NullPointer Panic UnknownError LibraryNotFound);

## no critic (TestingAndDebugging::ProhibitNoStrict)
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
    die $self;    ## no critic (ErrorHandling::RequireCarping)
}

sub _default_message {
    my ($self) = @_;
    my $name   = $self->{kind_name} // 'error';
    my $text   = "htconv $name";
    $text .= " in argument $self->{field}" if defined $self->{field} && length $self->{field};
    $text .= ": $self->{reason}"           if defined $self->{reason} && length $self->{reason};
    return $text;
}

sub message { return $_[0]{message} }

1;

__END__

=head1 NAME

Math::RiceMath::HtConv::Error - Exception classes of Math::RiceMath::HtConv

=head1 SYNOPSIS

    use Math::RiceMath::HtConv::Error ();
    eval { Math::RiceMath::HtConv::colburn_nusselt( -1, 1 ); 1 } or do {
        my $err = $@;
        print $err->kind_name, ' ', $err->field, "\n"
            if ref $err && $err->isa('Math::RiceMath::HtConv::Error');
    };

=head1 DESCRIPTION

The base class holds the data of the C error detail. A thrown object
stringifies to its message. One subclass exists for each C error kind.

=head1 METHODS

=head2 throw

Class method. Builds an object from key and value pairs and dies with it.

=head2 status

The C status code: the kind plus 256 times the one-based argument position.

=head2 kind

The numeric error kind, C<status & 255>.

=head2 kind_name

The name of the kind, from the C library.

=head2 field

The name of the argument at fault, or an empty string.

=head2 reason

The reason text of the C detail.

=head2 position

The zero-based argument position, or undef when the code has none.

=head2 expected

=head2 found

=head2 index

=head2 expected_value

=head2 found_value

The number fields of the C detail. Each is undef unless the C C<set> mask marks it.

=head2 message

The text of the exception.

=head1 CLASSES

C<Math::RiceMath::HtConv::Error::InvalidInput>, C<::NoValue>, C<::OutOfRange>,
C<::NullPointer>, C<::Panic>, C<::UnknownError> (one for each C kind) and
C<::LibraryNotFound> (the shared library is missing). All inherit from the base class.

=cut
