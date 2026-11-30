<?php
// In a namespace, an unqualified sprintf() is a call PHP finds as it runs, a frame of its own; a
// fully qualified one of %s and %d alone PHP compiles as an instruction, with no frame.
namespace N;
set_error_handler(function ($no, $msg, $file, $line) { throw new \Exception($msg); });
function t($f) {
    try { $f(); echo "no throw\n"; } catch (\Exception $e) {
        echo $e->getMessage(), ":";
        foreach ($e->getTrace() as $fr) { echo " ", $fr['function'], "@", $fr['line'] ?? "-"; }
        echo "\n";
    }
}
t(fn() => sprintf("%s", [1]));
t(fn() => \sprintf("%s", [1]));
t(fn() => \sprintf("%d%s", 1, [1]));
t(fn() => \sprintf(<<<X
%s
X, [1]));
t(fn() => \sprintf("%s" . "", [1]));
t(fn() => strval([1]));
t(fn() => \strval([1]));
t(fn() => \intval(new \stdClass));
t(fn() => intval(new \stdClass));
t(fn() => \floatval(new \stdClass));
