package Math::RiceMath::ChemProps::Error;

use strict;
use warnings;

use Carp   qw(croak);
use Symbol qw(qualify_to_ref);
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
    5 => 'UnknownError'
);

for my $suffix ( values %CLASS_OF_KIND, 'LibraryNotFound' ) {
    *{ qualify_to_ref( 'ISA', __PACKAGE__ . q{::} . $suffix ) } = [__PACKAGE__];
}

for my $field (@FIELDS) {
    *{ qualify_to_ref( $field, __PACKAGE__ ) } = sub { return $_[0]->{$field} };
}

sub new {
    my ( $class, %arg ) = @_;
    return bless {%arg}, $class;
}

sub throw {
    my ( $class, @arg ) = @_;
    die $class->new(@arg);    ## no critic (ErrorHandling::RequireCarping) -- croak would turn the object into text
}

sub message {
    my ($self) = @_;
    return join q{: }, grep { defined $_ && length $_ } @{$self}{qw(kind_name field reason)};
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
        map { $_ => $detail->$_ =~ s/\0.*//msxr } qw(field reason),
    );
    my $bit = 1;
    for my $name (qw(expected found index expected_value found_value)) {
        $arg{$name} = $detail->$name if $detail->set & $bit;
        $bit <<= 1;
    }
    return ( __PACKAGE__ . q{::} . ( $CLASS_OF_KIND{$kind} // 'UnknownError' ) )->new(%arg);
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
