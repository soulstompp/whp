<?php
function dump_error(callable $callable) {
    try {
        var_dump($callable());
    } catch (Throwable $e) {
        var_dump($e->getMessage());
    }
}
class Inv {
    function __invoke() {
        return "invoked";
    }
}
$foo = null;
$c = function () {
    return 1;
};
dump_error($c);
dump_error(fn() => strlen($foo?->foo()));
dump_error(new Inv);
dump_error('strrev');
