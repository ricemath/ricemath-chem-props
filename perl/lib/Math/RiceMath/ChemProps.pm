package Math::RiceMath::ChemProps;

use strict;
use warnings;

use Exporter 'import';

our $VERSION   = '0.1.0';
our @EXPORT_OK = ();

1;

__END__

=head1 NAME

Math::RiceMath::ChemProps - Perl binding of the ricemath chemical property library

=head1 SYNOPSIS

    use Math::RiceMath::ChemProps ();
    print "version $Math::RiceMath::ChemProps::VERSION\n";

=head1 DESCRIPTION

This module binds the C library of the ricemath chemical property crate
with L<FFI::Platypus>. Later releases add the functions.

=head1 LICENSE

MIT OR Apache-2.0

=cut
