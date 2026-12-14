use 5.020;
use strict;
use warnings;

use ExtUtils::MakeMaker;

WriteMakefile(
    NAME             => q{Math::RiceMath::Stats},
    VERSION_FROM     => q{lib/Math/RiceMath/Stats.pm},
    ABSTRACT_FROM    => q{lib/Math/RiceMath/Stats.pm},
    AUTHOR           => 'Kevin J. Rice <info@ricemath.com>',
    MIN_PERL_VERSION => q{5.020},
    PREREQ_PM        => { q{FFI::Platypus} => q{2.00} },
    TEST_REQUIRES    => { q{Test2::V0}     => 0 },
    LICENSE          => q{mit},
    META_ADD         => { license => [] },
    META_MERGE       => {
        'meta-spec' => { version => 2 },
        license     => [qw(mit apache_2_0)],
        resources   => {
            homepage =>
                'https://github.com/ricemath/ricemath-descriptive-stats/blob/HEAD/docs/perl.md',
            repository => {
                type => 'git',
                url  => 'https://github.com/ricemath/ricemath-descriptive-stats.git',
                web  => 'https://github.com/ricemath/ricemath-descriptive-stats',
            },
            bugtracker =>
                { web => 'https://github.com/ricemath/ricemath-descriptive-stats/issues' },
        },
    },
);
