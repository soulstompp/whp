<?php
// A warning raised inside a generator reaches the error handler from the generator's frame,
// before its next instruction, whether the generator was started by foreach, current(), send()
// or yield from; a throw out of the handler lands inside the generator, where it is caught, or
// leaves it to the code that resumed it.
function frames($e) {
    $at = [];
    foreach ($e->getTrace() as $f) $at[] = ($f['function'] ?? '?') . '@' . ($f['line'] ?? '-');
    return implode(' ', $at);
}
set_error_handler(function ($n, $s, $file, $line) {
    echo "handler: $s on $line, ", frames(new Exception), "\n";
    return true;
});
function g() {
    echo "g starts\n";
    $x = $u1;
    yield 1;
    $y = $u2;
    yield $u3;
}
foreach (g() as $k => $v) echo "got $k ", var_export($v, true), "\n";
function inner() { $x = $u4; yield 'i'; return $u5; }
function outer() { $r = yield from inner(); echo "inner gave ", var_export($r, true), "\n"; yield 'o'; }
foreach (outer() as $v) echo "got $v\n";
function sent() { while (true) { $got = yield; echo "sent ", $got ?? $u6, "\n"; } }
$s = sent();
$s->current();
$s->send('a');
$s->send(null);
set_error_handler(function ($n, $s, $file, $line) { throw new ErrorException($s, 0, $n, $file, $line); });
function caught() {
    try {
        $x = $u7;
        yield 1;
    } catch (ErrorException $e) {
        echo "caught in the generator: ", $e->getMessage(), " on ", $e->getLine(), "\n";
        yield 9;
    }
    yield 10;
}
foreach (caught() as $v) echo "got $v\n";
function leaves() { yield 1; $x = $u8; yield 2; }
try {
    foreach (leaves() as $v) echo "got $v\n";
} catch (ErrorException $e) {
    echo "caught outside: ", $e->getMessage(), " on ", $e->getLine(), ", ", frames($e), "\n";
}
echo "end\n";
