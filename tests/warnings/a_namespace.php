<?php
// In a namespace, assert() unqualified or fully qualified is PHP's own, described as written;
// relative to the namespace it is a function no one has.
namespace N {
    function t(\Closure $c) {
        try {
            \var_dump($c());
        } catch (\Throwable $e) {
            echo \get_class($e), ": ", $e->getMessage(), "|", $e->getCode(), "\n";
        }
    }
    const K = 1;
    t(fn() => assert(false));
    t(fn() => \assert(false));
    t(fn() => ASSERT(K > 1));
    t(fn() => \ASSERT(1 > 2));
    t(fn() => assert(\M_PI > 4 && namespace\K && \N\K && K && PHP_EOL));
    t(fn() => assert(strlen("") > 0 && \strlen("") && namespace\f()));
    t(fn() => namespace\assert(false));
}
namespace {
    N\t(fn() => assert(false && N\K));
    echo "end\n";
}
