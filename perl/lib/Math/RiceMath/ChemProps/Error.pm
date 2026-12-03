package Math::RiceMath::ChemProps::Error;

use strict;
use warnings;

use Carp    qw(croak);
use Symbol  qw(qualify_to_ref);
use overload
    q{""}    => \&message,
    q{bool}  => sub { return 1 },
    fallback => 1;

our $VERSION = '0.1.0';

my @FIELDS = qw(status kind kind_name field reason position
    expected found index expected_value found_value);
my %CLASS_OF_KIND = (
    1 => 'InvalidInput',
    2 => 'NoValue',
    3 => 'NullPointer',
    4 => 'Panic',
    5 => 'UnknownError',
);

for my $suffix ( values %CLASS_OF_KIND, 'LibraryNotFound' ) {
    my $isa = qualify_to_ref( 'ISA', __PACKAGE__ . q{::} . $suffix );
    *{$isa} = [__PACKAGE__];
}

for my $field (@FIELDS) {
    my $glob = qualify_to_ref( $field, __PACKAGE__ );
    *{$glob} = sub { my ($self) = @_; return $self->{$field} };
}

sub new {
    my ( $class, %arg ) = @_;
    return bless {%arg}, $class;
}

sub throw {
    my ( $class, @arg ) = @_;
    croak $class->new(@arg);
}

sub message {
    my ($self) = @_;
    my @parts = grep { defined $_ && length $_ } @{$self}{qw(kind_name field reason)};
    return join q{: }, @parts;
}

# Builds the error of a C status code from its detail record and kind name.
sub from_detail {
    my ( $class, $code, $detail, $kind_name ) = @_;
    my $kind = $code & 255;
    my %arg  = (
        status    => $code,
        kind      => $kind,
        kind_name => $kind_name,
        position  => int( $code / 256 ) - 1,
        field     => _text( $detail->field ),
        reason    => _text( $detail->reason ),
    );
    my %bit = (
        expected       => 1,
        found          => 2,
        index          => 4,
        expected_value => 8,
        found_value    => 16,
    );
    for my $name ( keys %bit ) {
        $arg{$name} = $detail->$name if $detail->set & $bit{$name};
    }
    my $suffix = $CLASS_OF_KIND{$kind} // 'UnknownError';
    return ( __PACKAGE__ . q{::} . $suffix )->new(%arg);
}

sub _text {
    my ($text) = @_;
    $text //= q{};
    $text =~ s/\0.*//msx;
    return $text;
}

1;

__END__

=head1 NAME

Math::RiceMath::ChemProps::Error - errors of the ChemProps functions

=head1 DESCRIPTION

Base class of the errors. A failed call throws one object of a subclass, one per
kind of the C library: C<InvalidInput>, C<NoValue>, C<NullPointer>, C<Panic> and
C<UnknownError>, all under C<Math::RiceMath::ChemProps::Error::>. C<LibraryNotFound>
is thrown when the C library is not found. The object stringifies to its message.

=head1 METHODS

C<status>, C<kind>, C<kind_name>, C<field>, C<reason>, C<position> (-1 when none)
and C<message> give the code, its low byte, the kind name, the field name, the text,
the C parameter position and the string form. C<expected>, C<found>, C<index>,
C<expected_value> and C<found_value> are undef when the C detail does not mark them.
C<throw> builds an object from pairs and dies with it; C<from_detail> builds the
object of a status code, its detail record and kind name.

=cut
