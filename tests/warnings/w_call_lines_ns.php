<?php
// In a namespace, an unqualified name PHP finds only as the call is made: the call it would
// answer alone is a call of its own, on the call's line and with its frame; the call it runs as
// a call of its own still reads its variables on the call's line. A fully qualified name is
// answered alone, as in the global namespace.
namespace N;

function t($l) {
    try { $l(); } catch (\Throwable $e) {
        echo get_class($e), " line ", $e->getLine(), ":";
        foreach ($e->getTrace() as $f) echo " ", $f['function'], "@", $f['line'] ?? '-';
        echo "\n";
    }
}
echo strlen(
  null
), "\n";
echo \strlen(
  null
), "\n";
t(function () { return count(
  1
); });
t(function () { return \count(
  1
); });
t(function () { return get_class(
  1
); });
t(function () { return \get_class(
  1
); });
var_dump(str_contains(
  $u1,
  "b"
));
var_dump(\str_contains(
  $u2,
  "b"
));
t(function () { return implode(
  ",",
  $u3
); });
echo "end\n";
